use anyhow::{Result, ensure};
use gpui::{Bounds, Window, black, canvas, fill, point, prelude::*, px, size, white};
use image::RgbaImage;

use super::{check_stage, crop, maximum, region};
use crate::screenshot::OracleViews;

const PAGE_MOTION_LIMIT: u8 = 0;
const FIRST: [u32; 4] = [64, 64, 208, 144];
const SECOND: [u32; 4] = [81, 75, 200, 120];
const SIGMA: f32 = 10.;

// Coordinates including dx are device pixels, so odd displacements stay odd at 2x.
#[derive(Clone, Copy)]
struct Page {
    dx: u32,
    pane: Option<[u32; 4]>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let Self { dx, pane } = *self;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let scale = window.scale_factor();
                let logical = |n: u32| px(n as f32 / scale);
                let rect = |[x, y, w, h]: [u32; 4]| {
                    Bounds::new(point(logical(x), logical(y)), size(logical(w), logical(h)))
                };
                window.paint_quad(fill(bounds, black()));
                for block in [[108 + dx, 32, 72, 224], [224 + dx, 128, 104, 96]] {
                    window.paint_quad(fill(rect(block), white()));
                }
                if let Some(pane) = pane {
                    window.paint_blurred_backdrop(rect(pane), px(0.), px(SIGMA));
                }
            },
        )
        .size_full()
    }
}

fn views(scale: f32) -> Result<OracleViews> {
    OracleViews::new(size(px(384. / scale), px(288. / scale)), scale)
}

fn check(
    name: &str,
    image: &RgbaImage,
    sharp: &RgbaImage,
    scale: f32,
    pane: [u32; 4],
) -> Result<()> {
    assert_eq!(image.dimensions(), (384, 288));
    check_stage(
        &format!("{name} {scale}x"),
        image,
        sharp,
        &region(pane, 1),
        f64::from(SIGMA * scale),
    )?;
    Ok(())
}

#[test]
fn glass_position() -> Result<()> {
    for scale in [1., 2.] {
        let mut views = views(scale)?;
        let sharp = views.capture(Page { dx: 0, pane: None })?;
        let first = views.capture(Page {
            dx: 0,
            pane: Some(FIRST),
        })?;
        let second = views.capture(Page {
            dx: 0,
            pane: Some(SECOND),
        })?;
        let overlap = (81..272, 75..195);
        let a = crop(&first, &overlap);
        let diff = maximum(&a, &crop(&second, &overlap));
        let wrong = maximum(&a, &crop(&second, &(82..273, 75..195)));
        println!("glass position {scale}x: overlap {diff}, off by one {wrong}");
        ensure!(diff == 0 && wrong > 0, "glass position {scale}x");
        check("first", &first, &sharp, scale, FIRST)?;
        check("second", &second, &sharp, scale, SECOND)?;
    }
    Ok(())
}

#[test]
fn page_motion() -> Result<()> {
    for scale in [1., 2.] {
        let mut views = views(scale)?;
        let before = views.capture(Page { dx: 0, pane: None })?;
        let first = views.capture(Page {
            dx: 0,
            pane: Some(FIRST),
        })?;
        let after = views.capture(Page { dx: 1, pane: None })?;
        let second = views.capture(Page {
            dx: 1,
            pane: Some(FIRST),
        })?;
        let sharp = maximum(
            &crop(&before, &(0..383, 0..288)),
            &crop(&after, &(1..384, 0..288)),
        );
        // Inset by one on both images. Only x changes.
        let a = crop(&first, &(65..270, 65..207));
        let diff = maximum(&a, &crop(&second, &(66..271, 65..207)));
        let wrong = maximum(&a, &crop(&second, &(65..270, 65..207)));
        println!("page motion {scale}x: sharp {sharp}, shifted blur {diff}, unshifted {wrong}");
        ensure!(
            (..=PAGE_MOTION_LIMIT).contains(&diff) && wrong > PAGE_MOTION_LIMIT,
            "blur motion {scale}x"
        );
        ensure!(sharp == 0, "sharp motion {scale}x");
        check("before", &first, &before, scale, FIRST)?;
        check("after", &second, &after, scale, FIRST)?;
    }
    Ok(())
}
