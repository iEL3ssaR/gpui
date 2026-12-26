use super::{DrawOrder, Primitive, PrimitiveKind};
use crate::{Bounds, ContentMask, Point, ScaledPixels};

/// A copy of the scene behind an element, drawn at this point in paint order.
#[derive(Clone, Copy, Debug)]
pub struct Backdrop {
    /// The backdrop's place in the scene's drawing order.
    pub order: DrawOrder,
    /// The region to copy from the scene.
    pub copy: BackdropCopy,
    /// Gaussian standard deviation in device pixels. Zero leaves the copy sharp.
    pub blur: ScaledPixels,
    /// How to draw the copied pixels.
    pub drawing: BackdropDrawing,
}

/// How far the Gaussian reads on either side of a pixel.
pub fn blur_reach(blur: ScaledPixels) -> ScaledPixels {
    (blur * 3.).ceil()
}

/// The geometry needed to capture the pixels behind a backdrop.
#[derive(Clone, Copy, Debug)]
pub struct BackdropCopy {
    /// Where the backdrop is drawn, before clipping.
    pub bounds: Bounds<ScaledPixels>,
    /// The clip applied to the visible backdrop.
    pub content_mask: ContentMask<ScaledPixels>,
    /// Total reach beyond each visible edge, including the shader and blur.
    pub reach: ScaledPixels,
}

/// How a backdrop displays its copy of the scene.
#[derive(Clone, Copy, Debug)]
pub struct BackdropDrawing {
    /// Distance to move the copy when drawing it. Zero outside tests.
    pub offset: Point<ScaledPixels>,
}

impl Backdrop {
    /// The area read from the scene, before clipping to the render target.
    pub fn read_bounds(&self) -> Bounds<ScaledPixels> {
        let visible = self.copy.bounds.intersect(&self.copy.content_mask.bounds);
        if visible.is_empty() || self.copy.reach <= ScaledPixels(0.) {
            return visible;
        }
        visible.dilate(self.copy.reach)
    }
}

impl Primitive {
    pub(super) fn order_bounds(&self, clipped: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
        match self {
            Self::Backdrop(backdrop) => backdrop.read_bounds(),
            _ => clipped,
        }
    }
}

impl PrimitiveKind {
    /// The layer's `has_native_view` flag now also counts backdrops, which
    /// must copy the scene before later items in the same layer are drawn.
    pub(super) fn splits_layer(self) -> bool {
        matches!(self, Self::NativeView | Self::Backdrop)
    }
}

impl From<Backdrop> for Primitive {
    fn from(backdrop: Backdrop) -> Self {
        Self::Backdrop(backdrop)
    }
}

