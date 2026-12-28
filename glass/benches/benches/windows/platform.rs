//! The two factories used by #[gpui::bench]. A headless WindowsPlatform
//! supplies NoopTextSystem and BenchReport omits the lowest GPU time.
use std::{borrow::Cow, cell::Cell, sync::Arc, time::Duration};

use gpui::{
    DevicePixels, GpuStats, PlatformAtlas, PlatformHeadlessRenderer, PlatformTextSystem, Result,
    Scene, Size,
};
use gpui_platform_windows::D3D11HeadlessRenderer;

pub(super) fn bench_text_system() -> Arc<dyn PlatformTextSystem> {
    thread_local! {
        static TEXT: Arc<dyn PlatformTextSystem> = {
            let text = gpui_platform_windows::text_system().expect("DirectWrite");
            text.add_fonts(vec![Cow::Borrowed(include_bytes!(
                "../../../../assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf"
            ))]).expect("IBM Plex Sans");
            text
        };
    }
    TEXT.with(Arc::clone)
}

pub(super) fn current_headless_renderer() -> Result<Option<Box<dyn PlatformHeadlessRenderer>>> {
    Ok(Some(Box::new(Renderer(D3D11HeadlessRenderer::new()?))))
}

struct Renderer(D3D11HeadlessRenderer);

thread_local! {
    static SAMPLE: Cell<(usize, Option<Duration>)> = const { Cell::new((0, None)) };
}

pub(super) fn take_sample() -> (usize, Option<Duration>) {
    SAMPLE.take()
}

impl PlatformHeadlessRenderer for Renderer {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
    ) -> Result<image::RgbaImage> {
        self.0.render_scene_to_image(scene, size)
    }

    fn render_scene(&mut self, scene: &Scene, size: Size<DevicePixels>) -> Result<()> {
        self.0.render_scene(scene, size)
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.0.sprite_atlas()
    }

    fn take_gpu_stats(&mut self) -> Result<GpuStats> {
        let stats = self.0.take_gpu_stats()?;
        // bench_renderer drains once before timing and once afterwards.
        // Overwrite the setup sample. Disjoint frames have no timestamp.
        let frames = stats.vertex_shader_invocations.len();
        assert_eq!(frames, stats.fragment_shader_invocations.len());
        SAMPLE.set((frames, stats.frame_times.iter().copied().min()));
        Ok(stats)
    }
}
