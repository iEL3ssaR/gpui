mod blur;
mod glass_stack;
mod solid_rectangles;

use anyhow::Result;
use gpui::{Bounds, FontWeight, Window, canvas, div, fill, point, prelude::*, px, rgb, rgba, size};

use crate::oracle::{restore_item, shift_pixels};
use crate::screenshot::{FAMILY, screenshot, screenshot_against_oracle, screenshot_with_oracle};

struct Rectangles {
    backdrop: bool,
}

impl Render for Rectangles {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x182338))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(16.0))
            .child(div().w(px(96.0)).h(px(128.0)).bg(rgb(0x36c5ac)))
            .child(
                div()
                    .w(px(96.0))
                    .h(px(128.0))
                    .rounded(px(12.0))
                    .bg(rgb(0xffbf55)),
            )
            .child(
                div()
                    .w(px(96.0))
                    .h(px(128.0))
                    .rounded(px(32.0))
                    .bg(rgb(0xec6681)),
            )
            .when(self.backdrop, |page| page.child(overlay()))
    }
}

#[test]
fn rectangles() -> Result<()> {
    screenshot(
        "rectangles",
        size(px(384.0), px(192.0)),
        1.0,
        Rectangles { backdrop: false },
    )
}

#[test]
fn rectangles_with_backdrop() -> Result<()> {
    screenshot_against_oracle(
        "rectangles_with_backdrop",
        Some("rectangles"),
        size(px(384.), px(192.)),
        1.,
        Rectangles { backdrop: true },
        |views| views.capture(Rectangles { backdrop: false }),
    )
}

fn overlay() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, (), window, _| window.paint_backdrop(bounds, px(16.)),
    )
    .absolute()
    .size_full()
}

const TEXT: &str = "At dawn the ferry slipped away from the quay. Across the water, \
    the first light caught the windows of the old station. A bright line ran \
    from each window to the edge of the boat, breaking into a thousand small \
    pieces as the bow turned towards the open sea and the town faded from view.";

struct Paragraph {
    backdrop: bool,
}

impl Render for Paragraph {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0xfaf8f2))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(480.0))
                    .font_family(FAMILY)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(20.0))
                    .line_height(px(30.0))
                    .text_color(rgb(0x182338))
                    .child(TEXT),
            )
            .when(self.backdrop, |page| page.child(overlay()))
    }
}

#[test]
fn paragraph() -> Result<()> {
    assert!(TEXT.chars().all(|ch| (' '..='~').contains(&ch)));
    screenshot(
        "paragraph",
        size(px(560.0), px(288.0)),
        2.0,
        Paragraph { backdrop: false },
    )
}

#[test]
fn paragraph_with_backdrop() -> Result<()> {
    screenshot_against_oracle(
        "paragraph_with_backdrop",
        Some("paragraph"),
        size(px(560.0), px(288.0)),
        2.0,
        Paragraph { backdrop: true },
        |views| views.capture(Paragraph { backdrop: false }),
    )
}

struct BeforeGlass;

impl BeforeGlass {
    fn content() -> gpui::Div {
        div()
            .absolute()
            .w(px(416.))
            .h(px(192.))
            .bg(rgb(0x182338))
            .child(
                div()
                    .absolute()
                    .left(px(32.))
                    .top(px(28.))
                    .w(px(144.))
                    .h(px(128.))
                    .bg(rgb(0x36c5ac)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(192.))
                    .top(px(48.))
                    .w(px(96.))
                    .h(px(120.))
                    .bg(rgb(0xffbf55)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(304.))
                    .top(px(32.))
                    .w(px(80.))
                    .h(px(112.))
                    .bg(rgb(0xec6681)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(48.))
                    .top(px(76.))
                    .font_family(FAMILY)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(24.))
                    .line_height(px(32.))
                    .text_color(rgb(0xffffff))
                    .child("The ferry slipped away at dawn."),
            )
    }
}

impl Render for BeforeGlass {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Self::content())
    }
}

struct Shifted;

impl Render for Shifted {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let origin = point(px(112.), px(60.));
        let offset = point(px(12.), px(8.));
        let glass = div()
            .absolute()
            .left(origin.x)
            .top(origin.y)
            .w(px(224.))
            .h(px(72.))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        window.paint_backdrop_with_offset(bounds, px(16.), offset);
                    },
                )
                .size_full(),
            );
        div().size_full().child(BeforeGlass::content()).child(glass)
    }
}

#[test]
fn backdrop_shifted() -> Result<()> {
    screenshot_with_oracle(
        "backdrop_shifted",
        size(px(416.), px(192.)),
        1.,
        Shifted,
        |views| {
            let before = views.capture(BeforeGlass)?;
            // Glass is painted last, so this also supplies the pixels outside it.
            let mut expected = before.clone();
            shift_pixels(&mut expected, &before, 112..336, 60..132, (12, 8));
            Ok(expected)
        },
    )
}

