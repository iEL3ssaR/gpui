use std::{
    borrow::Cow,
    env, fs,
    io::ErrorKind,
    ops::Range,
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
    CHANNEL_LIMIT, Differences, PIXEL_LIMIT, compare, compare_blur, diff_image,
    diff_image_with_limit,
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
    pub fn new(size: Size<Pixels>, scale: f32) -> Result<Self> {
        let (cx, window) = open_window(size, scale, gpui::EmptyView)?;
        Ok(Self { cx, window })
    }

    /// Read the scene already drawn by the parent update, without drawing frame three.
    pub fn after_update(
        &mut self,
        update: impl FnOnce(&mut HeadlessAppContext, AnyWindowHandle) -> Result<()>,
    ) -> Result<RgbaImage> {
        update(&mut self.cx, self.window)?;
        self.cx.capture_screenshot(self.window)
    }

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
    let output = prepare_output(name)?;
    let (mut cx, window) = open_window(size, scale, view)?;
    let actual = capture(&mut cx, window)?;
    let expected = build_expected(&mut OracleViews { cx, window })?;
    check_oracle(name, reference, &output, size, scale, actual, expected)
}

/// Let the test drive both frames after the initial window and scale changes.
pub fn screenshot_after_update(
    name: &str,
    size: Size<Pixels>,
    scale: f32,
    update: impl FnOnce(&mut HeadlessAppContext, AnyWindowHandle) -> Result<()>,
    build_expected: impl FnOnce(&mut OracleViews) -> Result<RgbaImage>,
) -> Result<()> {
    let output = prepare_output(name)?;
    let mut views = OracleViews::new(size, scale)?;
    let actual = views.after_update(update)?;
    let expected = build_expected(&mut views)?;
    check_oracle(name, None, &output, size, scale, actual, expected)
}

fn check_oracle(
    name: &str,
    reference: Option<&str>,
    output: &Path,
    size: Size<Pixels>,
    scale: f32,
    actual: RgbaImage,
    expected: RgbaImage,
) -> Result<()> {
    let differences = compare(&actual, &expected);
    if let Some(diff) = &differences {
        print_differences(&format!("{name} oracle"), diff);
    }
    let dimensions =
        check_size(&actual, size, scale).and_then(|()| check_size(&expected, size, scale));
    if dimensions.is_err() || !differences.is_some_and(|diff| diff.changed_pixels == 0) {
        save_failure(name, output, &actual, &expected, |_, _| 0)?;
        dimensions.with_context(|| format!("{name}: see {}", output.display()))?;
        bail!(
            "{name}: expected an exact oracle match. See {}",
            output.display()
        );
    }
    if let Some(reference) = reference {
        check_reference(name, reference, output, &actual)?;
    }
    Ok(())
}

pub fn gaussian_limit(device_sigma: f64) -> u8 {
    if device_sigma == 0. {
        0
    } else if device_sigma < 8. {
        2
    } else {
        4
    }
}

pub fn screenshot_blur(
    name: &str,
    reference: Option<&str>,
    (size, scale): (Size<Pixels>, f32),
    view: impl Render + 'static,
    glass: (Range<u32>, Range<u32>),
    device_sigma: f64,
    build_expected: impl FnOnce(&mut OracleViews) -> Result<RgbaImage>,
) -> Result<()> {
    let output = prepare_output(name)?;
    let (mut cx, window) = open_window(size, scale, view)?;
    let actual = capture(&mut cx, window)?;
    let expected = build_expected(&mut OracleViews { cx, window })?;
    check_blur(
        name,
        &output,
        (size, scale),
        &actual,
        &expected,
        glass,
        gaussian_limit(device_sigma),
    )?;
    if let Some(reference) = reference {
        check_reference_with_limit(name, reference, &output, &actual, Some(4))?;
    }
    Ok(())
}

pub fn check_blur(
    name: &str,
    output: &Path,
    (size, scale): (Size<Pixels>, f32),
    actual: &RgbaImage,
    expected: &RgbaImage,
    glass: (Range<u32>, Range<u32>),
    limit: u8,
) -> Result<()> {
    let differences = compare_blur(actual, expected, &glass);
    if let Some(diff) = &differences {
        println!(
            "{name} blur: max channel difference inside {}, outside {}",
            diff.inside, diff.outside
        );
    }
    let dimensions =
        check_size(actual, size, scale).and_then(|()| check_size(expected, size, scale));
    if dimensions.is_err() || !differences.is_some_and(|diff| diff.matches(limit)) {
        let (columns, rows) = glass;
        save_failure(name, output, actual, expected, |x, y| {
            if columns.contains(&x) && rows.contains(&y) {
                limit
            } else {
                0
            }
        })?;
        dimensions.with_context(|| format!("{name}: see {}", output.display()))?;
        bail!(
            "{name}: allowed {limit} levels inside the glass and 0 outside. See {}",
            output.display()
        );
    }
    Ok(())
}

