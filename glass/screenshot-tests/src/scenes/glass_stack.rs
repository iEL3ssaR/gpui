use std::ops::Range;

use anyhow::Result;
use gpui::{Window, canvas, div, point, prelude::*, px, rgb, size};
use image::RgbaImage;

use super::TEXT;
use crate::oracle::{restore_item, shift_pixels};
use crate::screenshot::{FAMILY, screenshot_against_oracle};

enum Glass {
    Paragraph,
    Page,
    BarAndBubble { shifted: bool },
    Stack,
}

fn pane(x: f32, y: f32, w: f32, h: f32, offset: Option<(f32, f32)>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| match offset {
            Some((dx, dy)) => {
                window.paint_backdrop_with_offset(bounds, px(16.), point(px(dx), px(dy)))
            }
            None => window.paint_backdrop(bounds, px(16.)),
        },
    )
    .absolute()
    .left(px(x))
    .top(px(y))
    .w(px(w))
    .h(px(h))
}

impl Render for Glass {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let paragraph = div()
            .size_full()
            .bg(rgb(0xfaf8f2))
            .font_family(FAMILY)
            .text_size(px(20.))
            .line_height(px(30.))
            .child(
                div()
                    .absolute()
                    .left(px(40.))
                    .top(px(24.))
                    .w(px(480.))
                    .text_color(rgb(0x182338))
                    .child(TEXT),
            );
        let label = div()
            .absolute()
            .left(px(564.))
            .top(px(104.))
            .text_color(rgb(0xc42232))
            .child("Glass bar");
        match *self {
            Self::Paragraph => paragraph,
            Self::Page => paragraph.child(label),
            Self::BarAndBubble { shifted } => paragraph
                .child(pane(240., 72., 456., 112., shifted.then_some((12., 8.))))
                .child(label)
                .child(pane(456., 88., 152., 80., shifted.then_some((-6., 10.)))),
            Self::Stack => paragraph
                .child(pane(64., 48., 256., 112., Some((12., 8.))))
                .child(pane(152., 80., 256., 112., Some((-6., 10.))))
                .child(pane(240., 112., 256., 112., Some((8., -6.)))),
        }
    }
}

fn changed_pixels(a: &RgbaImage, b: &RgbaImage, columns: Range<u32>, rows: Range<u32>) -> usize {
    rows.map(|y| columns.clone().filter(|&x| a[(x, y)] != b[(x, y)]).count())
        .sum()
}

#[test]
fn glass_on_glass() -> Result<()> {
    screenshot_against_oracle(
        "glass_on_glass",
        None,
        size(px(720.), px(288.)),
        1.,
        Glass::BarAndBubble { shifted: true },
        |views| {
            let before = views.capture(Glass::Paragraph)?;
            let page = views.capture(Glass::Page)?;
            let mut expected = page.clone();
            shift_pixels(&mut expected, &before, 240..696, 72..184, (12, 8));
            restore_item(
                &mut expected,
                &before,
                &page,
                (240..696, 72..184),
                (552..680, 96..144),
            );

            // The bubble reads 462..614 × 78..158. Check the shifted paragraph
            // and the restored label separately on either side of the margin.
            let bar = expected.clone();
            let moved = changed_pixels(&bar, &before, 462..552, 78..158);
            let ink = changed_pixels(&bar, &before, 552..614, 96..144);
            let total = changed_pixels(&page, &before, 552..680, 96..144);
            assert!(moved > 0, "bubble misses the shifted paragraph");
            assert!(
                ink > 0 && ink < total,
                "bubble reads {ink} of {total} label pixels"
            );
            shift_pixels(&mut expected, &bar, 456..608, 88..168, (-6, 10));
            Ok(expected)
        },
    )
}

#[test]
fn glass_stack() -> Result<()> {
    screenshot_against_oracle(
        "glass_stack",
        None,
        size(px(720.), px(288.)),
        1.,
        Glass::Stack,
        |views| {
            let mut expected = views.capture(Glass::Paragraph)?;
            let before = expected.clone();
            shift_pixels(&mut expected, &before, 64..320, 48..160, (12, 8));

            let first = expected.clone();
            let from_first = changed_pixels(&first, &before, 158..414, 70..182);
            assert!(from_first > 0, "second pane misses the first shift");
            shift_pixels(&mut expected, &first, 152..408, 80..192, (-6, 10));

            let second = expected.clone();
            let from_second = changed_pixels(&second, &first, 232..488, 118..230);
            assert!(from_second > 0, "third pane misses the second shift");
            shift_pixels(&mut expected, &second, 240..496, 112..224, (8, -6));
            Ok(expected)
        },
    )
}

#[test]
fn glass_on_glass_unchanged() -> Result<()> {
    screenshot_against_oracle(
        "glass_on_glass_unchanged",
        None,
        size(px(720.), px(288.)),
        1.,
        Glass::BarAndBubble { shifted: false },
        |views| views.capture(Glass::Page),
    )
}
