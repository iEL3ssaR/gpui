use super::{counts, tests::offscreen_renderer};
use anyhow::Result;
use gpui::{
    Backdrop, BackdropCopy, BackdropDrawing, Bounds, ContentMask, DevicePixels, Quad, ScaledPixels,
    Scene, blur_reach, point, size,
};

// Same logical coordinates as the benchmark. A solid page is enough for the
// work counters, and keeps this test independent of the platform text system.
fn frame(panes: &[[f32; 5]]) -> Scene {
    let scale = |p| ScaledPixels(2. * p);
    let bounds = Bounds::new(Default::default(), size(scale(1920.), scale(1080.)));
    let content_mask = ContentMask { bounds };
    let mut scene = Scene::default();
    scene.insert_primitive(Quad {
        bounds,
        content_mask,
        background: gpui::red().into(),
        ..Default::default()
    });
    for &[x, y, w, h, strength] in panes {
        let blur = scale(strength);
        scene.insert_primitive(Backdrop {
            order: 0,
            copy: BackdropCopy {
                bounds: Bounds::new(point(scale(x), scale(y)), size(scale(w), scale(h))),
                content_mask,
                reach: blur_reach(blur),
            },
            blur,
            drawing: BackdropDrawing {
                offset: Default::default(),
            },
        });
    }
    scene.finish();
    scene
}

#[test]
fn backdrop_work_per_frame() -> Result<()> {
    let mut renderer = offscreen_renderer()?;
    renderer.try_resize(size(DevicePixels(3840), DevicePixels(2160)))?;
    // Copies, copied pixels, blur steps, blurred pixels, pixel reads.
    let mut check = |name: &str, scene: &Scene, expected: [u64; 5]| -> Result<()> {
        renderer.render(scene, [0., 0., 0., 1.])?;
        assert_eq!(counts::snapshot(), expected, "{name}");
        Ok(())
    };

    let page = frame(&[]);
    check("page", &page, [0; 5])?;
    let card = |strength| frame(&[[760., 390., 400., 300., strength]]);
    // Sharp: 800 × 600, no passes. Otherwise add ceil(6 × strength)
    // on each side at 2×. Each axis reads the centre and both sides.
    check("sharp", &card(0.), [1, 480_000, 0, 0, 0])?;
    // 836 × 636, two passes of 37 reads each.
    check("card 3", &card(3.), [1, 531_696, 2, 1_063_392, 39_345_504])?;
    // 920 × 720, two passes of 121 reads each.
    check(
        "card 10",
        &card(10.),
        [1, 662_400, 2, 1_324_800, 160_300_800],
    )?;
    // 1040 × 840, two passes of 241 reads each.
    check(
        "card 20",
        &card(20.),
        [1, 873_600, 2, 1_747_200, 421_075_200],
    )?;

    // Bar: 1400 × 248 = 347200, × 2 × 121 = 84022400 reads.
    // Bubble: 228 × 148 = 33744, × 2 × 37 = 2497056 reads.
    let stack = frame(&[[640., 508., 640., 64., 10.], [912., 512., 96., 56., 3.]]);
    check(
        "bar and bubble",
        &stack,
        [2, 380_944, 4, 761_888, 86_519_456],
    )?;

    // 436 × 276 = 120336, × 2 ×  37 =   8904864 reads
    // 442 × 282 = 124644, × 2 ×  43 =  10719384
    // 472 × 312 = 147264, × 2 ×  73 =  21500544
    // 520 × 360 = 187200, × 2 × 121 =  45302400
    // 542 × 382 = 207044, × 2 × 143 =  59214584 (radius 71)
    // 640 × 480 = 307200, × 2 × 241 = 148070400
    let six = frame(&[
        [220., 210., 200., 120., 3.],
        [860., 210., 200., 120., 3.5],
        [1500., 210., 200., 120., 6.],
        [220., 750., 200., 120., 10.],
        [860., 750., 200., 120., 11.8],
        [1500., 750., 200., 120., 20.],
    ]);
    for name in ["six panes", "six panes again"] {
        check(name, &six, [6, 1_093_688, 12, 2_187_376, 293_712_176])?;
    }

    // Only 160 × 100 visible. Add 18 on the right and bottom only.
    // 178 × 118 = 21004, × 2 × 37 = 1554296 reads.
    let clipped = frame(&[[-20., -10., 100., 60., 3.]]);
    check("clipped", &clipped, [1, 21_004, 2, 42_008, 1_554_296])?;
    check("page after glass", &page, [0; 5])
}
