use std::ops::Range;

use image::{Rgba, RgbaImage};

#[derive(Default)]
pub struct BlurDifferences {
    pub inside: u8,
    pub outside: u8,
}

impl BlurDifferences {
    pub fn matches(&self, limit: u8) -> bool {
        self.inside <= limit && self.outside == 0
    }
}

pub fn compare_blur(
    actual: &RgbaImage,
    expected: &RgbaImage,
    (columns, rows): &(Range<u32>, Range<u32>),
) -> Option<BlurDifferences> {
    if actual.dimensions() != expected.dimensions() {
        return None;
    }
    let mut differences = BlurDifferences::default();
    for (x, y, pixel) in actual.enumerate_pixels() {
        let maximum = if columns.contains(&x) && rows.contains(&y) {
            &mut differences.inside
        } else {
            &mut differences.outside
        };
        *maximum = (*maximum).max(pixel_difference(pixel, &expected[(x, y)]));
    }
    Some(differences)
}

// Rounding to 8 bits can shift an entire rectangle by one level. Contrast
// correction after glyph texture sampling can amplify that, so allow two
// levels (D3D11's assert_pixel allows three). This misses even a full-image
// shift of one or two levels. Allow four isolated edge pixels regardless of
// image size so larger scenes get no extra leeway. Those four can be entirely wrong.
pub const CHANNEL_LIMIT: u8 = 2;
pub const PIXEL_LIMIT: usize = 4;

#[derive(Debug, Default, PartialEq)]
pub struct Differences {
    pub max_channel: u8,
    pub changed_pixels: usize,
    pub over_limit: usize,
}

impl Differences {
    pub fn matches(&self) -> bool {
        self.over_limit <= PIXEL_LIMIT
    }
}

fn pixel_difference(a: &Rgba<u8>, b: &Rgba<u8>) -> u8 {
    a.0.into_iter()
        .zip(b.0)
        .map(|(x, y)| x.abs_diff(y))
        .max()
        .unwrap()
}

/// Return None if the dimensions differ, even if the pixel counts agree.
pub fn compare(actual: &RgbaImage, reference: &RgbaImage) -> Option<Differences> {
    if actual.dimensions() != reference.dimensions() {
        return None;
    }

    let mut differences = Differences::default();
    for (a, b) in actual.pixels().zip(reference.pixels()) {
        let delta = pixel_difference(a, b);
        differences.max_channel = differences.max_channel.max(delta);
        differences.changed_pixels += usize::from(delta > 0);
        differences.over_limit += usize::from(delta > CHANNEL_LIMIT);
    }
    Some(differences)
}

pub fn diff_image(actual: &RgbaImage, reference: Option<&RgbaImage>) -> RgbaImage {
    diff_image_with_limit(actual, reference, |_, _| CHANNEL_LIMIT)
}

pub fn diff_image_with_limit(
    actual: &RgbaImage,
    reference: Option<&RgbaImage>,
    limit: impl Fn(u32, u32) -> u8,
) -> RgbaImage {
    let (width, height) = reference.map_or((0, 0), RgbaImage::dimensions);
    RgbaImage::from_fn(
        width.max(actual.width()),
        height.max(actual.height()),
        |x, y| {
            let a = actual.get_pixel_checked(x, y);
            let b = reference.and_then(|image| image.get_pixel_checked(x, y));
            match (a, b) {
                (Some(a), Some(b)) if pixel_difference(a, b) > limit(x, y) => {
                    Rgba([255, 40, 100, 255])
                }
                (Some(_), None) | (None, Some(_)) => Rgba([255, 190, 0, 255]),
                _ => Rgba([20, 24, 32, 255]),
            }
        },
    )
}

#[test]
fn blur_accepts_exactly_the_inside_limit() {
    let expected = RgbaImage::new(4, 3);
    let mut actual = expected.clone();
    actual[(2, 1)][3] = 2;
    let diff = compare_blur(&actual, &expected, &(1..3, 1..2)).unwrap();
    assert_eq!((diff.inside, diff.outside), (2, 0));
    assert!(diff.matches(2));
}

#[test]
fn blur_rejects_one_excess_level_inside() {
    let expected = RgbaImage::new(4, 3);
    let mut actual = expected.clone();
    actual[(1, 1)][0] = 3;
    let diff = compare_blur(&actual, &expected, &(1..3, 1..2)).unwrap();
    assert_eq!((diff.inside, diff.outside), (3, 0));
    assert!(!diff.matches(2));
}

#[test]
fn blur_rejects_one_changed_level_outside() {
    let expected = RgbaImage::new(4, 3);
    let mut actual = expected.clone();
    actual[(3, 1)][3] = 1;
    let diff = compare_blur(&actual, &expected, &(1..3, 1..2)).unwrap();
    assert_eq!((diff.inside, diff.outside), (0, 1));
    assert!(!diff.matches(2));
}

#[test]
fn identical_images() {
    let image = RgbaImage::new(4, 3);
    assert_eq!(compare(&image, &image), Some(Differences::default()));
}

#[test]
fn two_levels_are_allowed_everywhere() {
    let reference = RgbaImage::new(6, 1);
    let actual = RgbaImage::from_pixel(6, 1, Rgba([1, 0, 2, 2]));
    let differences = compare(&actual, &reference).unwrap();
    assert_eq!(differences.max_channel, 2);
    assert_eq!(differences.changed_pixels, 6);
    assert_eq!(differences.over_limit, 0);
    assert!(differences.matches());
}

#[test]
fn count_pixels_once_and_include_alpha() {
    let reference = RgbaImage::new(5, 1);
    let mut actual = reference.clone();
    for x in 0..4 {
        actual.put_pixel(x, 0, Rgba([3, 3, 3, 0]));
    }
    let four = compare(&actual, &reference).unwrap();
    assert_eq!(four.over_limit, 4);
    assert!(four.matches());

    actual.put_pixel(4, 0, Rgba([0, 0, 0, 255]));
    let five = compare(&reference, &actual).unwrap();
    assert_eq!(five.max_channel, 255);
    assert_eq!(five.over_limit, 5);
    assert!(!five.matches());
}

#[test]
fn different_sizes_fail_and_show_both_extents() {
    let actual = RgbaImage::new(1, 2);
    let reference = RgbaImage::new(2, 1);
    assert_eq!(compare(&actual, &reference), None);
    let diff = diff_image(&actual, Some(&reference));
    assert_eq!(diff.dimensions(), (2, 2));
    assert_ne!(diff[(0, 0)], diff[(0, 1)]);
    assert_eq!(diff[(0, 1)], diff[(1, 0)]);
    assert_eq!(diff[(0, 0)], diff[(1, 1)]);
}
