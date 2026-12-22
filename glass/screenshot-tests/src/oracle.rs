use std::ops::Range;

use image::RgbaImage;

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

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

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
}
