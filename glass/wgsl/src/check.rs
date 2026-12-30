use std::error::Error;

use naga::{
    Module, Scalar, Span, TypeInner, VectorSize,
    valid::{Capabilities, ModuleInfo, ValidationFlags, Validator},
};

const WRAPPER: &str = include_str!("glass.wgsl");
const SIGNATURE: &str = "expected fn glass(pixel: Pixel) -> vec4<f32>";

// These public helpers, types and built-ins are referenced by glass.wgsl.
// An app's module-scope declaration can silently change overload resolution.
const RESERVED: &[&str] = &[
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
    "uniform",
    "vec2",
    "vec4",
    "f32",
    "i32",
    "u32",
];

// Naga can fail during lowering before a module is available for inspection.
// Only look for restricted identifiers here. Leave WGSL syntax to naga.
fn check_tokens(source: &str) -> Result<(), String> {
    let mut depth = 0usize;
    let mut previous = "";
    let mut attribute = 0;
    let mut variable_type = false;
    for (offset, word) in tokens(source) {
        let error = |message: &str| Err(at(source, offset, message));
        if previous == "@" {
            match word {
                "group" | "binding" => {
                    return Err(at(
                        source,
                        attribute,
                        "shader bindings are supplied by the renderer",
                    ));
                }
                "vertex" | "fragment" | "compute" => {
                    return Err(at(
                        source,
                        attribute,
                        "the renderer supplies the entry point",
                    ));
                }
                _ => {}
            }
        }
        if word.starts_with("gpui_glass_")
            || (depth == 0
                && matches!(
                    previous,
                    "fn" | "struct" | "const" | "alias" | "var" | "override"
                )
                && RESERVED.contains(&word))
        {
            return error(&format!("rename `{word}`, the renderer uses this name"));
        }
        if word.starts_with("textureSample") || word.starts_with("textureGather") {
            return error(&format!("{word} is unsupported, use sharp or blurred"));
        }
        match word {
            "sampler" | "sampler_comparison" => {
                return error("samplers are unsupported, use sharp or blurred");
            }
            "override" => return error("override declarations are unsupported"),
            "@" => attribute = offset,
            "{" => depth += 1,
            "}" => depth = depth.saturating_sub(1),
            // In var<private> name, the declaration name follows the qualifier.
            "<" if previous == "var" => variable_type = true,
            ">" if variable_type => {
                variable_type = false;
                previous = "var";
                continue;
            }
            _ => {}
        }
        previous = word;
    }
    Ok(())
}

fn tokens(source: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut chars = source.char_indices().peekable();
    std::iter::from_fn(move || {
        loop {
            let (start, ch) = chars.next()?;
            if ch.is_whitespace() || matches!(ch, '\u{200e}' | '\u{200f}') {
                continue;
            }
            if ch == '/' && chars.next_if(|&(_, c)| c == '/').is_some() {
                chars.find(|&(_, c)| matches!(c, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}'));
                continue;
            }
            if ch == '/' && chars.next_if(|&(_, c)| c == '*').is_some() {
                let mut depth = 1;
                while depth > 0 {
                    match chars.next()?.1 {
                        '/' if chars.next_if(|&(_, c)| c == '*').is_some() => depth += 1,
                        '*' if chars.next_if(|&(_, c)| c == '/').is_some() => depth -= 1,
                        _ => {}
                    }
                }
                continue;
            }
            if ch == '_' || unicode_ident::is_xid_start(ch) {
                while chars
                    .next_if(|&(_, c)| unicode_ident::is_xid_continue(c))
                    .is_some()
                {}
            }
            let end = chars.peek().map_or(source.len(), |&(index, _)| index);
            return Some((start, &source[start..end]));
        }
    })
}

pub(super) fn validate(source: &str) -> Result<(Module, ModuleInfo), String> {
    check_tokens(source)?;
    // Check the signature before adding the call site. Otherwise a missing
    // function can produce a parse error in the renderer's entry point.
    let (helpers, _) = WRAPPER
        .split_once("@fragment")
        .expect("fragment entry point");
    let combined = format!("{source}\n{WRAPPER}");
    let parse = |text| {
        naga::front::wgsl::parse_str(text).map_err(|error| {
            diagnostic(
                source,
                error.labels().map(|(span, _)| span),
                error.message(),
            )
        })
    };
    let partial = parse(&combined[..source.len() + 1 + helpers.len()])?;
    if !partial.entry_points.is_empty() {
        return Err(at(source, 0, "the renderer supplies the entry point"));
    }
    for (handle, global) in partial.global_variables.iter() {
        if global.binding.is_some()
            && let Some(range) = partial.global_variables.get_span(handle).to_range()
            && range.start < source.len()
        {
            return Err(at(
                source,
                range.start,
                "shader bindings are supplied by the renderer",
            ));
        }
    }
    check_signature(source, &partial)?;

    let module = parse(&combined)?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .map_err(|error| {
            let mut reason = error.to_string();
            let mut cause = error.source();
            while let Some(inner) = cause {
                reason.push_str(&format!(": {inner}"));
                cause = inner.source();
            }
            diagnostic(source, error.spans().map(|(span, _)| *span), &reason)
        })?;
    Ok((module, info))
}

fn check_signature(source: &str, module: &Module) -> Result<(), String> {
    let Some((handle, function)) = module
        .functions
        .iter()
        .find(|(_, f)| f.name.as_deref() == Some("glass"))
    else {
        return Err(at(
            source,
            source.len(),
            &format!("missing glass function, {SIGNATURE}"),
        ));
    };
    if let [argument] = function.arguments.as_slice()
        && module.types[argument.ty].name.as_deref() == Some("Pixel")
        && let Some(result) = &function.result
        && matches!(
            module.types[result.ty].inner,
            TypeInner::Vector {
                size: VectorSize::Quad,
                scalar: Scalar::F32,
            }
        )
    {
        return Ok(());
    }
    Err(diagnostic(
        source,
        [module.functions.get_span(handle)],
        SIGNATURE,
    ))
}

fn diagnostic(source: &str, spans: impl IntoIterator<Item = Span>, reason: &str) -> String {
    // Keep naga's reason for errors with no position. Only replace it when
    // all defined spans point into the appended WGSL.
    let mut fallback = reason;
    for range in spans.into_iter().filter_map(Span::to_range) {
        if range.start < source.len() {
            return at(source, range.start, reason);
        }
        fallback = "Check for a missing closing brace or semicolon at the end, or a name that shadows a WGSL built-in.";
    }
    at(source, source.len(), fallback)
}

fn at(source: &str, offset: usize, reason: &str) -> String {
    let location = Span::from(offset..offset).location(source);
    format!(
        "{}:{}: {reason}",
        location.line_number, location.line_position
    )
}
