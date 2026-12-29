use anyhow::{Result, ensure};
use gpui::{Bounds, Window, black, canvas, fill, point, prelude::*, px, size, white};

use super::{check_stage, crop, maximum, region, with_blur};
use crate::{compare::compare_blur, screenshot::OracleViews};

const WIDTH: u32 = 339;
const HEIGHT: u32 = 275;
const SIGMA: f32 = 40.;

struct Lines(Option<[u32; 4]>);

impl Render for Lines {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let pane = self.0;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let scale = window.scale_factor();
                let logical = |n: u32| px(n as f32 / scale);
                let rect = |[x, y, w, h]: [u32; 4]| {
                    Bounds::new(point(logical(x), logical(y)), size(logical(w), logical(h)))
                };
                let (w, h) = (WIDTH * scale as u32, HEIGHT * scale as u32);
                window.paint_quad(fill(bounds, black()));
                // Every pane crosses lines, even when only its clipped edge moves.
                for x in (20..w - 10).step_by(60) {
                    window.paint_quad(fill(rect([x, 0, 8, h]), white()));
                }
                for y in (20..h - 10).step_by(60) {
                    window.paint_quad(fill(rect([0, y, w, 8]), white()));
                }
                for edge in [
                    [0, 0, 1, h],
                    [w - 1, 0, 1, h],
                    [0, 0, w, 1],
                    [0, h - 1, w, 1],
                ] {
                    window.paint_quad(fill(rect(edge), white()));
                }
                if let Some(pane) = pane {
                    window.paint_blurred_backdrop(rect(pane), px(0.), px(SIGMA / scale));
                }
            },
        )
        .size_full()
    }
}

fn views(scale: u32) -> Result<OracleViews> {
    OracleViews::new(size(px(WIDTH as f32), px(HEIGHT as f32)), scale as f32)
}

#[test]
fn small_grid_position() -> Result<()> {
    let mut passed = true;
    for scale in [1, 2] {
        let mut views = views(scale)?;
        let sharp = views.capture(Lines(None))?;
        let (w, h) = (WIDTH * scale, HEIGHT * scale);
        assert_eq!(sharp.dimensions(), (w, h));
        let (x, y) = (w / 2 - 36, h / 2 - 12);
        for (place, left, top, dx, dy) in [
            ("interior", x, y, 1, 1),
            ("left", 0, y, 0, 1),
            ("right", w - 72, y, 0, 1),
            ("top", x, 0, 1, 0),
            ("bottom", x, h - 72, 1, 0),
        ] {
            // The input stays fixed. Blur the union once, then take each pane's crop.
            let union = region([left, top, 72 + 7 * dx, 72 + 7 * dy], 1);
            let blurred = with_blur(&sharp, &union, SIGMA.into());
            let mut first = None;
            let mut differences = [0; 7];
            let mut inside = 0;
            let mut outside = 0;
            for step in 0..=7 {
                let pane = [left + step * dx, top + step * dy, 72, 72];
                let glass = region(pane, 1);
                let actual = views.capture(Lines(Some(pane)))?;
                let mut expected = sharp.clone();
                let patch = crop(&blurred, &glass);
                ensure!(maximum(&patch, &crop(&sharp, &glass)) > 4, "flat {place}");
                image::imageops::replace(&mut expected, &patch, pane[0].into(), pane[1].into());
                let diff = compare_blur(&actual, &expected, &glass).unwrap();
                inside = inside.max(diff.inside);
                outside = outside.max(diff.outside);
                if let Some(original) = &first {
                    let overlap = (pane[0]..left + 72, pane[1]..top + 72);
                    differences[step as usize - 1] =
                        maximum(&crop(original, &overlap), &crop(&actual, &overlap));
                } else {
                    first = Some(actual);
                }
            }
            println!("grid {place} {scale}x: overlap {differences:?}, Gaussian {inside}/{outside}");
            passed &= differences == [0; 7] && inside <= 4 && outside == 0;
        }
    }
    ensure!(passed, "grid alignment or window edge failed");
    Ok(())
}

#[test]
fn tiny_panes() -> Result<()> {
    for scale in [1, 2] {
        let mut views = views(scale)?;
        let sharp = views.capture(Lines(None))?;
        for pane in [[138, 138, 4, 4], [135, 122, 1, 72]] {
            let actual = views.capture(Lines(Some(pane)))?;
            let glass = region(pane, 1);
            let expected = check_stage(
                &format!("tiny {scale}x {pane:?}"),
                &actual,
                &sharp,
                &glass,
                SIGMA.into(),
            )?;
            ensure!(maximum(&expected, &sharp) > 4, "tiny pane has no effect");
        }
    }
    Ok(())
}
