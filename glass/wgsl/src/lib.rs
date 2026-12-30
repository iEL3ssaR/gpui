//! Check and prepare backdrop shaders.
//!
//! Supply `fn glass(pixel: Pixel) -> vec4<f32>` returning premultiplied RGBA.
//! `pixel.position` and `pixel.size` are relative to the drawn bounds in device
//! pixels (first centre at 0.5). `pixel.scale` is device pixels per logical pixel.
//! `sharp(position)` and `blurred(position)` bilinearly sample the clamped copy.
//! `value(i: u32)` reads one of 64 floats, or zero for an absent value. Start
//! a loop index at `0u` or convert it with `u32(i)`.
//!
//! Leave bindings and entry points to the renderer. Avoid declaring WGSL
//! built-in names at module scope. Names used by the renderer (such as
//! `mix`) and the `gpui_glass_` prefix are reserved.

use std::sync::Arc;

mod check;
#[cfg(all(windows, feature = "compiler"))]
mod compiler;

/// Check a shader without compiling it. Lines and UTF-8 byte columns start at one.
pub fn check(name: &str, source: &str) -> Result<(), String> {
    check::validate(source)
        .map(|_| ())
        .map_err(|error| format!("{name}:{error}"))
}

/// The result of preparing a shader, shared across calls with identical source.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub enum Status {
    /// The shader is queued or compiling.
    Busy,
    /// The shader compiled for this platform.
    Ready(Arc<[u8]>),
    /// A diagnostic including the caller's shader name.
    Failed(String),
}

/// Start preparation or poll its result without waiting for compilation.
/// Call at startup to give the compiler a head start. Successes and failures
/// are cached by source for the process lifetime. Platforms without a compiler
/// return [`Status::Failed`] immediately.
pub fn prepare(name: &str, source: &str) -> Status {
    request(name, source, false)
}

/// Wait for the same result as [`prepare`]. Only for tests and benchmarks.
/// Never call this on the UI thread.
pub fn compile(name: &str, source: &str) -> Status {
    request(name, source, true)
}

std::cfg_select! {
    all(windows, feature = "compiler") => { use compiler::request; }
    _ => {
        fn request(name: &str, _: &str, _: bool) -> Status {
            Status::Failed(format!("{name}: Custom shaders are not supported on this platform yet."))
        }

        #[test]
        fn checker_without_compiler() {
            let source = "fn glass(p: Pixel) -> vec4f { return sharp(p.position); }";
            check("pane", source).unwrap();
            assert!(check("pane", "").is_err());
            for call in [prepare, compile] {
                assert_eq!(call("pane", source), Status::Failed(
                    "pane: Custom shaders are not supported on this platform yet.".into()
                ));
            }
        }
    }
}
