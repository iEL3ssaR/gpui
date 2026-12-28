pub(super) mod blur;
#[cfg(any(test, feature = "bench-support"))]
mod counts;

use std::mem::{offset_of, size_of};
use std::ops::Range;

use anyhow::{Context, Result};
use gpui::{Backdrop, Bounds, ScaledPixels, Scene, point, size};
use windows::Win32::Graphics::{
    Direct3D11::{
        D3D11_BIND_SHADER_RESOURCE, D3D11_BOX, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
        ID3D11Device, ID3D11ShaderResourceView, ID3D11Texture2D,
    },
    Dxgi::Common::DXGI_SAMPLE_DESC,
};

use super::{
    D3D11Renderer, DirectXRendererDevices, DirectXResources, PipelineState, RENDER_TARGET_FORMAT,
    ShaderModule, create_opaque_blend_state,
};

/// The sharp copy and optional blur targets grow and drop together.
pub(super) struct Scratch {
    blur: Option<blur::Targets>,
    texture: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    width: u32,
    height: u32,
}

impl Scratch {
    fn new(device: &ID3D11Device, width: u32, height: u32) -> Result<Self> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: RENDER_TARGET_FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let mut texture = None;
        // SAFETY: The descriptor and output live through the call. The default-usage
        // texture needs no initial data, and we copy every texel the shader can read.
        unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture))? };
        let texture = texture.context("creating backdrop texture")?;
        let mut view = None;
        // SAFETY: The texture belongs to this device and its typed format and
        // shader-resource binding support a default view of the single mip.
        unsafe { device.CreateShaderResourceView(&texture, None, Some(&mut view))? };
        Ok(Self {
            blur: None,
            texture,
            view: view.context("creating backdrop shader resource view")?,
            width,
            height,
        })
    }
}

/// Only the rectangle written by this copy is valid, regardless of texture capacity.
struct Captured {
    view: ID3D11ShaderResourceView,
    origin: [i32; 2],
    size: [i32; 2],
}

impl DirectXResources {
    fn copy_backdrop(
        &mut self,
        devices: &DirectXRendererDevices,
        backdrop: &Backdrop,
    ) -> Result<Option<Captured>> {
        let target = Bounds::new(
            point(ScaledPixels(0.), ScaledPixels(0.)),
            size(
                ScaledPixels(self.viewport.Width),
                ScaledPixels(self.viewport.Height),
            ),
        );
        let bounds = backdrop.read_bounds().intersect(&target);
        if bounds.is_empty() {
            return Ok(None);
        }
        let region = D3D11_BOX {
            left: bounds.left().floor().0 as u32,
            top: bounds.top().floor().0 as u32,
            right: bounds.right().ceil().0 as u32,
            bottom: bounds.bottom().ceil().0 as u32,
            front: 0,
            back: 1,
        };
        let width = region.right - region.left;
        let height = region.bottom - region.top;
        let (old_width, old_height) = self
            .backdrop_scratch
            .as_ref()
            .map_or((0, 0), |scratch| (scratch.width, scratch.height));
        if width > old_width || height > old_height {
            self.backdrop_scratch = Some(Scratch::new(
                &devices.device,
                width.max(old_width),
                height.max(old_height),
            )?);
        }
        let scratch = self
            .backdrop_scratch
            .as_ref()
            .context("missing backdrop texture")?;
        let source = self
            .render_target
            .as_ref()
            .context("missing render target")?;
        // SAFETY: Both textures are distinct, single-sample and use RENDER_TARGET_FORMAT.
        // The box is inside the source and fits at (0, 0) in the destination.
        // The previous draw unbound the scratch view before we overwrite it.
        unsafe {
            devices.device_context.CopySubresourceRegion(
                &scratch.texture,
                0,
                0,
                0,
                0,
                source,
                0,
                Some(&region),
            );
        }
        #[cfg(any(test, feature = "bench-support"))]
        counts::copy(width, height);
        Ok(Some(Captured {
            view: scratch.view.clone(),
            origin: [region.left as i32, region.top as i32],
            size: [width as i32, height as i32],
        }))
    }
}

