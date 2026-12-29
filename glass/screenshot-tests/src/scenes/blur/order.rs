use anyhow::{Result, ensure};
use gpui::{Bounds, Pixels, Window, canvas, div, fill, point, prelude::*, px, rgba, size, white};
use image::RgbaImage;

use crate::compare::compare_blur;
use crate::oracle::gaussian;
use crate::screenshot::{FAMILY, screenshot_against_oracle, screenshot_blur};

const GLASS: (std::ops::Range<u32>, std::ops::Range<u32>) = (64..256, 32..160);
const SIGMA: f32 = 6.;

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Solid,
    Text,
    LaterNeighbor,
    InLayer,
    EarlierNeighbor,
}

#[derive(Clone, Copy)]
struct Page {
    glass: bool,
    item: Option<Item>,
    layer: bool,
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
}

impl Page {
    fn paint(self, window: &mut Window) {
        let neighbor = || fill(rect(257., 48., 17., 96.), white());
        if self.item == Some(Item::EarlierNeighbor) {
            window.paint_quad(neighbor());
        }
        if self.glass {
            window.paint_blurred_backdrop(rect(64., 32., 192., 128.), px(0.), px(SIGMA));
        }
        if self.item == Some(Item::Solid) {
            // The opaque pass draws white first. Only the restored depth
            // buffer keeps the ordinary quad pass from drawing red over it.
            window.paint_quad(fill(rect(160., 80., 32., 32.), rgba(0xff000080)));
        }
        match self.item {
            Some(Item::Solid | Item::InLayer) => {
                window.paint_quad(fill(rect(152., 72., 48., 48.), white()));
            }
            Some(Item::LaterNeighbor) => window.paint_quad(neighbor()),
            _ => {}
        }
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = *self;
        div()
            .size_full()
            .bg(gpui::black())
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        window.paint_quad(fill(rect(88., 48., 16., 96.), white()));
                        if page.layer {
                            window.paint_layer(|window| page.paint(window));
                        } else {
                            page.paint(window);
                        }
                    },
                )
                .size_full(),
            )
            .when(page.item == Some(Item::Text), |page| {
                page.child(
                    div()
                        .absolute()
                        .left(px(130.))
                        .top(px(64.))
                        .font_family(FAMILY)
                        .text_size(px(48.))
                        .line_height(px(64.))
                        .text_color(white())
                        .child("HHH"),
                )
            })
    }
}

fn expected_blur(name: &str, before: &RgbaImage, wrong: &RgbaImage) -> Result<RgbaImage> {
    let blur = |image| gaussian(image, GLASS.0, GLASS.1, SIGMA.into());
    let right = blur(before);
    let wrong_crop = blur(wrong);
    let mut count = 0;
    let mut maximum = 0;
    for (x, y, pixel) in right.enumerate_pixels() {
        let at = (x + GLASS.0.start, y + GLASS.1.start);
        // A ghost must be visible even where the foreground doesn't cover it.
        if before[at] == wrong[at] {
            let delta = pixel
                .0
                .into_iter()
                .zip(wrong_crop[(x, y)].0)
                .map(|(a, b)| a.abs_diff(b))
                .max()
                .unwrap();
            maximum = maximum.max(delta);
            count += usize::from(delta >= 40);
        }
    }
    println!("{name} wrong order: {count} exposed pixels differ by 40 or more, max {maximum}");
    ensure!(count >= 100, "{name}: too few pixels would reveal a ghost");
    let mut expected = before.clone();
    image::imageops::replace(
        &mut expected,
        &right,
        GLASS.0.start.into(),
        GLASS.1.start.into(),
    );
    Ok(expected)
}

fn later(name: &str, item: Item) -> Result<()> {
    let actual = Page {
        glass: true,
        item: Some(item),
        layer: item == Item::InLayer,
    };
    screenshot_against_oracle(name, None, size(px(320.), px(192.)), 1., actual, |views| {
        let glass = views.capture(Page {
            item: None,
            ..actual
        })?;
        let before = views.capture(Page {
            glass: false,
            item: None,
            ..actual
        })?;
        let mut page = views.capture(Page {
            glass: false,
            ..actual
        })?;
        // Only the deliberately wrong Gaussian sees the later item.
        let expected = expected_blur(name, &before, &page)?;
        let diff = compare_blur(&glass, &expected, &GLASS).unwrap();
        println!(
            "{name} glass alone: max inside {}, outside {}",
            diff.inside, diff.outside
        );
        ensure!(diff.matches(2), "{name}: glass alone failed Gaussian check");

        // Preserve the page on the item and outside the pane. Use the actual
        // ink mask, including partially covered pixels, rather than a text box.
        for (x, y, pixel) in page.enumerate_pixels_mut() {
            let inside = GLASS.0.contains(&x) && GLASS.1.contains(&y);
            if *pixel == before[(x, y)] {
                if inside {
                    *pixel = glass[(x, y)];
                }
            } else if item == Item::Text {
                ensure!(
                    inside && glass[(x, y)] == before[(x, y)],
                    "ink off flat glass at {x},{y}"
                );
            }
        }
        Ok(page)
    })
}

#[test]
fn blur_under_solid() -> Result<()> {
    later("blur_under_solid", Item::Solid)
}

#[test]
fn blur_under_text() -> Result<()> {
    later("blur_under_text", Item::Text)
}

#[test]
fn blur_before_neighbor() -> Result<()> {
    later("blur_before_neighbor", Item::LaterNeighbor)
}

#[test]
fn blur_in_layer() -> Result<()> {
    later("blur_in_layer", Item::InLayer)
}

#[test]
fn blur_after_neighbor() -> Result<()> {
    let actual = Page {
        glass: true,
        item: Some(Item::EarlierNeighbor),
        layer: false,
    };
    screenshot_blur(
        "blur_after_neighbor",
        None,
        (size(px(320.), px(192.)), 1.),
        actual,
        GLASS,
        SIGMA.into(),
        |views| {
            // Here the neighbor is part of the background. Omitting it is wrong.
            let before = views.capture(Page {
                glass: false,
                ..actual
            })?;
            let without = views.capture(Page {
                glass: false,
                item: None,
                ..actual
            })?;
            expected_blur("blur_after_neighbor", &before, &without)
        },
    )
}
