// Keep the constant buffers in sync with shaders.hlsl.
cbuffer GlobalParams: register(b0) {
    float4 gamma_ratios;
    float2 global_viewport_size;
    float grayscale_enhanced_contrast;
    float subpixel_enhanced_contrast;
    uint is_bgr;
    float depth_scale;
    uint2 global_pad;
};

cbuffer BatchParams: register(b1) {
    uint batch_start_index;
    uint3 batch_pad;
};

// Matches Instance in directx_renderer/glass_backdrop.rs.
struct Instance {
    float4 bounds;
    float4 content_mask;
    int2 copy_origin;
    int2 copy_size;
    int2 offset;
    uint2 padding;
};

Texture2D<float4> backdrop_copy: register(t0);
StructuredBuffer<Instance> instances: register(t1);

struct FragmentInput {
    float4 position: SV_Position;
    nointerpolation int2 copy_origin: TEXCOORD0;
    nointerpolation int2 copy_size: TEXCOORD1;
    nointerpolation int2 offset: TEXCOORD2;
};

FragmentInput glass_backdrop_vertex(uint vertex_id: SV_VertexID, uint instance_id: SV_InstanceID) {
    Instance item = instances[batch_start_index + instance_id];
    float2 unit_vertex = float2(float(vertex_id & 1u), 0.5 * float(vertex_id & 2u));
    float2 origin = max(item.bounds.xy, item.content_mask.xy);
    float2 corner = min(item.bounds.xy + item.bounds.zw, item.content_mask.xy + item.content_mask.zw);
    float2 position = origin + unit_vertex * max(corner - origin, 0.0);
    float2 device_position = position / global_viewport_size * float2(2.0, -2.0) + float2(-1.0, 1.0);

    FragmentInput output;
    output.position = float4(device_position, 0.0, 1.0);
    output.copy_origin = item.copy_origin;
    output.copy_size = item.copy_size;
    output.offset = item.offset;
    return output;
}

float4 glass_backdrop_fragment(FragmentInput input): SV_Target {
    int2 texel = int2(input.position.xy) - input.offset - input.copy_origin;
    // The texture may still be larger than the region copied for this draw.
    return backdrop_copy.Load(int3(clamp(texel, int2(0, 0), input.copy_size - 1), 0));
}
