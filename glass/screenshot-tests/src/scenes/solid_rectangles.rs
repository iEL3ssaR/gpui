use anyhow::Result;
use gpui::{
    Bounds, Entity, Pixels, StyleRefinement, Window, canvas, div, fill, point, prelude::*, px, rgb,
    rgba, size,
};

use crate::oracle::{restore_item, shift_pixels};
use crate::screenshot::{FAMILY, screenshot_after_update, screenshot_against_oracle};

#[test]
fn backdrop_under_solid_rectangle() -> Result<()> {
    screenshot_against_oracle(
        "backdrop_under_solid_rectangle",
        None,
        size(px(192.), px(112.)),
        1.,
        Solids::Shifted,
        |views| {
            let before = views.capture(Solids::Before)?;
            let page = views.capture(Solids::Page)?;
            let mut expected = page.clone();
            shift_pixels(&mut expected, &before, 64..160, 40..96, (12, 8));
            // The teal under red stays teal. A red ghost at x=100..108 would be exposed.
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

fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
}

#[derive(Clone, Copy)]
enum Solids {
    Before,
    Page,
    Unchanged,
    Shifted,
}

impl Render for Solids {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(rgb(0x182338)).child(self.content())
    }
}

impl Solids {
    fn content(self) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.paint_quad(fill(rect(72., 44., 44., 36.), rgb(0x36c5ac)));
                let pane = rect(64., 40., 96., 56.);
                match self {
                    Self::Before => return,
                    Self::Page => {}
                    Self::Unchanged => window.paint_backdrop(pane, px(16.)),
                    Self::Shifted => {
                        window.paint_backdrop_with_offset(pane, px(16.), point(px(12.), px(8.)))
                    }
                }
                window.paint_quad(fill(rect(88., 56., 8., 12.), gpui::red()));
            },
        )
        .size_full()
    }
}

struct Stripes {
    clipped: bool,
    glass: bool,
}

impl Render for Stripes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let page = div()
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
                    .h(px(16.))
                    .w_full()
                    .bg(rgb(0xec6681)),
            );
        let (parent, pane) = if self.clipped {
            (
                div()
                    .absolute()
                    .left(px(24.))
                    .top(px(16.))
                    .w(px(48.))
                    .h(px(40.))
                    .overflow_hidden(),
                rect(8., 8., 80., 64.),
            )
        } else {
            (div().absolute().size_full(), rect(-12., -8., 84., 64.))
        };
        page.child(parent.when(self.glass, |parent| {
            parent.child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| window.paint_backdrop(pane, px(16.)),
                )
                .size_full(),
            )
        }))
    }
}

#[test]
fn backdrop_partly_outside_window() -> Result<()> {
    screenshot_against_oracle(
        "backdrop_partly_outside_window",
        None,
        size(px(96.), px(80.)),
        1.,
        Stripes {
            clipped: false,
            glass: true,
        },
        |views| {
            views.capture(Stripes {
                clipped: false,
                glass: false,
            })
        },
    )
}

#[test]
fn backdrop_clipped_by_parent() -> Result<()> {
    screenshot_against_oracle(
        "backdrop_clipped_by_parent",
        None,
        size(px(96.), px(80.)),
        2.,
        Stripes {
            clipped: true,
            glass: true,
        },
        |views| {
            views.capture(Stripes {
                clipped: true,
                glass: false,
            })
        },
    )
}

struct Label {
    glass: bool,
}

impl Render for Label {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let glass = self.glass;
        div()
            .size_full()
            .bg(rgb(0x182338))
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        window.paint_quad(fill(rect(24., 24., 120., 56.), rgb(0x36c5ac)));
                        if glass {
                            window.paint_backdrop(rect(32., 16., 128., 80.), px(16.));
                        }
                        // This quad advances the depth cursor before the glyph batch.
                        window.paint_quad(fill(rect(40., 32., 112., 48.), rgba(0x18233880)));
                    },
                )
                .absolute()
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .left(px(48.))
                    .top(px(40.))
                    .font_family(FAMILY)
                    .text_size(px(24.))
                    .line_height(px(32.))
                    .text_color(gpui::white())
                    .child("Glass"),
            )
            .child(
                div()
                    .absolute()
                    .left(px(64.))
                    .top(px(36.))
                    .w(px(28.))
                    .h(px(40.))
                    .bg(gpui::red()),
            )
    }
}

