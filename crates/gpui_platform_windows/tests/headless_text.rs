#![cfg(all(target_os = "windows", feature = "d3d11"))]

use std::{borrow::Cow, sync::Arc};

use anyhow::Result;
use gpui::{
    FontWeight, HeadlessAppContext, TextRenderingMode, Window, black, div, font, prelude::*, px,
    size, white,
};
use gpui_renderer_d3d11::D3D11HeadlessRenderer;

const FAMILY: &str = "IBM Plex Sans";
const TEXT: &str = "Hello, GPUI!";

struct TextLine;

impl Render for TextLine {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(black())
            .font_family(FAMILY)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(24.0))
            .text_color(white())
            .child(TEXT)
    }
}

#[test]
fn headless_text_renders_in_grayscale() -> Result<()> {
    let text_system = gpui_platform_windows::text_system()?;
    text_system.add_fonts(vec![Cow::Borrowed(include_bytes!(
        "../../../assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf"
    ))])?;

    // Missing glyphs could make DirectWrite fall back to an installed font.
    let font_id = text_system.font_id(&font(FAMILY))?;
    for ch in TEXT.chars() {
        assert!(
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
    let window = cx.open_window(size(px(240.0), px(64.0)), |_, app| app.new(|_| TextLine))?;
    let image = cx.capture_screenshot(window.into())?;

    assert_eq!(image.get_pixel(0, 0).0, [0, 0, 0, 255]);
    assert!(
        image.pixels().any(|p| p[0] != 0),
        "no text on black background"
    );
    assert!(
        image.pixels().all(|p| p[0] == p[1] && p[1] == p[2]),
        "expected grayscale text without coloured edges"
    );
    Ok(())
}
