#[path = "../../../../../crates/gpui/src/scene/glass_backdrop/layout.rs"]
mod layout;

use anyhow::{Result, ensure};
use gpui::{Bounds, Window, black, canvas, fill, point, prelude::*, px, size, white};

use super::{check_stage, crop, maximum, region, with_blur};
use crate::screenshot::screenshot_against_oracle;

struct Page {
    close: bool,
    visible: std::ops::Range<usize>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let panes = layout::panes(self.close);
        let visible = self.visible.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let rect = |[x, y, w, h]: [u32; 4]| {
                    Bounds::new(
                        point(px(x as f32), px(y as f32)),
                        size(px(w as f32), px(h as f32)),
                    )
                };
                window.paint_quad(fill(bounds, black()));
                for pane in panes {
                    window.paint_quad(fill(rect(pane.block()), white()));
                }
                for pane in &panes[visible] {
                    window.paint_blurred_backdrop(
                        rect(pane.bounds),
                        px(pane.extra as f32),
                        px(pane.sigma),
                    );
                }
            },
        )
        .size_full()
    }
}

fn mixed(name: &str, close: bool, scale: u32) -> Result<()> {
    let page = |visible| Page { close, visible };
    screenshot_against_oracle(
        name,
        None,
        size(px(layout::width(close) as f32), px(layout::HEIGHT as f32)),
        scale as f32,
        page(0..6),
        |views| {
            let sharp = views.capture(page(0..0))?;
            let mut expected = sharp.clone();
            for (i, pane) in layout::panes(close).into_iter().enumerate() {
                // A glass-free frame releases scratch before each isolated draw.
                if i != 0 {
                    views.capture(page(0..0))?;
                }
                let solo = views.capture(page(i..i + 1))?;
                let glass = region(pane.bounds, scale);
                let sigma = f64::from(pane.sigma) * f64::from(scale);
                let label = format!("{name} pane {i} σ {}", pane.sigma);
                let blurred = check_stage(&label, &solo, &sharp, &glass, sigma)?;
                let control = if sigma == 0. {
                    with_blur(&sharp, &glass, 3. * f64::from(scale))
                } else {
                    blurred
                };
                ensure!(maximum(&control, &sharp) > 2, "{label}: no edge to blur");
                // Exact over the full image, including the gaps between panes.
                image::imageops::replace(
                    &mut expected,
                    &crop(&solo, &glass),
                    glass.0.start.into(),
                    glass.1.start.into(),
                );
            }
            Ok(expected)
        },
    )
}

#[test]
fn mixed_apart_1x() -> Result<()> {
    mixed("mixed_apart_1x", false, 1)
}

#[test]
fn mixed_apart_2x() -> Result<()> {
    mixed("mixed_apart_2x", false, 2)
}

#[test]
fn mixed_close_1x() -> Result<()> {
    mixed("mixed_close_1x", true, 1)
}

#[test]
fn mixed_close_2x() -> Result<()> {
    mixed("mixed_close_2x", true, 2)
}
