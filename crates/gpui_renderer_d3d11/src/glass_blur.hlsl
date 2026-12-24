cbuffer BatchParams: register(b1) {
    uint batch_start_index;
    uint3 batch_pad;
};

// Matches Instance in directx_renderer/glass_backdrop/blur.rs.
struct Instance {
    int2 copy_size;
    int2 axis;
    float sigma;
    int radius;
    uint2 padding;
};

Texture2D<float4> source: register(t0);
StructuredBuffer<Instance> instances: register(t1);

struct FragmentInput {
    float4 position: SV_Position;
    nointerpolation int2 copy_size: TEXCOORD0;
    nointerpolation int2 axis: TEXCOORD1;
    nointerpolation float sigma: TEXCOORD2;
    nointerpolation int radius: TEXCOORD3;
};

FragmentInput glass_blur_vertex(uint vertex_id: SV_VertexID, uint instance_id: SV_InstanceID) {
    Instance item = instances[batch_start_index + instance_id];
    // The viewport covers the valid copy, independent of the window dimensions.
    float2 corner = float2(vertex_id & 1u, vertex_id >> 1u);
    FragmentInput output;
    output.position = float4(corner * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
    output.copy_size = item.copy_size;
    output.axis = item.axis;
    output.sigma = item.sigma;
    output.radius = item.radius;
    return output;
}

float4 glass_blur_fragment(FragmentInput input): SV_Target {
    int2 pixel = int2(input.position.xy);
    // Scratch capacity can include stale pixels beyond the last valid texel.
    int2 last = input.copy_size - 1;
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
