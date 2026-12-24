use super::Window;
use crate::{
    Backdrop, BackdropCopy, BackdropDrawing, Bounds, Pixels, Point, ScaledPixels, blur_reach,
};

const MAX_BLUR: ScaledPixels = ScaledPixels(64.);

impl Window {
    /// Requests a Gaussian blur with standard deviation `blur` in logical pixels.
    /// Negative and NaN strengths count as zero. The strength is capped at
    /// 64 device pixels. The shader's `reach` is additional to the blur.
    pub fn paint_blurred_backdrop(&mut self, bounds: Bounds<Pixels>, reach: Pixels, blur: Pixels) {
        self.insert_backdrop(bounds, reach, blur, Point::default());
    }

    /// Paints a backdrop that reads up to `reach` beyond its visible edges.
    /// Negative reach counts as zero. A copy has no color of its own, so it
    /// ignores element opacity.
    pub fn paint_backdrop(&mut self, bounds: Bounds<Pixels>, reach: Pixels) {
        self.insert_backdrop(bounds, reach, Pixels::default(), Point::default());
    }

    /// Paints a backdrop with its copy shifted by `offset` for rendering tests.
    #[cfg(any(test, feature = "test-support"))]
    pub fn paint_backdrop_with_offset(
        &mut self,
        bounds: Bounds<Pixels>,
        reach: Pixels,
        offset: Point<Pixels>,
    ) {
        self.insert_backdrop(bounds, reach, Pixels::default(), offset);
    }

