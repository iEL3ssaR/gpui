cbuffer BatchParams: register(b1) {
    uint batch_start_index;
    uint3 batch_pad;
};

// Matches Instance in directx_renderer/glass_backdrop/blur.rs.
static const uint HALVE = 1;
static const uint EXPAND = 2;

struct Instance {
    int2 input_size;
    int2 output_size;
    int2 offset;
    int2 axis;
    float sigma;
    int radius;
    uint operation;
    int factor;
};

Texture2D<float4> source: register(t0);
StructuredBuffer<Instance> instances: register(t1);

struct FragmentInput {
    float4 position: SV_Position;
    nointerpolation int2 input_size: TEXCOORD0;
    nointerpolation int2 axis: TEXCOORD1;
    nointerpolation float sigma: TEXCOORD2;
    nointerpolation int radius: TEXCOORD3;
    nointerpolation int2 offset: TEXCOORD4;
    nointerpolation uint operation: TEXCOORD5;
    nointerpolation int factor: TEXCOORD6;
};

FragmentInput glass_blur_vertex(uint vertex_id: SV_VertexID, uint instance_id: SV_InstanceID) {
    Instance item = instances[batch_start_index + instance_id];
    // The viewport covers the valid copy, independent of the window dimensions.
    float2 corner = float2(vertex_id & 1u, vertex_id >> 1u);
    FragmentInput output;
    output.position = float4(corner * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
    output.input_size = item.input_size;
    output.offset = item.offset;
    output.operation = item.operation;
    output.factor = item.factor;
    output.axis = item.axis;
    output.sigma = item.sigma;
    output.radius = item.radius;
    return output;
}

float4 glass_blur_fragment(FragmentInput input): SV_Target {
    int2 pixel = int2(input.position.xy);
    // Scratch capacity can include stale pixels beyond the last valid texel.
    int2 last = input.input_size - 1;
    if (input.operation == HALVE || input.operation == EXPAND) {
        int2 lo, hi;
        float2 t;
        if (input.operation == HALVE) {
            lo = 2 * pixel + input.offset;
            hi = lo + 1;
            // Only the first halving has an offset. Every later block
            // lies entirely within the preceding padded rectangle.
            if (any(input.offset != 0)) {
                lo = clamp(lo, 0, last);
                hi = clamp(hi, 0, last);
            }
            t = float2(0.5, 0.5);
        } else {
            // SV_Position is at the device pixel centre. The extra outer
            // cells contain all four neighbours even at the window edge.
            float2 q = (input.position.xy + input.offset) / float(input.factor) - 0.5;
            lo = int2(floor(q));
            hi = lo + 1;
            t = frac(q);
        }
        float4 a = source.Load(int3(lo, 0));
        float4 b = source.Load(int3(hi.x, lo.y, 0));
        float4 c = source.Load(int3(lo.x, hi.y, 0));
        float4 d = source.Load(int3(hi, 0));
        return lerp(lerp(a, b, t.x), lerp(c, d, t.x), t.y);
    }
    pixel += input.offset;
    float4 sum = source.Load(int3(clamp(pixel, int2(0, 0), last), 0));
    float total = 1.0;
    [loop]
    for (int i = 1; i <= input.radius; ++i) {
        float distance = float(i) / input.sigma;
        float weight = exp(-0.5 * distance * distance);
        int2 delta = i * input.axis;
        int2 left = clamp(pixel - delta, int2(0, 0), last);
        int2 right = clamp(pixel + delta, int2(0, 0), last);
        sum += weight * (source.Load(int3(left, 0)) + source.Load(int3(right, 0)));
        total += 2.0 * weight;
    }
    return sum / total;
}