#[test]
fn backdrop_under_text_and_solid() -> Result<()> {
    screenshot_against_oracle(
        "backdrop_under_text_and_solid",
        None,
        size(px(192.), px(112.)),
        2.,
        Label { glass: true },
        |views| views.capture(Label { glass: false }),
    )
}

struct Layer {
    glass: bool,
}

impl Render for Layer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let glass = self.glass;
        div().size_full().bg(rgb(0x182338)).child(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    window.paint_layer(|window| {
                        window.paint_quad(fill(rect(72., 44., 44., 36.), rgb(0x36c5ac)));
                        if glass {
                            window.paint_backdrop(rect(64., 40., 96., 56.), px(16.));
                        }
                        window.paint_quad(fill(rect(88., 56., 8., 12.), rgba(0xff8020cc)));
                    })
                },
            )
            .size_full(),
        )
    }
}

#[test]
fn backdrop_in_layer_unchanged() -> Result<()> {
    screenshot_against_oracle(
        "backdrop_in_layer_unchanged",
        None,
        size(px(192.), px(112.)),
        1.,
        Layer { glass: true },
        |views| views.capture(Layer { glass: false }),
    )
}

const YELLOW: u32 = 0xffbf55;

fn striped_page(color: u32) -> gpui::Div {
    div().size_full().bg(rgb(0x182338)).child(
        div()
            .absolute()
            .left(px(132.))
            .w(px(8.))
            .h_full()
            .bg(rgb(color)),
    )
}

// The oracle paints the final parent and child content directly, without replay.
struct Uncached(Solids);

impl Render for Uncached {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        striped_page(YELLOW).child(self.0.content())
    }
}

struct Child {
    scene: Solids,
    renders: usize,
}

impl Render for Child {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        self.scene.content()
    }
}

struct Parent {
    child: Entity<Child>,
    stripe: u32,
    renders: usize,
}

impl Render for Parent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        striped_page(self.stripe).child(
            self.child
                .clone()
                .cached(StyleRefinement::default().w(px(192.)).h(px(112.))),
        )
    }
}

fn replay(
    cx: &mut gpui::HeadlessAppContext,
    window: gpui::AnyWindowHandle,
    scene: Solids,
) -> Result<()> {
    let parent = cx.update_window(window, |_, window, app| {
        window.replace_root(app, |_, cx| Parent {
            child: cx.new(|_| Child { scene, renders: 0 }),
            stripe: 0x9835c9,
            renders: 0,
        })
    })?;
    let counts =
        |parent: &Parent, app: &gpui::App| (parent.renders, parent.child.read(app).renders);
    assert_eq!(parent.read_with(cx, counts), (1, 1));
    parent.update(cx, |parent, cx| {
        parent.stripe = YELLOW;
        cx.notify();
    });
    assert_eq!(parent.read_with(cx, counts), (2, 1));
    Ok(())
}

#[test]
fn cached_backdrop_unchanged() -> Result<()> {
    screenshot_after_update(
        "cached_backdrop_unchanged",
        size(px(192.), px(112.)),
        2.,
        |cx, window| replay(cx, window, Solids::Unchanged),
        |views| views.capture(Uncached(Solids::Page)),
    )
}

#[test]
fn cached_backdrop_shifted() -> Result<()> {
    screenshot_after_update(
        "cached_backdrop_shifted",
        size(px(192.), px(112.)),
        2.,
        |cx, window| replay(cx, window, Solids::Shifted),
        |views| {
            let before = views.capture(Uncached(Solids::Before))?;
            let page = views.capture(Uncached(Solids::Page))?;
            let mut expected = page.clone();
            shift_pixels(&mut expected, &before, 128..320, 80..192, (24, 16));
            restore_item(
                &mut expected,
                &before,
                &page,
                (128..320, 80..192),
                (176..192, 112..136),
            );
            Ok(expected)
        },
    )
}