    fn insert_backdrop(
        &mut self,
        bounds: Bounds<Pixels>,
        reach: Pixels,
        blur: Pixels,
        offset: Point<Pixels>,
    ) {
        self.invalidator.debug_assert_paint();
        let scale = self.scale_factor();
        let blur = if blur.0 > 0. {
            blur.scale(scale).min(MAX_BLUR)
        } else {
            ScaledPixels::default()
        };
        self.next_frame.scene.insert_primitive(Backdrop {
            order: 0,
            copy: BackdropCopy {
                bounds: self.snap_bounds(bounds),
                content_mask: self.snapped_content_mask(),
                reach: reach.max(Pixels::default()).scale(scale).ceil() + blur_reach(blur),
            },
            blur,
            drawing: BackdropDrawing {
                offset: offset.scale(scale).map(|value| value.round()),
            },
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Bounds, Entity, ScaledPixels, StyleRefinement, TestAppContext, Window, canvas, point,
        prelude::*, px, size,
    };

    struct Pane {
        blur: Option<f32>,
        later_quad: bool,
        renders: usize,
    }

    impl Pane {
        fn new(blur: f32) -> Self {
            Self {
                blur: Some(blur),
                later_quad: false,
                renders: 0,
            }
        }
    }

    impl Render for Pane {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.renders += 1;
            let blur = self.blur;
            let later_quad = self.later_quad;
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    let bounds = Bounds::new(point(px(20.), px(8.)), size(px(12.), px(16.)));
                    if let Some(blur) = blur {
                        window.paint_blurred_backdrop(bounds, px(1.1), px(blur));
                    } else {
                        window.paint_backdrop(bounds, px(1.1));
                    }
                    if later_quad {
                        // At 2x, x = 20..22 lies inside the blur (starts at 18)
                        // but outside the caller's reach (starts at 37).
                        let mark = Bounds::new(point(px(10.), px(12.)), size(px(1.), px(2.)));
                        window.paint_quad(crate::fill(mark, crate::red()));
                    }
                },
            )
            .size_full()
        }
    }

    #[gpui::test]
    fn blur_scales_and_clamps_before_adding_reach(cx: &mut TestAppContext) {
        for (logical, device, reach) in [
            (3.1, 6.2, 22.),
            (-2., 0., 3.),
            (f32::NAN, 0., 3.),
            (40., 64., 195.),
        ] {
            let window = cx.add_window(|_, _| Pane::new(logical));
            cx.run_until_parked();
            window
                .update(cx, |_, window, _| {
                    let pane = &window.rendered_frame.scene.backdrops[0];
                    assert_eq!(pane.blur, ScaledPixels(device));
                    assert_eq!(pane.copy.reach, ScaledPixels(reach));
                })
                .unwrap();
        }
    }

    #[gpui::test]
    fn zero_blur_matches_sharp_backdrop(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Pane::new(0.));
        cx.run_until_parked();
        let read = |_: &mut Pane, window: &mut Window, _: &mut Context<Pane>| {
            window.rendered_frame.scene.backdrops[0]
        };
        let zero = window.update(cx, read).unwrap();
        window
            .update(cx, |pane, _, cx| {
                pane.blur = None;
                cx.notify();
            })
            .unwrap();
        cx.run_until_parked();
        let sharp = window.update(cx, read).unwrap();
        assert_eq!(zero.order, sharp.order);
        assert_eq!(zero.copy.bounds, sharp.copy.bounds);
        assert_eq!(
            zero.copy.content_mask.bounds,
            sharp.copy.content_mask.bounds
        );
        assert_eq!(zero.copy.reach, sharp.copy.reach);
        assert_eq!(zero.blur, sharp.blur);
        assert_eq!(zero.drawing.offset, sharp.drawing.offset);
    }

    #[gpui::test]
    fn quad_only_in_blur_reach_draws_after_backdrop(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Pane {
            later_quad: true,
            ..Pane::new(3.1)
        });
        cx.run_until_parked();
        window
            .update(cx, |_, window, _| {
                let batches = window
                    .rendered_frame
                    .scene
                    .batches()
                    .map(|batch| batch.label())
                    .collect::<Vec<_>>();
                assert_eq!(batches, ["backdrops (1)", "quads (1)"]);
            })
            .unwrap();
    }

    #[gpui::test]
    fn cached_child_replays_blur_and_reach(cx: &mut TestAppContext) {
        struct Parent {
            child: Entity<Pane>,
            renders: usize,
        }

        impl Render for Parent {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                self.renders += 1;
                self.child
                    .clone()
                    .cached(StyleRefinement::default().size(px(32.)))
            }
        }

        let window = cx.add_window(|_, cx| Parent {
            child: cx.new(|_| Pane::new(3.1)),
            renders: 0,
        });
        cx.run_until_parked();
        let check = |parent: &mut Parent, window: &mut Window, cx: &mut Context<Parent>| {
            assert_eq!(parent.child.read(cx).renders, 1);
            let backdrops = &window.rendered_frame.scene.backdrops;
            assert_eq!(backdrops.len(), 1);
            assert_eq!(backdrops[0].blur, ScaledPixels(6.2));
            assert_eq!(backdrops[0].copy.reach, ScaledPixels(22.));
            parent.renders
        };
        let renders = window.update(cx, check).unwrap();
        window.update(cx, |_, _, cx| cx.notify()).unwrap();
        cx.run_until_parked();
        assert!(window.update(cx, check).unwrap() > renders);
    }

    #[gpui::test]
    fn cached_child_replays_its_backdrop(cx: &mut TestAppContext) {
        struct Child {
            renders: usize,
        }

        impl Render for Child {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                self.renders += 1;
                canvas(
                    |_, _, _| (),
                    |bounds, (), window, _| {
                        window.paint_backdrop_with_offset(
                            bounds,
                            px(3.1),
                            point(px(1.4), px(-2.1)),
                        );
                    },
                )
                .size_full()
            }
        }

        struct Parent {
            child: Entity<Child>,
            renders: usize,
        }

        impl Render for Parent {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                self.renders += 1;
                self.child
                    .clone()
                    .cached(StyleRefinement::default().size(px(32.)))
            }
        }

        let window = cx.add_window(|_, cx| Parent {
            child: cx.new(|_| Child { renders: 0 }),
            renders: 0,
        });
        cx.run_until_parked();
        let check_frame = |parent: &mut Parent, window: &mut Window, cx: &mut Context<Parent>| {
            assert_eq!(parent.child.read(cx).renders, 1);
            let backdrops = &window.rendered_frame.scene.backdrops;
            assert_eq!(backdrops.len(), 1, "parent render {}", parent.renders);
            let backdrop = &backdrops[0];
            // Test windows start at 2x.
            assert_eq!(
                backdrop.copy.bounds,
                Bounds::new(point(px(0.), px(0.)), size(px(32.), px(32.))).scale(2.)
            );
            assert_eq!(backdrop.copy.reach, ScaledPixels(7.));
            assert_eq!(
                backdrop.drawing.offset,
                point(ScaledPixels(3.), ScaledPixels(-4.))
            );
            parent.renders
        };
        let renders = window.update(cx, check_frame).unwrap();
        window.update(cx, |_, _, cx| cx.notify()).unwrap();
        cx.run_until_parked();
        assert!(window.update(cx, check_frame).unwrap() > renders);
    }

    #[gpui::test]
    fn normal_backdrop_clamps_negative_reach_and_has_no_offset(cx: &mut TestAppContext) {
        struct View;

        impl Render for View {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                canvas(
                    |_, _, _| (),
                    |bounds, (), window, _| window.paint_backdrop(bounds, px(-2.)),
                )
                .size_full()
            }
        }

        let window = cx.add_window(|_, _| View);
        cx.run_until_parked();
        window
            .update(cx, |_, window, _| {
                let backdrop = &window.rendered_frame.scene.backdrops[0];
                assert_eq!(backdrop.copy.reach, ScaledPixels(0.));
                assert_eq!(backdrop.read_bounds(), backdrop.copy.bounds);
                assert_eq!(backdrop.drawing.offset, Default::default());
            })
            .unwrap();
    }
}