/// Matches Instance in glass_backdrop.hlsl. Rectangles are x, y, width, height.
#[repr(C)]
pub(super) struct Instance {
    bounds: [f32; 4],
    content_mask: [f32; 4],
    copy_origin: [i32; 2],
    copy_size: [i32; 2],
    offset: [i32; 2],
    padding: [u32; 2],
}

const _: () = {
    assert!(size_of::<Instance>() == 64);
    assert!(offset_of!(Instance, bounds) == 0);
    assert!(offset_of!(Instance, content_mask) == 16);
    assert!(offset_of!(Instance, copy_origin) == 32);
    assert!(offset_of!(Instance, copy_size) == 40);
    assert!(offset_of!(Instance, offset) == 48);
    assert!(offset_of!(Instance, padding) == 56);
};

pub(super) fn pipeline(device: &ID3D11Device) -> Result<PipelineState<Instance>> {
    PipelineState::new(
        device,
        "backdrop_pipeline",
        ShaderModule::GlassBackdrop,
        1,
        create_opaque_blend_state(device)?,
    )
}

fn rect(bounds: Bounds<ScaledPixels>) -> [f32; 4] {
    [
        bounds.origin.x.0,
        bounds.origin.y.0,
        bounds.size.width.0,
        bounds.size.height.0,
    ]
}

/// At equal order quads draw before backdrops. Keep absolute indices so
/// the depth of each quad stays the same across all parts of the frame.
pub(super) fn opaque_quad_range(scene: &Scene, start: usize, next_backdrop: usize) -> Range<usize> {
    let end = match scene.backdrops.get(next_backdrop) {
        Some(next) => start + scene.quads[start..].partition_point(|quad| quad.order <= next.order),
        None => scene.quads.len(),
    };
    start..end
}

impl D3D11Renderer {
    pub(super) fn release_unused_backdrop(&mut self, scene: &Scene) {
        #[cfg(any(test, feature = "bench-support"))]
        counts::reset();
        if scene.backdrops.is_empty()
            && let Some(resources) = &mut self.resources
        {
            resources.backdrop_scratch.take();
        }
    }

    pub(super) fn draw_backdrops(
        &mut self,
        scene: &Scene,
        range: Range<usize>,
        quad_cursor: usize,
    ) -> Result<()> {
        let next_backdrop = range.end;
        for backdrop in &scene.backdrops[range] {
            let resources = self.resources.as_mut().context("resources missing")?;
            let devices = self.devices.as_ref().context("devices missing")?;
            if let Some(copy) = resources.copy_backdrop(devices, backdrop)? {
                let copy = self.blur_backdrop(copy, backdrop.blur)?;
                // Consume each copy before the next one reuses the texture.
                self.draw_backdrop(copy, backdrop)?;
            }
        }
        // The ordinary quad batches consumed the previous part. No quads
        // can fall between panes of this batch, so the cursor is its end.
        let opaque = opaque_quad_range(scene, quad_cursor, next_backdrop);
        if !opaque.is_empty() {
            // Backdrops used a fixed depth. Quads need their individual depths.
            self.set_viewport_depth_range(0.0, 1.0)?;
            self.draw_opaque_quads(opaque)?;
        }
        Ok(())
    }

    fn draw_backdrop(&mut self, copy: Captured, backdrop: &Backdrop) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;
        let offset = backdrop.drawing.offset;
        let instance = Instance {
            bounds: rect(backdrop.copy.bounds),
            content_mask: rect(backdrop.copy.content_mask.bounds),
            copy_origin: copy.origin,
            copy_size: copy.size,
            offset: [offset.x.0 as i32, offset.y.0 as i32],
            padding: [0; 2],
        };
        let pipeline = &mut self.pipelines.backdrop_pipeline;
        pipeline.update_buffer(&devices.device, &devices.device_context, &[instance])?;
        pipeline.draw_range_with_texture(
            &devices.device_context,
            &[Some(copy.view)],
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            &[None],
            0,
            1,
        )
    }
}