#[cfg(test)]
mod layout;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Corners, Quad, Scene, Underline, point, rgba};

    #[test]
    fn blur_reach_rounds_up_after_multiplication() {
        assert_eq!(blur_reach(ScaledPixels(0.)), ScaledPixels(0.));
        assert_eq!(blur_reach(ScaledPixels(6.2)), ScaledPixels(19.));
        assert_eq!(blur_reach(ScaledPixels(64.)), ScaledPixels(192.));
    }

    fn rect(left: f32, top: f32, right: f32, bottom: f32) -> Bounds<ScaledPixels> {
        Bounds::from_corners(
            point(ScaledPixels(left), ScaledPixels(top)),
            point(ScaledPixels(right), ScaledPixels(bottom)),
        )
    }

    fn backdrop() -> Backdrop {
        let bounds = rect(10., 20., 50., 60.);
        Backdrop {
            order: 0,
            copy: BackdropCopy {
                bounds,
                content_mask: ContentMask { bounds },
                reach: ScaledPixels(4.),
            },
            blur: ScaledPixels(0.),
            drawing: BackdropDrawing {
                offset: point(ScaledPixels(2.), ScaledPixels(-3.)),
            },
        }
    }

    #[test]
    fn backdrop_separates_overlapping_quads() {
        let mut scene = Scene::default();
        let backdrop = backdrop();
        let quad = Quad {
            bounds: backdrop.copy.bounds,
            content_mask: backdrop.copy.content_mask,
            ..Default::default()
        };
        scene.insert_primitive(quad);
        scene.insert_primitive(backdrop);
        scene.insert_primitive(quad);
        scene.finish();
        let labels = scene
            .batches()
            .map(|batch| batch.label())
            .collect::<Vec<_>>();
        assert_eq!(labels, ["quads (1)", "backdrops (1)", "quads (1)"]);
    }

    #[test]
    fn fully_clipped_backdrop_is_dropped_even_with_reach() {
        let mut scene = Scene::default();
        let mut backdrop = backdrop();
        backdrop.copy.content_mask.bounds = rect(51., 20., 70., 60.);
        scene.insert_primitive(backdrop);
        scene.finish();
        assert_eq!(scene.len(), 0);
        assert!(scene.backdrops.is_empty());
    }

    #[test]
    fn backdrop_clips_before_growing_the_read_bounds() {
        let mut backdrop = backdrop();
        assert_eq!(backdrop.read_bounds(), rect(6., 16., 54., 64.));
        backdrop.copy.content_mask.bounds = rect(22., 10., 70., 45.);
        assert_eq!(backdrop.read_bounds(), rect(18., 16., 54., 49.));
        backdrop.copy.content_mask.bounds = rect(51., 20., 70., 60.);
        assert!(backdrop.read_bounds().is_empty());
    }

    fn quad(bounds: Bounds<ScaledPixels>) -> Quad {
        Quad {
            bounds,
            content_mask: ContentMask { bounds },
            background: rgba(0xff8020cc).into(),
            ..Default::default()
        }
    }

    fn underline(bounds: Bounds<ScaledPixels>) -> Underline {
        Underline {
            order: 0,
            pad: 0,
            bounds,
            content_mask: ContentMask { bounds },
            color: rgba(0xffffffcc).into(),
            thickness: ScaledPixels(1.),
            wavy: false.into(),
        }
    }

    fn labels(mut scene: Scene) -> Vec<String> {
        scene.finish();
        scene.batches().map(|batch| batch.label()).collect()
    }

    #[test]
    fn mixed_blur_batches() {
        use crate::PrimitiveBatch;

        for (scale, reaches) in [
            (1., [60, 9, 32, 36, 30, 11]),
            (2., [120, 18, 64, 71, 60, 21]),
        ] {
            let scaled = |[x, y, w, h]: [u32; 4]| {
                rect(
                    x as f32 * scale,
                    y as f32 * scale,
                    (x + w) as f32 * scale,
                    (y + h) as f32 * scale,
                )
            };
            for close in [false, true] {
                let mut scene = Scene::default();
                let bounds = scaled([0, 0, layout::width(close), layout::HEIGHT]);
                let panes = layout::panes(close);
                scene.insert_primitive(quad(bounds));
                for pane in panes {
                    scene.insert_primitive(quad(scaled(pane.block())));
                }
                for (pane, reach) in panes.into_iter().zip(reaches) {
                    let blur = ScaledPixels(pane.sigma * scale);
                    let copy = BackdropCopy {
                        bounds: scaled(pane.bounds),
                        content_mask: ContentMask { bounds },
                        reach: ScaledPixels(pane.extra as f32 * scale) + blur_reach(blur),
                    };
                    assert_eq!(copy.reach, ScaledPixels(reach as f32));
                    scene.insert_primitive(Backdrop {
                        order: 0,
                        copy,
                        blur,
                        drawing: BackdropDrawing {
                            offset: Default::default(),
                        },
                    });
                }
                for (i, pane) in scene.backdrops.iter().enumerate() {
                    assert_eq!(pane.order, if close { i as u32 + 1 } else { 1 });
                    for (j, other) in scene.backdrops.iter().enumerate() {
                        if i != j {
                            assert!(!pane.read_bounds().intersects(&other.copy.bounds));
                            assert_eq!(
                                pane.read_bounds().intersects(&other.read_bounds()),
                                close && i.abs_diff(j) == 1
                            );
                        }
                    }
                }
                scene.finish();
                let ranges = scene
                    .batches()
                    .filter_map(|batch| match batch {
                        PrimitiveBatch::Backdrops(range) => Some(range),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                println!("{scale}x close={close}: {ranges:?}");
                if close {
                    assert_eq!(ranges, [0..1, 1..2, 2..3, 3..4, 4..5, 5..6]);
                } else {
                    assert_eq!(ranges.len(), 1);
                    assert_eq!(ranges[0], 0..6);
                }
                for (actual, pane) in scene.backdrops.iter().zip(panes) {
                    assert_eq!(actual.copy.bounds, scaled(pane.bounds));
                    assert_eq!(actual.blur, ScaledPixels(pane.sigma * scale));
                }
            }
        }
    }

    fn check_pair(left: f32, in_layer: bool, orders: [DrawOrder; 2], batches: &[&str]) {
        let mut scene = Scene::default();
        if in_layer {
            scene.push_layer();
        }
        scene.insert_primitive(backdrop());
        let mut second = backdrop();
        second.copy.bounds = rect(left, 20., left + 40., 60.);
        second.copy.content_mask.bounds = second.copy.bounds;
        scene.insert_primitive(second);
        if in_layer {
            scene.pop_layer();
        }

        let actual = scene
            .backdrops
            .iter()
            .map(|pane| pane.order)
            .collect::<Vec<_>>();
        assert_eq!(labels(scene), batches, "paint orders: {actual:?}");
        assert_eq!(actual, orders);
    }

    #[test]
    fn overlapping_backdrops_draw_in_separate_batches() {
        check_pair(20., false, [1, 2], &["backdrops (1)", "backdrops (1)"]);
    }

    #[test]
    fn overlapping_backdrops_draw_in_separate_batches_in_layer() {
        check_pair(20., true, [1, 2], &["backdrops (1)", "backdrops (1)"]);
    }

    #[test]
    fn overlapping_reaches_draw_in_separate_batches() {
        // Only column 53 belongs to both read areas.
        check_pair(57., false, [1, 2], &["backdrops (1)", "backdrops (1)"]);
    }

    #[test]
    fn overlapping_reaches_draw_in_separate_batches_in_layer() {
        check_pair(57., true, [1, 2], &["backdrops (1)", "backdrops (1)"]);
    }

    #[test]
    fn disjoint_read_areas_share_a_batch() {
        check_pair(60., false, [1, 1], &["backdrops (2)"]);
    }

    #[test]
    fn disjoint_read_areas_share_a_batch_in_layer() {
        check_pair(60., true, [1, 1], &["backdrops (2)"]);
    }

    #[test]
    fn quad_in_reach_draws_after_backdrop() {
        let mut scene = Scene::default();
        scene.insert_primitive(backdrop());
        scene.insert_primitive(quad(rect(7., 30., 9., 40.)));
        assert_eq!(labels(scene), ["backdrops (1)", "quads (1)"]);
    }

    #[test]
    fn quad_in_reach_draws_after_backdrop_in_layer() {
        let mut scene = Scene::default();
        scene.push_layer();
        scene.insert_primitive(backdrop());
        scene.insert_primitive(quad(rect(7., 30., 9., 40.)));
        scene.pop_layer();
        assert_eq!(labels(scene), ["backdrops (1)", "quads (1)"]);
    }

    #[test]
    fn higher_order_quad_in_reach_draws_before_backdrop() {
        let mut scene = Scene::default();
        scene.insert_primitive(quad(rect(0., 0., 60., 70.)));
        // Covering an underline forces this quad above the background's order.
        scene.insert_primitive(underline(rect(7., 34., 9., 35.)));
        scene.insert_primitive(quad(rect(7., 30., 9., 40.)));
        scene.insert_primitive(backdrop());
        assert_eq!(
            labels(scene),
            ["quads (1)", "underlines (1)", "quads (1)", "backdrops (1)"]
        );
    }

    fn bar_and_bubble(left: f32) -> Vec<String> {
        let mut scene = Scene::default();
        scene.insert_primitive(backdrop());
        scene.insert_primitive(quad(rect(10., 20., 11., 60.)));
        let mut bubble = backdrop();
        bubble.copy.bounds = rect(left, 30., left + 20., 50.);
        scene.insert_primitive(bubble);
        labels(scene)
    }

    #[test]
    fn bubble_reads_bar_outline_across_one_pixel_gap() {
        assert_eq!(
            bar_and_bubble(12.),
            ["backdrops (1)", "quads (1)", "backdrops (1)"]
        );
    }

    #[test]
    fn bubble_reads_bar_outline_at_last_pixel_of_reach() {
        // The bubble reads from column 14 - 4 = 10, exactly the outline.
        assert_eq!(
            bar_and_bubble(14.),
            ["backdrops (1)", "quads (1)", "backdrops (1)"]
        );
    }

    #[test]
    fn rounded_quad_draws_after_backdrop_in_layer() {
        let mut scene = Scene::default();
        scene.push_layer();
        scene.insert_primitive(backdrop());
        scene.insert_primitive(Quad {
            corner_radii: Corners::all(ScaledPixels(3.)),
            ..quad(rect(20., 30., 40., 50.))
        });
        scene.pop_layer();
        assert_eq!(labels(scene), ["backdrops (1)", "quads (1)"]);
    }
}
