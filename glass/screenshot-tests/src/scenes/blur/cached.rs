use anyhow::Result;
use gpui::{
    Bounds, Entity, StyleRefinement, Window, canvas, div, point, prelude::*, px, rgb, size,
};

use super::{region, with_blur, wrong_order};
use crate::screenshot::{OracleViews, check_blur, prepare_output};

const PURPLE: u32 = 0x9835c9;
const YELLOW: u32 = 0xffbf55;

struct Page(u32);

impl Page {
    fn content(&self) -> gpui::Div {
        div().size_full().bg(rgb(0x182338)).child(
            div()
                .absolute()
                .left(px(80.))
                .w(px(32.))
                .h_full()
                .bg(rgb(self.0)),
        )
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.content()
    }
}

struct Pane {
    renders: usize,
}

impl Render for Pane {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        canvas(
            |_, _, _| (),
            |_, (), window, _| {
                let bounds = Bounds::new(point(px(32.), px(16.)), size(px(128.), px(80.)));
                window.paint_blurred_backdrop(bounds, px(0.), px(3.5));
            },
        )
        .size_full()
    }
}

struct Parent {
    page: Page,
    child: Entity<Pane>,
    renders: usize,
}

impl Render for Parent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        self.page.content().child(
            self.child
                .clone()
                .cached(StyleRefinement::default().w(px(192.)).h(px(112.))),
        )
    }
}

#[test]
fn cached_blur() -> Result<()> {
    let name = "cached_blur";
    let output = prepare_output(name)?;
    let size = size(px(192.), px(112.));
    let mut views = OracleViews::new(size, 2.)?;
    let actual = views.after_update(|cx, window| {
        let parent = cx.update_window(window, |_, window, app| {
            window.replace_root(app, |_, cx| Parent {
                page: Page(PURPLE),
                child: cx.new(|_| Pane { renders: 0 }),
                renders: 0,
            })
        })?;
        let counts = |p: &Parent, app: &gpui::App| (p.renders, p.child.read(app).renders);
        assert_eq!(parent.read_with(cx, counts), (1, 1));
        parent.update(cx, |p, cx| {
            p.page = Page(YELLOW);
            cx.notify();
        });
        assert_eq!(parent.read_with(cx, counts), (2, 1));
        Ok(())
    })?;
    let before = views.capture(Page(YELLOW))?;
    let stale = views.capture(Page(PURPLE))?;
    let glass = region([32, 16, 128, 80], 2);
    let expected = with_blur(&before, &glass, 7.);
    wrong_order(name, &expected, &stale, &glass, 7., None)?;
    check_blur(name, &output, (size, 2.), &actual, &expected, glass, 2)
}
