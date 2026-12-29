use anyhow::{Result, ensure};
use gpui::{Window, canvas, div, prelude::*, px, rgb, size};

use super::{check_stage, crop, maximum, region, with_blur, wrong_order};
use crate::scenes::TEXT;
use crate::screenshot::{FAMILY, OracleViews, screenshot_blur};

const BAR: [u32; 4] = [240, 72, 456, 112];
const LABEL: [u32; 4] = [552, 96, 120, 48];
const BUBBLE: [u32; 4] = [456, 88, 152, 80];
const STACK: [([u32; 4], f32); 3] = [
    ([64, 48, 256, 112], 20.),
    ([152, 80, 256, 112], 8.),
    ([240, 112, 256, 112], 3.),
];

#[derive(Clone, Copy)]
enum Scene {
    Page,
    Label,
    Bar,
    BarLabel,
    Bubble,
    Stack(usize),
}

fn pane([x, y, w, h]: [u32; 4], sigma: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| window.paint_blurred_backdrop(bounds, px(0.), px(sigma)),
    )
    .absolute()
    .left(px(x as f32))
    .top(px(y as f32))
    .w(px(w as f32))
    .h(px(h as f32))
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = div()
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
        let block = |x, w| {
            div()
                .absolute()
                .left(px(x))
                .top(px(32.))
                .w(px(w))
                .h(px(208.))
                .bg(gpui::black())
        };
        if let Self::Stack(n) = *self {
            // Keep a black/white edge in each overlap. The right edge is beyond pane one.
            let mut page = page
                .child(
                    div()
                        .absolute()
                        .left(px(128.))
                        .top(px(32.))
                        .w(px(320.))
                        .h(px(208.))
                        .bg(gpui::white()),
                )
                .child(block(204., 148.));
            for &(bounds, sigma) in &STACK[..n] {
                page = page.child(pane(bounds, sigma));
            }
            return page;
        }
        let [x, y, w, h] = LABEL.map(|v| px(v as f32));
        let label = div()
            .absolute()
            .left(x)
            .top(y)
            .w(w)
            .h(h)
            .bg(rgb(0x182338))
            .text_color(gpui::white())
            .child(
                div()
                    .absolute()
                    .left(px(12.))
                    .top(px(8.))
                    .child("Glass bar"),
            );
        let page = page.child(block(488., 36.));
        match self {
            Self::Page => page,
            Self::Label => page.child(label),
            Self::Bar => page.child(pane(BAR, 10.)),
            Self::BarLabel => page.child(pane(BAR, 10.)).child(label),
            Self::Bubble => page
                .child(pane(BAR, 10.))
                .child(label)
                .child(pane(BUBBLE, 3.)),
            Self::Stack(_) => unreachable!(),
        }
    }
}

#[test]
fn blur_on_blur() -> Result<()> {
    let bar = region(BAR, 1);
    let label = region(LABEL, 1);
    let bubble = region(BUBBLE, 1);
    screenshot_blur(
        "blur_on_blur",
        Some("blur_on_blur"),
        (size(px(720.), px(288.)), 1.),
        Scene::Bubble,
        bubble.clone(),
        3.,
        |views| {
            let page = views.capture(Scene::Page)?;
            let labelled = views.capture(Scene::Label)?;
            let bare = views.capture(Scene::Bar)?;
            let expected = check_stage("bar", &bare, &page, &bar, 10.)?;
            wrong_order(
                "label too early",
                &expected,
                &labelled,
                &bar,
                10.,
                Some(&label),
            )?;

            // The opaque backing makes every label pixel independent of the bar.
            let before = views.capture(Scene::BarLabel)?;
            let mut composite = bare.clone();
            image::imageops::replace(
                &mut composite,
                &crop(&labelled, &label),
                LABEL[0].into(),
                LABEL[1].into(),
            );
            let diff = maximum(&before, &composite);
            println!("bar plus label: exact max {diff}");
            ensure!(
                diff == 0,
                "bar changed outside the label or label was obscured"
            );
            ensure!(
                crop(&before, &(552..608, 96..144))
                    .pixels()
                    .any(|p| p[0] > 128),
                "bubble misses label ink"
            );

            let expected = with_blur(&before, &bubble, 3.);
            wrong_order(
                "bubble missing bar blur",
                &expected,
                &labelled,
                &bubble,
                3.,
                None,
            )?;
            wrong_order("bubble missing label", &expected, &bare, &bubble, 3., None)?;
            Ok(expected)
        },
    )
}

#[test]
fn blur_stack() -> Result<()> {
    let mut views = OracleViews::new(size(px(720.), px(288.)), 1.)?;
    let mut before = views.capture(Scene::Stack(0))?;
    assert_eq!(before.dimensions(), (720, 288));
    let mut previous = None;
    for (i, (bounds, sigma)) in STACK.into_iter().enumerate() {
        let name = format!("stack pane {}", i + 1);
        let actual = views.capture(Scene::Stack(i + 1))?;
        let glass = region(bounds, 1);
        let expected = check_stage(&name, &actual, &before, &glass, sigma.into())?;
        if let Some(earlier) = previous {
            wrong_order(&name, &expected, &earlier, &glass, sigma.into(), None)?;
        } else {
            ensure!(maximum(&expected, &before) > 2, "first pane has no effect");
        }
        previous = Some(before);
        before = actual;
    }
    Ok(())
}
