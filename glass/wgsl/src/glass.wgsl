struct Pixel {
    position: vec2<f32>,
    size: vec2<f32>,
    scale: f32,
}

struct gpui_glass_Params {
    bounds: vec4<f32>,
    copy_origin: vec2<i32>,
    copy_size: vec2<i32>,
    scale: f32,
    opacity: f32,
    padding: vec2<u32>,
    values: array<vec4<f32>, 16>,
}

@group(0) @binding(2) var<uniform> gpui_glass_params: gpui_glass_Params;
@group(0) @binding(4) var gpui_glass_sharp: texture_2d<f32>;
@group(0) @binding(5) var gpui_glass_blurred: texture_2d<f32>;

fn value(i: u32) -> f32 {
    if i >= 64u {
        return 0.0;
    }
    return gpui_glass_params.values[i / 4u][i % 4u];
}

fn gpui_glass_read(image: texture_2d<f32>, position: vec2<f32>) -> vec4<f32> {
    let origin = gpui_glass_params.bounds.xy - vec2<f32>(gpui_glass_params.copy_origin);
    let at = position + origin - 0.5;
    // The scratch texture can extend beyond the rectangle actually copied.
    let last = gpui_glass_params.copy_size - 1;
    let base = vec2<i32>(floor(at));
    let lo = clamp(base, vec2<i32>(0), last);
    let hi = clamp(base + 1, vec2<i32>(0), last);
    let t = fract(at);
    let a = textureLoad(image, lo, 0);
    let b = textureLoad(image, vec2<i32>(hi.x, lo.y), 0);
    let c = textureLoad(image, vec2<i32>(lo.x, hi.y), 0);
    let d = textureLoad(image, hi, 0);
    return mix(mix(a, b, t.x), mix(c, d, t.x), t.y);
}

fn sharp(position: vec2<f32>) -> vec4<f32> {
    return gpui_glass_read(gpui_glass_sharp, position);
}

fn blurred(position: vec2<f32>) -> vec4<f32> {
    return gpui_glass_read(gpui_glass_blurred, position);
}

@fragment
fn gpui_glass_fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let bounds = gpui_glass_params.bounds;
    let pixel = Pixel(position.xy - bounds.xy, bounds.zw, gpui_glass_params.scale);
    return glass(pixel) * gpui_glass_params.opacity;
}