fn save_failure(
    name: &str,
    output: &Path,
    actual: &RgbaImage,
    expected: &RgbaImage,
    limit: impl Fn(u32, u32) -> u8,
) -> Result<()> {
    fs::create_dir_all(output)?;
    actual.save(output.join(format!("{name}-actual.png")))?;
    expected.save(output.join(format!("{name}-oracle.png")))?;
    diff_image_with_limit(actual, Some(expected), limit)
        .save(output.join(format!("{name}-diff.png")))?;
    Ok(())
}

fn print_differences(name: &str, diff: &Differences) {
    println!(
        "{name}: max channel difference {}, changed pixels {}, pixels over {CHANNEL_LIMIT}: {}",
        diff.max_channel, diff.changed_pixels, diff.over_limit
    );
}

pub fn prepare_output(name: &str) -> Result<PathBuf> {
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
    check_reference_with_limit(name, reference_name, output, actual, None)
}

fn check_reference_with_limit(
    name: &str,
    reference_name: &str,
    output: &Path,
    actual: &RgbaImage,
    strict_max: Option<u8>,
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
                if let Some(limit) = strict_max {
                    if diff.max_channel <= limit {
                        return Ok(());
                    }
                    format!("largest difference {}, allowed {limit}", diff.max_channel)
                } else {
                    if diff.matches() {
                        return Ok(());
                    }
                    format!(
                        "{} pixels over the channel limit, allowed {PIXEL_LIMIT}",
                        diff.over_limit
                    )
                }
            }
        },
    };

    fs::create_dir_all(output)?;
    actual.save(&actual_path)?;
    let reference = reference.as_ref().ok();
    match strict_max {
        Some(limit) => diff_image_with_limit(actual, reference, |_, _| limit),
        None => diff_image(actual, reference),
    }
    .save(&diff_path)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, size};

    #[test]
    fn blur_failure_saves_only_region_violations_in_the_diff() -> Result<()> {
        let name = "fake_blur_diff";
        let output = prepare_output(name)?;
        let expected = RgbaImage::new(4, 2);
        let mut actual = expected.clone();
        actual[(1, 0)][0] = 2;
        let check = |image: &RgbaImage| {
            check_blur(
                name,
                &output,
                (size(px(4.), px(2.)), 1.),
                image,
                &expected,
                (1..3, 0..1),
                2,
            )
        };
        let passing = check(&actual);
        prepare_output(name)?;
        actual[(2, 0)][1] = 3;
        actual[(1, 1)][3] = 1;
        let result = check(&actual);
        let [saved, oracle, diff] = ["actual", "oracle", "diff"]
            .map(|suffix| image::open(output.join(format!("{name}-{suffix}.png"))));
        prepare_output(name)?;
        passing?;
        assert!(result.is_err());
        assert_eq!(saved?.into_rgba8(), actual);
        assert_eq!(oracle?.into_rgba8(), expected);
        let diff = diff?.into_rgba8();
        assert_eq!(diff[(1, 0)], diff[(0, 0)]);
        assert_ne!(diff[(2, 0)], diff[(0, 0)]);
        assert_eq!(diff[(1, 1)], diff[(2, 0)]);
        Ok(())
    }

    fn check_cleanup(name: &str, run: impl FnOnce() -> Result<()>) -> Result<()> {
        let output = prepare_output(name)?;
        fs::create_dir_all(&output)?;
        let files =
            ["actual", "oracle", "diff"].map(|suffix| output.join(format!("{name}-{suffix}.png")));
        let neighbours = [
            output.join(format!("{name}_next-actual.png")),
            output.join(format!("{name}-actual-actual.png")),
        ];
        for path in files.iter().chain(&neighbours) {
            fs::write(path, b"old")?;
        }
        let result = run();
        let stale = files.each_ref().map(|path| path.exists());
        let kept = neighbours.each_ref().map(|path| fs::read(path).ok());
        for path in files.iter().chain(&neighbours) {
            if path.try_exists()? {
                fs::remove_file(path)?;
            }
        }
        assert_eq!(result.unwrap_err().to_string(), "deliberate failure");
        assert_eq!(kept, [Some(b"old".to_vec()), Some(b"old".to_vec())]);
        assert_eq!(stale, [false; 3]);
        Ok(())
    }

    #[test]
    fn cleanup_before_build_expected_fails() -> Result<()> {
        let name = "fake_oracle_cleanup";
        check_cleanup(name, || {
            screenshot_against_oracle(
                name,
                None,
                size(px(8.), px(8.)),
                1.,
                gpui::EmptyView,
                |_| bail!("deliberate failure"),
            )
        })
    }

    #[test]
    fn cleanup_before_update_fails() -> Result<()> {
        let name = "fake_update_cleanup";
        check_cleanup(name, || {
            screenshot_after_update(
                name,
                size(px(8.), px(8.)),
                1.,
                |_, _| bail!("deliberate failure"),
                |_| bail!("unexpected oracle call"),
            )
        })
    }
}
