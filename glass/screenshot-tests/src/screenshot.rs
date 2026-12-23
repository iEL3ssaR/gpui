use std::{
    borrow::Cow,
    env, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context as _, Result, bail, ensure};
use gpui::{
    AnyWindowHandle, HeadlessAppContext, Pixels, Size, TextRenderingMode, font, prelude::*,
};
use gpui_platform_windows::D3D11HeadlessRenderer;
use image::RgbaImage;

use crate::compare::{
    CHANNEL_LIMIT, Differences, PIXEL_LIMIT, compare, diff_image, diff_image_with_limit,
};

pub const FAMILY: &str = "IBM Plex Sans";

fn open_window(
    size: Size<Pixels>,
    scale: f32,
    view: impl Render + 'static,
) -> Result<(HeadlessAppContext, AnyWindowHandle)> {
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
    Ok((cx, window))
}

fn capture(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> Result<RgbaImage> {
    cx.update_window(window, |_, window, app| window.draw(app).clear(app))?;
    cx.capture_screenshot(window)
}

fn check_size(image: &RgbaImage, size: Size<Pixels>, scale: f32) -> Result<()> {
    let expected = size.to_device_pixels(scale);
    ensure!(
        image.dimensions() == (expected.width.0 as u32, expected.height.0 as u32),
        "expected {expected:?} at {scale}x, captured {:?}",
        image.dimensions()
    );
    Ok(())
}

pub fn screenshot(
    name: &str,
    size: Size<Pixels>,
    scale: f32,
    view: impl Render + 'static,
) -> Result<()> {
    let output = prepare_output(name)?;
    let (mut cx, window) = open_window(size, scale, view)?;
    let actual = capture(&mut cx, window)?;
    check_size(&actual, size, scale)?;
    check_reference(name, name, &output, &actual)
}

/// Capture as many stages of the scene as the oracle needs on the same device.
pub struct OracleViews {
    cx: HeadlessAppContext,
    window: AnyWindowHandle,
}

impl OracleViews {
    pub fn capture(&mut self, view: impl Render + 'static) -> Result<RgbaImage> {
        // Opening another window would create a new D3D11 device.
        self.cx.update_window(self.window, |_, window, app| {
            window.replace_root(app, |_, _| view);
        })?;
        capture(&mut self.cx, self.window)
    }
}

pub fn screenshot_with_oracle(
    name: &str,
    size: Size<Pixels>,
    scale: f32,
    view: impl Render + 'static,
    build_expected: impl FnOnce(&mut OracleViews) -> Result<RgbaImage>,
) -> Result<()> {
    screenshot_against_oracle(name, Some(name), size, scale, view, build_expected)
}

pub fn screenshot_against_oracle(
    name: &str,
    reference: Option<&str>,
    size: Size<Pixels>,
    scale: f32,
    view: impl Render + 'static,
    build_expected: impl FnOnce(&mut OracleViews) -> Result<RgbaImage>,
) -> Result<()> {
    let (mut cx, window) = open_window(size, scale, view)?;
    let actual = capture(&mut cx, window)?;
    let expected = build_expected(&mut OracleViews { cx, window })?;
    check_oracle(name, reference, size, scale, actual, expected)
}

/// Let the test drive both frames after the initial window and scale changes.
pub fn screenshot_after_update(
    name: &str,
    size: Size<Pixels>,
    scale: f32,
    update: impl FnOnce(&mut HeadlessAppContext, AnyWindowHandle) -> Result<()>,
    build_expected: impl FnOnce(&mut OracleViews) -> Result<RgbaImage>,
) -> Result<()> {
    let (mut cx, window) = open_window(size, scale, gpui::EmptyView)?;
    update(&mut cx, window)?;
    // The test app drew the dirty window. Another draw would capture frame three.
    let actual = cx.capture_screenshot(window)?;
    let expected = build_expected(&mut OracleViews { cx, window })?;
    check_oracle(name, None, size, scale, actual, expected)
}

fn check_oracle(
    name: &str,
    reference: Option<&str>,
    size: Size<Pixels>,
    scale: f32,
    actual: RgbaImage,
    expected: RgbaImage,
) -> Result<()> {
    let output = prepare_output(name)?;
    let differences = compare(&actual, &expected);
    if let Some(diff) = &differences {
        print_differences(&format!("{name} oracle"), diff);
    }
    let dimensions =
        check_size(&actual, size, scale).and_then(|()| check_size(&expected, size, scale));
    if dimensions.is_err() || !differences.is_some_and(|diff| diff.changed_pixels == 0) {
        fs::create_dir_all(&output)?;
        actual.save(output.join(format!("{name}-actual.png")))?;
        expected.save(output.join(format!("{name}-oracle.png")))?;
        diff_image_with_limit(&actual, Some(&expected), 0)
            .save(output.join(format!("{name}-diff.png")))?;
        dimensions.with_context(|| format!("{name}: see {}", output.display()))?;
        bail!(
            "{name}: expected an exact oracle match. See {}",
            output.display()
        );
    }
    if let Some(reference) = reference {
        check_reference(name, reference, &output, &actual)?;
    }
    Ok(())
}

fn print_differences(name: &str, diff: &Differences) {
    println!(
        "{name}: max channel difference {}, changed pixels {}, pixels over {CHANNEL_LIMIT}: {}",
        diff.max_channel, diff.changed_pixels, diff.over_limit
    );
}

fn prepare_output(name: &str) -> Result<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = root.ancestors().nth(2).context("missing workspace root")?;
    let output = workspace.join("target").join("glass-screenshots");
    for suffix in ["actual", "oracle", "diff"] {
        let file = output.join(format!("{name}-{suffix}.png"));
        if let Err(error) = fs::remove_file(&file)
            && error.kind() != ErrorKind::NotFound
        {
            return Err(error).with_context(|| format!("removing {}", file.display()));
        }
    }

    Ok(output)
}

fn check_reference(
    name: &str,
    reference_name: &str,
    output: &Path,
    actual: &RgbaImage,
) -> Result<()> {
    let references = Path::new(env!("CARGO_MANIFEST_DIR")).join("references");
    let path = references.join(format!("{reference_name}.png"));
    let actual_path = output.join(format!("{name}-actual.png"));
    let diff_path = output.join(format!("{name}-diff.png"));
    let reference = image::open(&path).map(|image| image.into_rgba8());
    let reason = match &reference {
        Err(error) => format!("could not read {}: {error}", path.display()),
        Ok(image) => match compare(actual, image) {
            None => format!(
                "expected {:?}, captured {:?}",
                image.dimensions(),
                actual.dimensions()
            ),
            Some(diff) => {
                print_differences(name, &diff);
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

    fs::create_dir_all(output)?;
    actual.save(&actual_path)?;
    diff_image(actual, reference.as_ref().ok()).save(&diff_path)?;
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
