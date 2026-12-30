// Timing fixture. Blend two samples per step along a spiral, giving
// greater weight to colours close to the centre sample's brightness.
const steps = 15u;
const turn = 2.39996323;

struct Spiral {
    centre: vec2f,
    stretch: vec2f,
    radius: f32,
    phase: f32,
}

fn path(p: Pixel) -> Spiral {
    let centre = p.size * 0.5;
    let delta = p.position - centre;
    let unit = delta / max(centre, vec2f(1.0));
    let distance = min(1.0, length(unit));
    let radius = p.scale * (6.0 + value(0u));
    let stretch = vec2f(1.0 + distance, 1.0 - 0.5 * distance);
    let phase = value(1u) + distance * 3.0;
    let drift = delta * (0.01 * distance);
    return Spiral(p.position - drift, stretch, radius, phase);
}

fn offset(s: Spiral, i: u32) -> vec2f {
    let area = (f32(i) + 0.5) / f32(steps);
    let angle = s.phase + f32(i) * turn;
    let axis = vec2f(cos(angle), sin(angle));
    return axis * s.stretch * (sqrt(area) * s.radius);
}

fn brightness(colour: vec4f) -> f32 {
    return dot(colour.rgb, vec3f(0.25, 0.65, 0.1));
}

fn weight(sample: vec4f, reference: f32, falloff: f32) -> f32 {
    let difference = brightness(sample) - reference;
    return exp(-falloff * difference * difference);
}

struct Accumulator {
    sum: vec4f,
    squares: vec4f,
    total: f32,
}

fn add(acc: Accumulator, colour: vec4f, w: f32) -> Accumulator {
    let contribution = colour * w;
    return Accumulator(
        acc.sum + contribution,
        acc.squares + contribution * colour,
        acc.total + w,
    );
}

fn gather(s: Spiral, reference: f32) -> Accumulator {
    var acc: Accumulator;
    let falloff = max(0.0, 12.0 + value(2u));
    for (var i = 0u; i < steps; i++) {
        let shift = offset(s, i);
        let a = sharp(s.centre + shift);
        let b = blurred(s.centre - shift);
        let wa = weight(a, reference, falloff);
        let wb = weight(b, reference, falloff);
        let balance = clamp(0.5 + value(3u + i), 0.0, 1.0);
        acc = add(acc, a, wa * balance);
        acc = add(acc, b, wb * (1.0 - balance));
    }
    return acc;
}

fn resolve(acc: Accumulator, original: vec4f) -> vec4f {
    let normalizer = 1.0 / max(acc.total, 0.0001);
    let average = acc.sum * normalizer;
    let variance = acc.squares * normalizer - average * average;
    let spread = sqrt(max(variance, vec4f(0.0)));
    let detail = clamp(4.0 * brightness(spread), 0.0, 1.0);
    let amount = smoothstep(0.0, 0.8, detail);
    return mix(average, original, amount);
}

fn glass(p: Pixel) -> vec4f {
    let original = sharp(p.position);
    let s = path(p);
    let reference = brightness(original);
    let acc = gather(s, reference);
    let colour = resolve(acc, original);
    let edge = min(p.position, p.size - p.position);
    let fade = min(edge.x, edge.y) / max(p.scale, 0.001);
    return colour * smoothstep(0.0, 4.0, fade);
}
