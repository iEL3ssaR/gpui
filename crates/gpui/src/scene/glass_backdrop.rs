use super::{DrawOrder, Primitive};
use crate::{Bounds, ContentMask, Point, ScaledPixels};

/// A copy of the scene behind an element, drawn at this point in paint order.
#[derive(Clone, Copy, Debug)]
pub struct Backdrop {
    /// The backdrop's place in the scene's drawing order.
    pub order: DrawOrder,
    /// The region to copy from the scene.
    pub copy: BackdropCopy,
    /// How to draw the copied pixels.
    pub drawing: BackdropDrawing,
}

/// The geometry needed to capture the pixels behind a backdrop.
#[derive(Clone, Copy, Debug)]
pub struct BackdropCopy {
    /// Where the backdrop is drawn, before clipping.
    pub bounds: Bounds<ScaledPixels>,
    /// The clip applied to the visible backdrop.
    pub content_mask: ContentMask<ScaledPixels>,
    /// How far to read beyond each edge of the visible backdrop.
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

impl From<Backdrop> for Primitive {
    fn from(backdrop: Backdrop) -> Self {
        Self::Backdrop(backdrop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Quad, Scene, point};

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
}
