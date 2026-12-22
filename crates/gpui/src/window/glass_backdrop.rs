use super::Window;
use crate::{Backdrop, BackdropCopy, BackdropDrawing, Bounds, Pixels, Point};

impl Window {
    /// Paints a backdrop that reads up to `reach` beyond its visible edges.
    /// Negative reach counts as zero. A copy has no color of its own, so it
    /// ignores element opacity.
    pub fn paint_backdrop(&mut self, bounds: Bounds<Pixels>, reach: Pixels) {
        self.insert_backdrop(bounds, reach, Point::default());
    }

    /// Paints a backdrop with its copy shifted by `offset` for rendering tests.
    #[cfg(any(test, feature = "test-support"))]
    pub fn paint_backdrop_with_offset(
        &mut self,
        bounds: Bounds<Pixels>,
        reach: Pixels,
        offset: Point<Pixels>,
    ) {
        self.insert_backdrop(bounds, reach, offset);
    }

    fn insert_backdrop(&mut self, bounds: Bounds<Pixels>, reach: Pixels, offset: Point<Pixels>) {
        self.invalidator.debug_assert_paint();
        let scale = self.scale_factor();
        self.next_frame.scene.insert_primitive(Backdrop {
            order: 0,
            copy: BackdropCopy {
                bounds: self.snap_bounds(bounds),
                content_mask: self.snapped_content_mask(),
                reach: reach.max(Pixels::default()).scale(scale).ceil(),
            },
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
