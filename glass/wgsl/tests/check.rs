use glass_wgsl::check;

fn error(source: &str, expected: &str) {
    assert_eq!(
        check("pane", source).unwrap_err(),
        format!("pane:{expected}")
    );
}

#[test]
fn syntax_and_types_use_app_locations() {
    error(
        "// pane\nfn glass(p: Pixel) -> vec4<f32> {\n    return sharp(p.position)\n}",
        "4:1: expected `;`, found \"}\"",
    );
    error(
        "fn glass(p: Pixel) -> vec4<f32> {\n    let x: f32 = true;\n    return vec4(x);\n}",
        "2:9: the type of `x` is expected to be `f32`, but got `bool`",
    );
}

#[test]
fn validation_explains_the_bad_return_type() {
    error(
        "\nfn glass(p: Pixel) -> vec4f { return false; }",
        "2:38: expected `vec4<f32>`, found `bool`",
    );
}

#[test]
fn undefined_label_is_skipped() {
    error(
        "fn glass(p: Pixel) -> vec4<f32> {\n    var i: i32 = 0;\n    return vec4(value(i));\n}",
        "3:23: expected `u32`, found `i32`",
    );
}

#[test]
fn unpositioned_error_keeps_nagas_reason() {
    error(
        "// too big\nvar<private> a: array<vec4f, 1000000000>;",
        "2:42: type is too large",
    );
}

#[test]
fn incomplete_source_points_to_app_end() {
    let reason = "Check for a missing closing brace or semicolon at the end, or a name that shadows a WGSL built-in.";
    error(
        "fn glass(p: Pixel) -> vec4<f32> {\n    return vec4(0.0);",
        &format!("2:22: {reason}"),
    );
    error("const x = 1", &format!("1:12: {reason}"));
}

#[test]
fn signature_errors_say_what_to_write() {
    let expected = "expected fn glass(pixel: Pixel) -> vec4<f32>";
    error(
        "// empty",
        &format!("1:9: missing glass function, {expected}"),
    );
    error(
        "\nfn glass() -> vec4f { return vec4f(0); }",
        &format!("2:1: {expected}"),
    );
    error(
        "\nfn glass(x: f32) -> vec4f { return vec4f(x); }",
        &format!("2:1: {expected}"),
    );
    error(
        "fn glass(p: Pixel) -> f32 { return p.scale; }",
        &format!("1:1: {expected}"),
    );
}

#[test]
fn resources_and_stages_belong_to_the_wrapper() {
    error(
        "\n@group(0) @binding(0) var t: texture_2d<f32>;",
        "2:1: shader bindings are supplied by the renderer",
    );
    error(
        "var s: sampler;",
        "1:8: samplers are unsupported, use sharp or blurred",
    );
    error(
        "\n@fragment fn other() {}",
        "2:1: the renderer supplies the entry point",
    );
    error(
        "/* é */ override gain = 1.0;",
        "1:10: override declarations are unsupported",
    );
    for name in [
        "textureSample",
        "textureSampleLevel",
        "textureGather",
        "textureGatherCompare",
    ] {
        error(
            &format!("fn f() {{ {name}(t, s, uv); }}"),
            &format!("1:10: {name} is unsupported, use sharp or blurred"),
        );
    }
}

#[test]
fn cannot_replace_mix_even_with_matching_types() {
    error(
        "// same signature as the built-in used by sharp\nfn mix(a: vec4f, b: vec4f, t: f32) -> vec4f { return a; }\nfn glass(p: Pixel) -> vec4f { return sharp(p.position); }",
        "2:4: rename `mix`, the renderer uses this name",
    );
}

#[test]
fn every_renderer_name_requires_renaming() {
    // Keep this list independent of RESERVED so removing a name breaks the test.
    for name in [
        "Pixel",
        "sharp",
        "blurred",
        "value",
        "mix",
        "floor",
        "fract",
        "clamp",
        "textureLoad",
        "array",
        "texture_2d",
        "vec2",
        "vec4",
        "f32",
        "i32",
        "u32",
        "uniform",
    ] {
        error(
            &format!(
                "\nfn {name}(s: f32) -> f32 {{ return s; }}\nfn glass(p: Pixel) -> vec4f {{ return vec4f(0); }}"
            ),
            &format!("2:4: rename `{name}`, the renderer uses this name"),
        );
    }
}

#[test]
fn conflicting_declarations_name_the_app_symbol() {
    error(
        "fn sharp(p: vec2f) -> vec4f { return vec4f(1); }",
        "1:4: rename `sharp`, the renderer uses this name",
    );
    error(
        "fn mix(a: f32, b: f32, t: f32) -> f32 { return a; }",
        "1:4: rename `mix`, the renderer uses this name",
    );
    error(
        "const fract = 2.0;",
        "1:7: rename `fract`, the renderer uses this name",
    );
    error(
        "alias floor = u32;",
        "1:7: rename `floor`, the renderer uses this name",
    );
    error(
        "struct Pixel { x: f32 }",
        "1:8: rename `Pixel`, the renderer uses this name",
    );
    error(
        "var<private> clamp: i32;",
        "1:14: rename `clamp`, the renderer uses this name",
    );
}

#[test]
fn helpers_and_comments() {
    check(
        "pane",
        "/* /* sampler */ @group(0) fn mix */\n\
        fn glass(p: Pixel) -> vec4f {\n\
            let mix = p.scale / p.size.x;\n\
            return sharp(p.position) * mix + blurred(p.position) * value(0u);\n\
        } // textureSampleLevel",
    )
    .unwrap();
}