#[cfg(test)]
mod count_test;
#[cfg(test)]
mod safety;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FontRenderingParams, directx_devices::DirectXDevices};
    use gpui::{BackdropCopy, BackdropDrawing, ContentMask, DevicePixels, Quad};

    const BLACK: [f32; 4] = [0., 0., 0., 1.];

    pub(super) fn scene(backdrop_size: Option<(f32, f32)>) -> Scene {
        scene_with_blur(backdrop_size, ScaledPixels(0.))
    }

    fn scene_with_blur(backdrop_size: Option<(f32, f32)>, blur: ScaledPixels) -> Scene {
        let mut scene = Scene::default();
        let bounds = Bounds::new(
            point(ScaledPixels(0.), ScaledPixels(0.)),
            size(ScaledPixels(16.), ScaledPixels(32.)),
        );
        scene.insert_primitive(Quad {
            bounds,
            content_mask: ContentMask { bounds },
            background: gpui::red().into(),
            ..Default::default()
        });
        if let Some((width, height)) = backdrop_size {
            let bounds = Bounds::new(
                point(ScaledPixels(12.), ScaledPixels(8.)),
                size(ScaledPixels(width), ScaledPixels(height)),
            );
            scene.insert_primitive(Backdrop {
                order: 0,
                copy: BackdropCopy {
                    bounds,
                    content_mask: ContentMask { bounds },
                    reach: ScaledPixels(4.) + gpui::blur_reach(blur),
                },
                blur,
                drawing: BackdropDrawing {
                    offset: point(ScaledPixels(4.), ScaledPixels(0.)),
                },
            });
        }
        scene.finish();
        scene
    }

    pub(super) fn scratch(renderer: &D3D11Renderer) -> Option<&Scratch> {
        renderer
            .resources
            .as_ref()
            .unwrap()
            .backdrop_scratch
            .as_ref()
    }

    pub(super) fn offscreen_renderer() -> Result<D3D11Renderer> {
        D3D11Renderer::new_offscreen(
            &DirectXDevices::new()?,
            FontRenderingParams {
                gamma_ratios: gpui::get_gamma_correction_ratios(1.8),
                grayscale_enhanced_contrast: 1.,
                subpixel_enhanced_contrast: 0.5,
                is_bgr: false,
            },
        )
    }

    #[test]
    fn solid_rectangles_stop_at_the_next_backdrop() -> Result<()> {
        let bounds = |x, y, w, h| {
            Bounds::new(
                point(ScaledPixels(x), ScaledPixels(y)),
                size(ScaledPixels(w), ScaledPixels(h)),
            )
        };
        let solid = |bounds, color: gpui::Hsla| Quad {
            bounds,
            content_mask: ContentMask { bounds },
            background: color.into(),
            ..Default::default()
        };
        let pane = |bounds| Backdrop {
            order: 0,
            copy: BackdropCopy {
                bounds,
                content_mask: ContentMask { bounds },
                reach: ScaledPixels(8.),
            },
            blur: ScaledPixels(0.),
            drawing: BackdropDrawing {
                offset: point(ScaledPixels(8.), ScaledPixels(0.)),
            },
        };
        let mut scene = Scene::default();
        scene.insert_primitive(solid(bounds(0., 0., 96., 48.), gpui::blue()));
        scene.insert_primitive(pane(bounds(8., 8., 64., 32.)));
        scene.insert_primitive(solid(bounds(16., 16., 4., 8.), gpui::red()));
        scene.insert_primitive(pane(bounds(12., 12., 48., 20.)));
        scene.insert_primitive(solid(bounds(40., 16., 4., 8.), gpui::white()));
        scene.finish();

        let mut renderer = offscreen_renderer()?;
        renderer.try_resize(size(DevicePixels(96), DevicePixels(48)))?;
        renderer.render(&scene, BLACK)?;
        let image = renderer.read_render_target()?;
        // Only the second pane sees red. Neither pane should see white.
        assert_eq!(image.get_pixel(25, 20).0, [255, 0, 0, 255]);
        assert_eq!(image.get_pixel(33, 20).0, [0, 0, 255, 255]);
        assert_eq!(image.get_pixel(41, 20).0, [255, 255, 255, 255]);
        assert_eq!(image.get_pixel(49, 20).0, [0, 0, 255, 255]);
        Ok(())
    }

    #[test]
    fn backdrop_texture_lifetime() -> Result<()> {
        check_lifetime(ScaledPixels(0.))?;
        check_lifetime(ScaledPixels(1.))
    }

    fn check_lifetime(blur: ScaledPixels) -> Result<()> {
        let scene = |bounds| scene_with_blur(bounds, blur);
        let textures = |renderer: &D3D11Renderer| -> Result<_> {
            let scratch = scratch(renderer).unwrap();
            assert_eq!(scratch.blur.is_some(), blur.0 > 0.);
            let targets = scratch
                .blur
                .as_ref()
                .map(blur::Targets::resources)
                .transpose()?;
            Ok((scratch.texture.clone(), targets))
        };
        let mut renderer = offscreen_renderer()?;
        assert!(scratch(&renderer).is_none());
        renderer.try_resize(size(DevicePixels(64), DevicePixels(48)))?;
        renderer.render(&scene(None), BLACK)?;
        assert!(scratch(&renderer).is_none());

        let original = scene(Some((12., 16.)));
        renderer.render(&original, BLACK)?;
        let first = textures(&renderer)?;
        renderer.render(&original, BLACK)?;
        assert_eq!(textures(&renderer)?, first);
        renderer.render(&scene(Some((8., 8.))), BLACK)?;
        assert_eq!(textures(&renderer)?, first);

        renderer.render(&scene(Some((20., 8.))), BLACK)?;
        let (copy, targets) = textures(&renderer)?;
        assert_ne!(copy, first.0);
        if let Some(old) = &first.1 {
            for new in targets.unwrap() {
                assert!(!old.contains(&new));
            }
        }
        drop(copy);
        drop(first);
        // Keep the taller allocation, including both sides of the reach.
        let grown = scratch(&renderer).unwrap();
        let extra = 2 * gpui::blur_reach(blur).0 as u32;
        assert_eq!((grown.width, grown.height), (28 + extra, 24 + extra));

        renderer.render(&scene(None), BLACK)?;
        assert!(scratch(&renderer).is_none(), "frame without backdrops");
        renderer.render(&original, BLACK)?;
        textures(&renderer)?;
        renderer.try_resize(size(DevicePixels(48), DevicePixels(40)))?;
        assert!(scratch(&renderer).is_none(), "resize");

        renderer.render(&original, BLACK)?;
        textures(&renderer)?;
        renderer.handle_device_lost(&DirectXDevices::new()?)?;
        assert!(scratch(&renderer).is_none(), "device replacement");
        let rebuilt = scene(Some((12., 16.)));
        renderer.mark_drawable();
        renderer.render(&rebuilt, BLACK)?;
        textures(&renderer)?;
        let image = renderer.read_render_target()?;
        // The shifted edge is at x = 20, with a radius of 3 for the blurred pane.
        if blur.0 == 0. {
            assert_eq!(image.get_pixel(18, 12).0, [255, 0, 0, 255]);
            assert_eq!(image.get_pixel(22, 12).0, [0, 0, 0, 255]);
        } else {
            assert_eq!(image.get_pixel(16, 12).0, [255, 0, 0, 255]);
            assert!((1..255).contains(&image.get_pixel(20, 12)[0]));
            assert_eq!(image.get_pixel(23, 12).0, [0, 0, 0, 255]);
        }
        Ok(())
    }
}
