// Shared by the scene batch test and the Windows screenshot tests.
// Paint every white block on black before inserting any of the panes.
pub const HEIGHT: u32 = 128;

pub fn width(close: bool) -> u32 {
    if close { 627 } else { 780 }
}

#[derive(Clone, Copy)]
pub struct Pane {
    pub bounds: [u32; 4],
    pub sigma: f32,
    pub extra: u32,
}

impl Pane {
    pub fn block(self) -> [u32; 4] {
        let [x, y, w, h] = self.bounds;
        [x + w / 2, y, w / 2, h]
    }
}

pub fn panes(close: bool) -> [Pane; 6] {
    // All panes touch the bottom. The last must also touch the right edge
    // to exercise horizontal clamping when the allocation is too large.
    [
        (16, 16, 112, 96, 20., 0),
        (208, 192, 36, 24, 3., 0),
        (324, 264, 44, 32, 0., 32),
        (448, 369, 80, 72, 11.8, 0),
        (608, 501, 64, 56, 10., 0),
        (752, 599, 28, 20, 3.5, 0),
    ]
    .map(|(far, near, w, h, sigma, extra)| Pane {
        bounds: [if close { near } else { far }, HEIGHT - h, w, h],
        sigma,
        extra,
    })
}
