use std::cell::Cell;
use windows::Win32::Graphics::Direct3D11::D3D11_VIEWPORT;

#[derive(Clone, Copy, Default)]
struct Counts {
    copies: u64,
    copied_pixels: u64,
    steps: u64,
    blurred_pixels: u64,
    reads: u64,
}

// A frame is submitted synchronously. Keep its counts separate from other
// test threads and from scratch textures that can grow during the frame.
thread_local! {
    static FRAME: Cell<Counts> = Cell::default();
}

pub(super) fn reset() {
    FRAME.set(Counts::default());
}

pub(super) fn copy(width: u32, height: u32) {
    let mut frame = FRAME.get();
    frame.copies += 1;
    frame.copied_pixels += u64::from(width) * u64::from(height);
    FRAME.set(frame);
}

pub(super) fn blur(viewport: &D3D11_VIEWPORT, radius: i32) {
    let mut frame = FRAME.get();
    let pixels = viewport.Width as u64 * viewport.Height as u64;
    frame.steps += 1;
    frame.blurred_pixels += pixels;
    // glass_blur_fragment loads the centre and two samples at each distance.
    frame.reads += pixels * (1 + 2 * radius as u64);
    FRAME.set(frame);
}

pub(super) fn snapshot() -> [u64; 5] {
    let frame = FRAME.get();
    [
        frame.copies,
        frame.copied_pixels,
        frame.steps,
        frame.blurred_pixels,
        frame.reads,
    ]
}

#[cfg(feature = "bench-support")]
impl crate::D3D11HeadlessRenderer {
    /// Last frame on this thread, in order of copies, copied pixels, blur
    /// steps, pixels written by those steps and source pixels they read.
    pub fn backdrop_counts() -> [u64; 5] {
        snapshot()
    }
}
