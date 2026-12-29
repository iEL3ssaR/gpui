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
    // At 3.5 the border is 21. Input 842 × 130 and card 842 × 642,
    // each with 43 loads per direction. At 3.9 use 848 × 648 and 49.
    check(
        "input 3.5",
        &frame(&[[760., 518., 400., 44., 3.5]]),
        [1, 109_460, 2, 218_920, 9_413_560],
    )?;
    check(
        "card 3.5",
        &card(3.5),
        [1, 540_564, 2, 1_081_128, 46_488_504],
    )?;
    check(
        "card 3.9",
        &card(3.9),
        [1, 549_504, 2, 1_099_008, 53_851_392],
    )?;

    // C = copy area, H = all halving outputs, G = both Gaussian outputs.
    // Writes = C + H + G. Reads = 4(C + H) + kernel width × G.
    // 920 × 720 / 4 plus an interpolation cell each side gives 232 × 182.
    // Radius 13 adds 26 to each dimension.
    // H = (4 + 1) × 258 × 208, G = 232 × (208 + 182), kernel 27.
    check("card 10", &card(10.), [1, 662_400, 5, 1_021_200, 6_165_840])?;
    // 1040 × 840 starts at y = 660, four pixels into an eight-pixel cell.
    // H = (16 + 4 + 1) × 158 × 134, G = 132 × (134 + 108), kernel 27.
    check("card 20", &card(20.), [1, 873_600, 6, 1_350_156, 6_135_336])?;

    // Bar: C = 1400 × 248, H = 5 × 378 × 90, G = 352 × (90 + 64), kernel 27.
    // Bubble: 228 × 148 = 33744, × 2 × 37 = 2497056 reads.
    let stack = frame(&[[640., 508., 640., 64., 10.], [912., 512., 96., 56., 3.]]);
    check(
        "bar and bubble",
        &stack,
        [2, 380_944, 7, 638_996, 6_029_872],
    )?;

    // 436 × 276 = 120336, × 2 ×  37 =   8904864 reads
    // 442 × 282 = 124644, × 2 ×  43 =  10719384
    // C            H                G                    kernel   reads
    // 472 × 312         270 × 190   238 × (190 + 158)      33     3527448
    // 520 × 360     5 × 158 × 118   132 × (118 + 92)       27     1870120
    // 542 × 382     5 × 170 × 130   138 × (130 + 98)       33     2308488
    // 640 × 480    21 × 108 × 89     82 × (89 + 63)        27     2372736
    let six = frame(&[
        [220., 210., 200., 120., 3.],
        [860., 210., 200., 120., 3.5],
        [1500., 210., 200., 120., 6.],
        [220., 750., 200., 120., 10.],
        [860., 750., 200., 120., 11.8],
        [1500., 750., 200., 120., 20.],
    ]);
    for name in ["six panes", "six panes again"] {
        check(name, &six, [6, 1_093_688, 24, 1_950_012, 29_703_040])?;
    }

    // The window clips all borders. Weak kernels read 37 or 43 per axis.
    let whole = |strength| frame(&[[0., 0., 1920., 1080., strength]]);
    check(
        "whole 3",
        &whole(3.),
        [1, 8_294_400, 2, 16_588_800, 613_785_600],
    )?;
    check(
        "whole 3.5",
        &whole(3.5),
        [1, 8_294_400, 2, 16_588_800, 713_318_400],
    )?;
    // H = 5 × 988 × 568, G = 962 × (568 + 542), kernel 27.
    check(
        "whole 10",
        &whole(10.),
        [1, 8_294_400, 5, 12_168_140, 73_232_420],
    )?;
    // H = 21 × 508 × 298, G = 482 × (298 + 272), kernel 27.
    check(
        "whole 20",
        &whole(20.),
        [1, 8_294_400, 6, 11_748_204, 53_311_836],
    )?;

    // Only 160 × 100 visible. Add 18 on the right and bottom only.
    // 178 × 118 = 21004, × 2 × 37 = 1554296 reads.
    let clipped = frame(&[[-20., -10., 100., 60., 3.]]);
    check("clipped", &clipped, [1, 21_004, 2, 42_008, 1_554_296])?;
    check("page after glass", &page, [0; 5])
}

#[test]
fn card_read_budget() -> Result<()> {
    let mut renderer = offscreen_renderer()?;
    renderer.try_resize(size(DevicePixels(3840), DevicePixels(2160)))?;
    // Cover the widest kernel before each halving and the first one after.
    for strength in [3.99, 4., 7.99, 8., 15.99, 16., 20., 31.99, 32.] {
        let scene = frame(&[[760., 390., 400., 300., strength]]);
        renderer.render(&scene, [0., 0., 0., 1.])?;
        let [copies, pixels, _, _, reads] = counts::snapshot();
        let limit = if strength < 4. { 98 } else { 30 };
        assert_eq!(copies, 1);
        assert!(pixels > 0 && reads > 0);
        assert!(
            reads <= limit * pixels,
            "card {strength}: {reads} reads for {pixels} pixels"
        );
    }
    Ok(())
}
