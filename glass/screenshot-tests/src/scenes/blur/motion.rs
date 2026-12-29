use anyhow::{Result, ensure};
use gpui::{Bounds, Window, black, canvas, fill, point, prelude::*, px, size, white};
use image::RgbaImage;

use super::{check_stage, crop, maximum, region};
use crate::screenshot::OracleViews;

const STRONG_MOTION_LIMIT: u8 = 3;
const FIRST: [u32; 4] = [64, 64, 208, 144];
const SECOND: [u32; 4] = [81, 75, 200, 120];
const SIGMA: f32 = 10.;

// Coordinates including dx are device pixels, so odd displacements stay odd at 2x.
#[derive(Clone, Copy)]
struct Page {
    dx: u32,
    pane: Option<[u32; 4]>,
    sigma: f32,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let Self { dx, pane, sigma } = *self;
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
                    window.paint_blurred_backdrop(rect(pane), px(0.), px(sigma));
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
    sigma: f32,
) -> Result<()> {
    assert_eq!(image.dimensions(), (384, 288));
    check_stage(
        &format!("{name} {scale}x"),
        image,
        sharp,
        &region(pane, 1),
        f64::from(sigma),
    )?;
    Ok(())
}

#[test]
fn glass_position() -> Result<()> {
    for scale in [1., 2.] {
        let mut views = views(scale)?;
        let sharp = views.capture(Page {
            dx: 0,
            pane: None,
            sigma: SIGMA,
        })?;
        let first = views.capture(Page {
            dx: 0,
            sigma: SIGMA,
            pane: Some(FIRST),
        })?;
        let second = views.capture(Page {
            dx: 0,
            sigma: SIGMA,
            pane: Some(SECOND),
        })?;
        let overlap = (81..272, 75..195);
        let a = crop(&first, &overlap);
        let diff = maximum(&a, &crop(&second, &overlap));
        let wrong = maximum(&a, &crop(&second, &(82..273, 75..195)));
        println!("glass position {scale}x: overlap {diff}, off by one {wrong}");
        ensure!(diff == 0 && wrong > 0, "glass position {scale}x");
        check("first", &first, &sharp, scale, FIRST, SIGMA * scale)?;
        check("second", &second, &sharp, scale, SECOND, SIGMA * scale)?;
    }
    Ok(())
}

#[test]
fn page_motion() -> Result<()> {
    for scale in [1., 2.] {
        check_motion(scale, &[SIGMA * scale, 6.])?;
    }
    Ok(())
}

#[test]
fn page_motion_1x() -> Result<()> {
    check_motion(1., &[8., 16., 20.5, 32., 40.])
}

#[test]
fn page_motion_2x() -> Result<()> {
    check_motion(2., &[8., 16., 20.5, 32., 40.])
}

fn check_motion(scale: f32, strengths: &[f32]) -> Result<()> {
    let mut views = views(scale)?;
    let capture = |views: &mut OracleViews, dx, pane, sigma| {
        views.capture(Page {
            dx,
            pane,
            sigma: sigma / scale,
        })
    };
    let before = capture(&mut views, 0, None, 0.)?;
    for &sigma in strengths {
        let limit = if sigma < 8. { 0 } else { STRONG_MOTION_LIMIT };
        let first = capture(&mut views, 0, Some(FIRST), sigma)?;
        check(
            &format!("before σ {sigma}"),
            &first,
            &before,
            scale,
            FIRST,
            sigma,
        )?;
        for dx in [1, 3, 4, 7] {
            let after = capture(&mut views, dx, None, 0.)?;
            let second = capture(&mut views, dx, Some(FIRST), sigma)?;
            let sharp = maximum(
                &crop(&before, &(0..384 - dx, 0..288)),
                &crop(&after, &(dx..384, 0..288)),
            );
            // Inset by one on both images. Only x changes.
            let area = (65..271 - dx, 65..207);
            let a = crop(&first, &area);
            let diff = maximum(&a, &crop(&second, &(65 + dx..271, 65..207)));
            let wrong = maximum(&a, &crop(&second, &area));
            println!(
                "page motion {scale}x σ {sigma} dx {dx}: sharp {sharp}, shifted blur {diff}, unshifted {wrong}"
            );
            ensure!(
                diff <= limit && wrong > 0,
                "blur motion {scale}x σ {sigma} dx {dx}"
            );
            ensure!(sharp == 0, "sharp motion {scale}x");
            check(
                &format!("after σ {sigma} dx {dx}"),
                &second,
                &after,
                scale,
                FIRST,
                sigma,
            )?;
        }
    }
    Ok(())
}

#[test]
fn strength_transitions() -> Result<()> {
    for scale in [1., 2.] {
        let mut views = views(scale)?;
        let sharp = views.capture(Page {
            dx: 0,
            pane: None,
            sigma: 0.,
        })?;
        for threshold in [8., 16., 32.] {
            let mut draw = |sigma: f32| -> Result<_> {
                let image = views.capture(Page {
                    dx: 0,
                    pane: Some(FIRST),
                    sigma: sigma / scale,
                })?;
                check(
                    &format!("transition σ {sigma}"),
                    &image,
                    &sharp,
                    scale,
                    FIRST,
                    sigma,
                )?;
                Ok(image)
            };
            let diff = maximum(&draw(threshold - 0.01)?, &draw(threshold + 0.01)?);
            println!("transition {scale}x at {threshold}: max {diff}");
            ensure!(diff <= 4, "jump at {threshold}");
        }
    }
    Ok(())
}
