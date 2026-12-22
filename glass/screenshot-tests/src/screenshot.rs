use std::{borrow::Cow, env, fs, io::ErrorKind, path::Path, sync::Arc};

use anyhow::{Context as _, Result, bail, ensure};
use gpui::{HeadlessAppContext, Pixels, Size, TextRenderingMode, font, prelude::*};
use gpui_platform_windows::D3D11HeadlessRenderer;
use image::RgbaImage;

use crate::compare::{CHANNEL_LIMIT, PIXEL_LIMIT, compare, diff_image};

pub const FAMILY: &str = "IBM Plex Sans";

fn capture(size: Size<Pixels>, scale: f32, view: impl Render + 'static) -> Result<RgbaImage> {
    let _ = env_logger::try_init();
    let text_system = gpui_platform_windows::text_system()?;
    text_system.add_fonts(vec![Cow::Borrowed(include_bytes!(
        "../../../assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf"
    ))])?;

    // Cover the printable ASCII used by the scenes without installed fallback fonts.
    let font_id = text_system.font_id(&font(FAMILY))?;
    for ch in ' '..='~' {
        ensure!(
            text_system
                .glyph_for_char(font_id, ch)
                .is_some_and(|id| id.0 != 0),
            "{FAMILY} has no glyph for {ch:?}"
        );
    }

    let mut cx = HeadlessAppContext::with_platform(text_system, Arc::new(()), || {
        Ok(Some(Box::new(D3D11HeadlessRenderer::new()?)))
    });
    cx.update(|app| app.set_text_rendering_mode(TextRenderingMode::Grayscale));
    let window = cx.open_window(size, |_, app| app.new(|_| view))?.into();
    cx.simulate_window_scale_factor_change(window, scale);
    cx.update_window(window, |_, window, app| window.draw(app).clear(app))?;
    let image = cx.capture_screenshot(window)?;
    let expected = size.to_device_pixels(scale);
    ensure!(
        image.dimensions() == (expected.width.0 as u32, expected.height.0 as u32),
        "expected {expected:?} at {scale}x, captured {:?}",
        image.dimensions()
    );
    Ok(image)
}

pub fn screenshot(
    name: &str,
    size: Size<Pixels>,
    scale: f32,
    view: impl Render + 'static,
) -> Result<()> {
    screenshot_against(name, name, size, scale, view)
}

pub fn screenshot_against(
    name: &str,
    reference_name: &str,
    size: Size<Pixels>,
    scale: f32,
    view: impl Render + 'static,
) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let references = root.join("references");
    let path = references.join(format!("{reference_name}.png"));
    let workspace = root.ancestors().nth(2).context("missing workspace root")?;
    let output = workspace.join("target").join("glass-screenshots");
    let actual_path = output.join(format!("{name}-actual.png"));
    let diff_path = output.join(format!("{name}-diff.png"));
    for file in [&actual_path, &diff_path] {
        if let Err(error) = fs::remove_file(file)
            && error.kind() != ErrorKind::NotFound
        {
            return Err(error).with_context(|| format!("removing {}", file.display()));
        }
    }

    let actual = capture(size, scale, view)?;
    let reference = image::open(&path).map(|image| image.into_rgba8());
    let reason = match &reference {
        Err(error) => format!("could not read {}: {error}", path.display()),
        Ok(image) => match compare(&actual, image) {
            None => format!(
                "expected {:?}, captured {:?}",
                image.dimensions(),
                actual.dimensions()
            ),
            Some(diff) => {
                println!(
                    "{name}: max channel difference {}, changed pixels {}, pixels over {CHANNEL_LIMIT}: {}",
                    diff.max_channel, diff.changed_pixels, diff.over_limit
                );
                if diff.matches() {
                    return Ok(());
                }
                format!(
                    "{} pixels over the channel limit, allowed {PIXEL_LIMIT}",
                    diff.over_limit
                )
            }
        },
    };

    fs::create_dir_all(&output)?;
    actual.save(&actual_path)?;
    diff_image(&actual, reference.as_ref().ok()).save(&diff_path)?;
    eprintln!(
        "actual: {}\ndiff: {}",
        actual_path.display(),
        diff_path.display()
    );
    if name == reference_name && env::var("GLASS_UPDATE_REFERENCES").as_deref() == Ok("1") {
        fs::create_dir_all(references)?;
        actual.save(&path)?;
        bail!(
            "{name}: {reason}. Reference written to {}. Inspect it and rerun without GLASS_UPDATE_REFERENCES.",
            path.display()
        );
    }
    bail!("{name}: {reason}")
}