struct AtWindowEdge;

impl Render for AtWindowEdge {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Both stripes cross the pane boundary. The first row and column
        // must extend into the shifted copy where it reads outside the window.
        div()
            .size_full()
            .bg(rgb(0xffbf55))
            .child(
                div()
                    .absolute()
                    .left(px(24.))
                    .w(px(20.))
                    .h_full()
                    .bg(rgb(0x36c5ac)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(16.))
                    .w_full()
                    .h(px(16.))
                    .bg(rgb(0xec6681)),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    |bounds, (), window, _| {
                        window.paint_backdrop_with_offset(bounds, px(16.), point(px(12.), px(8.)));
                    },
                )
                .absolute()
                .w(px(72.))
                .h(px(56.)),
            )
    }
}

#[test]
fn backdrop_at_window_edge() -> Result<()> {
    screenshot(
        "backdrop_at_window_edge",
        size(px(96.), px(80.)),
        1.,
        AtWindowEdge,
    )
}

#[derive(Clone, Copy)]
enum OrderScene {
    Base,
    ReachAfter { glass: bool },
    ReachBefore { glass: bool },
    InLayer { glass: bool },
}

impl Render for OrderScene {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let scene = *self;
        // Even the background and stripe must stay out of the opaque pass.
        div()
            .size_full()
            .bg(rgba(0x182338f0))
            .child(
                div()
                    .absolute()
                    .left(px(124.))
                    .w(px(8.))
                    .h_full()
                    .bg(rgba(0x36c5accc)),
            )
            .when(matches!(scene, Self::ReachBefore { .. }), |base| {
                // The mark covers text, so its order exceeds the background's.
                base.child(
                    div()
                        .absolute()
                        .left(px(48.))
                        .top(px(19.))
                        .font_family(FAMILY)
                        .text_size(px(20.))
                        .line_height(px(24.))
                        .text_color(rgb(0xffffff))
                        .child("H"),
                )
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        let pane = |window: &mut Window| {
                            window.paint_backdrop_with_offset(
                                Bounds::new(point(px(64.), px(40.)), size(px(96.), px(56.))),
                                px(16.),
                                point(px(12.), px(8.)),
                            );
                        };
                        let orange = rgba(0xff8020cc);
                        let mark = |window: &mut Window| {
                            window.paint_quad(fill(
                                Bounds::new(point(px(48.), px(24.)), size(px(14.), px(14.))),
                                orange,
                            ));
                        };
                        match scene {
                            Self::Base => {}
                            Self::ReachAfter { glass } => {
                                if glass {
                                    pane(window);
                                }
                                mark(window);
                            }
                            Self::ReachBefore { glass } => {
                                mark(window);
                                if glass {
                                    pane(window);
                                }
                            }
                            Self::InLayer { glass } => window.paint_layer(|window| {
                                if glass {
                                    pane(window);
                                }
                                window.paint_quad(fill(
                                    Bounds::new(point(px(88.), px(56.)), size(px(8.), px(12.))),
                                    orange,
                                ));
                            }),
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}

#[test]
fn backdrop_reach_after() -> Result<()> {
    screenshot_with_oracle(
        "backdrop_reach_after",
        size(px(192.), px(112.)),
        1.,
        OrderScene::ReachAfter { glass: true },
        |views| {
            let before = views.capture(OrderScene::Base)?;
            let mut expected = views.capture(OrderScene::ReachAfter { glass: false })?;
            // The later mark must stay outside the pane, leaving its corner clear.
            shift_pixels(&mut expected, &before, 64..160, 40..96, (12, 8));
            Ok(expected)
        },
    )
}

#[test]
fn backdrop_reach_before() -> Result<()> {
    screenshot_with_oracle(
        "backdrop_reach_before",
        size(px(192.), px(112.)),
        1.,
        OrderScene::ReachBefore { glass: true },
        |views| {
            // Glass is last. Both the text and the mark must move into the pane.
            let before = views.capture(OrderScene::ReachBefore { glass: false })?;
            let mut expected = before.clone();
            shift_pixels(&mut expected, &before, 64..160, 40..96, (12, 8));
            Ok(expected)
        },
    )
}

#[test]
fn backdrop_in_layer() -> Result<()> {
    screenshot_with_oracle(
        "backdrop_in_layer",
        size(px(192.), px(112.)),
        1.,
        OrderScene::InLayer { glass: true },
        |views| {
            let before = views.capture(OrderScene::Base)?;
            let page = views.capture(OrderScene::InLayer { glass: false })?;
            let mut expected = page.clone();
            shift_pixels(&mut expected, &before, 64..160, 40..96, (12, 8));
            restore_item(
                &mut expected,
                &before,
                &page,
                (64..160, 40..96),
                (88..96, 56..68),
            );
            Ok(expected)
        },
    )
}
