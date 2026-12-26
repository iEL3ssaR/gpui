mod order;

use std::ops::Range;

use anyhow::Result;
use gpui::{Bounds, Window, canvas, div, point, prelude::*, px, rgb, size};

use super::{Paragraph, Rectangles};
use crate::oracle::gaussian;
use crate::screenshot::{screenshot_against_oracle, screenshot_blur};

#[derive(Clone, Copy)]
enum Page {
    Paragraph,
    Rectangles,
    Stripes,
    Blocks,
    Flat,
}

#[derive(Clone, Copy)]
struct Pane {
    // Logical pixels, independent of the oracle's device-pixel ranges.
    bounds: [f32; 4],
    blur: Option<f32>,
}

struct Scene {
    page: Page,
    pane: Option<Pane>,
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let white = |x, y, w, h| {
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(w))
                .h(px(h))
                .bg(rgb(0xffffff))
        };
        let page = div().size_full();
        let page = match self.page {
            Page::Paragraph => page.child(cx.new(|_| Paragraph { backdrop: false })),
            Page::Rectangles => page.child(cx.new(|_| Rectangles { backdrop: false })),
            Page::Stripes => page
                .bg(rgb(0))
                .child(white(0., 0., 30., 96.))
                .child(white(0., 0., 128., 30.)),
            Page::Blocks => page
                .bg(rgb(0))
                .child(white(24., 44., 200., 200.))
                .child(white(264., 0., 56., 124.)),
            Page::Flat => page.bg(rgb(0x36c5ac)),
        };
        page.when_some(self.pane, |page, pane| {
            page.child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        let [x, y, w, h] = pane.bounds;
                        let bounds = Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
                        match pane.blur {
                            Some(sigma) => window.paint_blurred_backdrop(bounds, px(0.), px(sigma)),
                            None => window.paint_backdrop(bounds, px(0.)),
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
        })
    }
}

fn check_gaussian(
    name: &str,
    reference: Option<&str>,
    page: Page,
    (width, height, scale): (f32, f32, f32),
    bounds: [f32; 4],
    sigma: f32,
    (columns, rows): (Range<u32>, Range<u32>),
) -> Result<()> {
    screenshot_blur(
        name,
        reference,
        (size(px(width), px(height)), scale),
        Scene {
            page,
            pane: Some(Pane {
                bounds,
                blur: Some(sigma),
            }),
        },
        (columns.clone(), rows.clone()),
        |views| {
            // The pane comes last. Its entire input and the untouched exterior
            // therefore come from the same capture without the pane.
            let mut expected = views.capture(Scene { page, pane: None })?;
            let origin = (columns.start, rows.start);
            let crop = gaussian(&expected, columns, rows, f64::from(sigma * scale));
            image::imageops::replace(&mut expected, &crop, origin.0.into(), origin.1.into());
            Ok(expected)
        },
    )
}

#[test]
fn blur_paragraph() -> Result<()> {
    check_gaussian(
        "blur_paragraph",
        Some("blur_paragraph"),
        Page::Paragraph,
        (560., 288., 2.),
        [160., 80., 240., 128.],
        10.25,
        (320..800, 160..416),
    )
}

#[test]
fn blur_rectangles() -> Result<()> {
    check_gaussian(
        "blur_rectangles",
        None,
        Page::Rectangles,
        (384., 192., 1.),
        [128., 16., 240., 72.],
        3.,
        (128..368, 16..88),
    )
}

#[test]
fn blur_at_window_edge() -> Result<()> {
    check_gaussian(
        "blur_at_window_edge",
        None,
        Page::Stripes,
        (128., 96., 1.),
        [0., 0., 96., 72.],
        6.,
        (0..96, 0..72),
    )
}

#[test]
fn blur_strongest() -> Result<()> {
    check_gaussian(
        "blur_strongest",
        None,
        Page::Blocks,
        (320., 288., 1.),
        [60., 24., 240., 240.],
        40.,
        (60..300, 24..264),
    )
}

#[test]
fn blur_flat() -> Result<()> {
    for sigma in [3., 20.] {
        screenshot_against_oracle(
            &format!("blur_flat_{sigma}"),
            None,
            size(px(160.), px(112.)),
            1.,
            Scene {
                page: Page::Flat,
                pane: Some(Pane {
                    bounds: [16., 16., 128., 80.],
                    blur: Some(sigma),
                }),
            },
            |views| {
                views.capture(Scene {
                    page: Page::Flat,
                    pane: None,
                })
            },
        )?;
    }
    Ok(())
}

#[test]
fn blur_zero() -> Result<()> {
    let scene = |blur| Scene {
        page: Page::Rectangles,
        pane: Some(Pane {
            bounds: [64., 24., 256., 128.],
            blur,
        }),
    };
    screenshot_against_oracle(
        "blur_zero",
        None,
        size(px(384.), px(192.)),
        1.,
        scene(Some(0.)),
        |views| views.capture(scene(None)),
    )
}
