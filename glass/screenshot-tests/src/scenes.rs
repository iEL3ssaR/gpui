use anyhow::Result;
use gpui::{FontWeight, Window, div, prelude::*, px, rgb, size};

use crate::screenshot::{FAMILY, screenshot};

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
            .child(div().w(px(96.0)).h(px(128.0)).bg(rgb(0x3665ac)))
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

struct Paragraph;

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
    }
}

#[test]
fn paragraph() -> Result<()> {
    assert!(TEXT.chars().all(|ch| (' '..='~').contains(&ch)));
    screenshot("paragraph", size(px(560.0), px(288.0)), 2.0, Paragraph)
}
