use std::ops::Range;

use image::RgbaImage;

/// Blur a rectangle in device pixels. `before_glass` must contain only what
/// was painted before this pane, or a later item could leak into both the
/// renderer's copy and this oracle without being detected. Keep the kernel
/// independent of the renderer so its reach and weights are tested too.
pub fn gaussian(
    before_glass: &RgbaImage,
    columns: Range<u32>,
    rows: Range<u32>,
    sigma: f64,
) -> RgbaImage {
    assert!(!columns.is_empty() && !rows.is_empty());
    assert!(columns.end <= before_glass.width() && rows.end <= before_glass.height());
    assert!(sigma.is_finite() && sigma >= 0.);
    let width = columns.end - columns.start;
    let height = rows.end - rows.start;
    if sigma == 0. {
        return RgbaImage::from_fn(width, height, |x, y| {
            before_glass[(columns.start + x, rows.start + y)]
        });
    }

    let radius = (5. * sigma).ceil() as u32;
    let offsets = -i64::from(radius)..=i64::from(radius);
    let mut weights = offsets
        .clone()
        .map(|i| (-0.5 * (i as f64 / sigma).powi(2)).exp())
        .collect::<Vec<_>>();
    let sum = weights.iter().sum::<f64>();
    for weight in &mut weights {
        *weight /= sum;
    }

    // Keep the extra rows needed for the vertical pass. Only the picture
    // boundaries repeat, even if the requested rectangle is much smaller.
    let top = rows.start.saturating_sub(radius);
    let bottom = rows.end.saturating_add(radius).min(before_glass.height());
    let mut horizontal = Vec::with_capacity(width as usize * (bottom - top) as usize);
    for y in top..bottom {
        for x in columns.clone() {
            let mut channels = [0.; 4];
            for (dx, weight) in offsets.clone().zip(&weights) {
                let source = (i64::from(x) + dx).clamp(0, i64::from(before_glass.width() - 1));
                let pixel = before_glass[(source as u32, y)];
                for c in 0..4 {
                    channels[c] += f64::from(pixel[c]) * weight;
                }
            }
            horizontal.push(channels);
        }
    }

    RgbaImage::from_fn(width, height, |x, y| {
        let mut channels = [0.; 4];
        for (dy, weight) in offsets.clone().zip(&weights) {
            let source =
                (i64::from(rows.start + y) + dy).clamp(0, i64::from(before_glass.height() - 1));
            let pixel = horizontal[(source as usize - top as usize) * width as usize + x as usize];
            for c in 0..4 {
                channels[c] += pixel[c] * weight;
            }
        }
        image::Rgba(channels.map(|channel| channel.round() as u8))
    })
}

/// Replace the glass rectangle in device pixels. `before_glass` must contain
/// only what was painted before this pane. Reading from the whole page would
/// reproduce a ghost of later content in the oracle and hide a drawing-order bug.
pub fn shift_pixels(
    expected: &mut RgbaImage,
    before_glass: &RgbaImage,
    columns: Range<u32>,
    rows: Range<u32>,
    (dx, dy): (i32, i32),
) {
    assert!(!columns.is_empty() && !rows.is_empty());
    assert!(columns.end <= expected.width() && rows.end <= expected.height());
    let left = i64::from(columns.start) - i64::from(dx);
    let top = i64::from(rows.start) - i64::from(dy);
    assert!(
        left >= 0
            && top >= 0
            && i64::from(columns.end) - i64::from(dx) <= i64::from(before_glass.width())
            && i64::from(rows.end) - i64::from(dy) <= i64::from(before_glass.height()),
        "source outside image"
    );
    for (y, source_y) in rows.zip(top as u32..) {
        for (x, source_x) in columns.clone().zip(left as u32..) {
            expected[(x, y)] = before_glass[(source_x, source_y)];
        }
    }
}

