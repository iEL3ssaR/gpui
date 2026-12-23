use anyhow::Result;
use gpui::{FontWeight, Window, canvas, div, point, prelude::*, px, rgb, size};

use crate::oracle::shift_pixels;
use crate::screenshot::{FAMILY, screenshot, screenshot_against, screenshot_with_oracle};

struct Rectangles;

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
    }
}

#[test]
fn rectangles() -> Result<()> {
    screenshot("rectangles", size(px(384.0), px(192.0)), 1.0, Rectangles)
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
            .when(self.backdrop, |paragraph| {
                paragraph.child(
                    canvas(
                        |_, _, _| (),
                        |bounds, (), window, _| {
                            window.paint_backdrop(bounds, px(16.));
                        },
                    )
                    .absolute()
                    .size_full(),
                )
            })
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
    screenshot_against(
        "paragraph_with_backdrop",
        "paragraph",
        size(px(560.0), px(288.0)),
        2.0,
        Paragraph { backdrop: true },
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