/// Restore the part of a later item inside the pane. Its page pixels are
/// valid only where the shift left the background under the item unchanged.
pub fn restore_item(
    expected: &mut RgbaImage,
    before: &RgbaImage,
    page: &RgbaImage,
    (glass_x, glass_y): (Range<u32>, Range<u32>),
    (item_x, item_y): (Range<u32>, Range<u32>),
) {
    let columns = glass_x.start.max(item_x.start)..glass_x.end.min(item_x.end);
    let rows = glass_y.start.max(item_y.start)..glass_y.end.min(item_y.end);
    for y in rows.clone() {
        for x in columns.clone() {
            assert_eq!(
                expected[(x, y)],
                before[(x, y)],
                "shift changed the background under the item at ({x}, {y})"
            );
        }
    }
    for y in rows {
        for x in columns.clone() {
            expected[(x, y)] = page[(x, y)];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn grey(value: u8) -> Rgba<u8> {
        Rgba([value, value, value, 255])
    }

    #[test]
    fn gaussian_preserves_flat_translucent_colour() {
        let flat = RgbaImage::from_pixel(7, 4, Rgba([20, 51, 101, 123]));
        assert_eq!(gaussian(&flat, 0..7, 0..4, 3.1), flat);
    }

    fn white_pixel() -> RgbaImage {
        let mut image = RgbaImage::from_pixel(25, 25, grey(0));
        image[(12, 12)] = grey(255);
        image
    }

    #[test]
    fn gaussian_of_one_white_pixel() {
        let blurred = gaussian(&white_pixel(), 0..25, 0..25, 2.);
        // For σ = 2, S = 1 + 2 Σ(i=1..10) exp(-i²/8) ≈ 5.013256.
        // Each channel is round(255 exp(-(x²+y²)/8) / S²) at offset (x,y).
        for (x, y, value) in [
            (0, 0, 10),
            (1, 0, 9),
            (2, 0, 6),
            (3, 0, 3),
            (4, 0, 1),
            (5, 0, 0),
            (1, 1, 8),
            (2, 2, 4),
        ] {
            assert_eq!(blurred[(12 + x, 12 + y)], grey(value), "offset ({x}, {y})");
        }
    }

    #[test]
    fn gaussian_reads_outside_the_requested_rectangle() {
        // Same formula, offsets (1..=3, 2..=3) from the white pixel.
        let blurred = gaussian(&white_pixel(), 13..16, 14..16, 2.);
        assert_eq!(blurred.dimensions(), (3, 2));
        assert!(blurred.pixels().copied().eq([5, 4, 2, 3, 2, 1].map(grey)));
    }

    #[test]
    fn gaussian_step_is_symmetric_including_alpha() {
        let step = RgbaImage::from_fn(24, 3, |x, _| Rgba([if x < 12 { 0 } else { 255 }; 4]));
        let blurred = gaussian(&step, 0..24, 0..3, 2.);
        assert!(blurred[(11, 1)][3] > 0);
        for x in 0..12 {
            let left = blurred[(x, 1)];
            assert_eq!(left, Rgba([left[0]; 4]));
            assert_eq!(blurred[(23 - x, 1)], Rgba([255 - left[0]; 4]));
        }
    }

    #[test]
    fn gaussian_repeats_the_picture_edge() {
        let edge = RgbaImage::from_fn(20, 3, |x, _| grey(if x == 0 { 255 } else { 0 }));
        // At x = 0 the edge gets the centre and one whole side of the kernel.
        // 255 (S+1)/(2S) ≈ 152.93 at σ = 2.
        assert_eq!(gaussian(&edge, 0..20, 0..3, 2.)[(0, 1)], grey(153));
        // At σ = 3, 255 Σ(i=x..15) exp(-i²/18) / 7.519885 gives 1.532
        // and 0.564. Stopping at three deviations would give 1 and 0.
        let blurred = gaussian(&edge, 0..20, 0..3, 3.);
        assert_eq!(blurred[(8, 1)], grey(2));
        assert_eq!(blurred[(9, 1)], grey(1));
    }

    #[test]
    fn zero_gaussian_crops_without_filtering() {
        let image = white_pixel();
        let result = gaussian(&image, 12..14, 11..13, 0.);
        assert_eq!(result.dimensions(), (2, 2));
        assert_eq!(result[(0, 1)], grey(255));
        assert_eq!(result[(1, 1)], grey(0));
    }

    fn pixels(rows: [[u8; 4]; 3]) -> RgbaImage {
        RgbaImage::from_fn(4, 3, |x, y| {
            let value = rows[y as usize][x as usize];
            Rgba([value, 20, 30, 255 - value])
        })
    }

    #[test]
    fn overlapping_shift_reads_only_the_capture_before_glass() {
        let before = pixels([[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]]);
        let mut page = before.clone();
        // A later mark stays visible outside the glass and must not move inside it.
        page[(0, 0)] = Rgba([99, 20, 30, 156]);
        shift_pixels(&mut page, &before, 1..4, 1..3, (1, 1));
        assert_eq!(page, pixels([[99, 2, 3, 4], [5, 1, 2, 3], [9, 5, 6, 7]]));
    }

    #[test]
    #[should_panic(expected = "source outside image")]
    fn shift_rejects_out_of_bounds_reads() {
        let before = RgbaImage::new(4, 3);
        shift_pixels(&mut before.clone(), &before, 1..4, 1..3, (-1, 0));
    }

    #[test]
    fn restore_only_takes_the_part_of_the_item_inside_the_glass() {
        let before = pixels([[1; 4]; 3]);
        let page = pixels([[9; 4]; 3]);
        let mut expected = pixels([[2, 2, 2, 2], [2, 1, 1, 2], [2, 2, 2, 2]]);
        restore_item(&mut expected, &before, &page, (1..4, 1..3), (0..3, 0..2));
        assert_eq!(expected, pixels([[2, 2, 2, 2], [2, 9, 9, 2], [2, 2, 2, 2]]));
    }

    #[test]
    #[should_panic(expected = "shift changed the background")]
    fn restore_rejects_a_changed_background_under_the_item() {
        let before = pixels([[1; 4]; 3]);
        let page = pixels([[9; 4]; 3]);
        let mut expected = before.clone();
        expected[(2, 1)][3] -= 1;
        restore_item(&mut expected, &before, &page, (1..4, 1..3), (0..3, 0..2));
    }
}
