use std::mem::{offset_of, size_of};
use std::slice;

use anyhow::{Context, Result, ensure};
use gpui::{ScaledPixels, blur_reach};
use windows::Win32::Graphics::{
    Direct3D11::{
        D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_TEXTURE2D_DESC,
        D3D11_USAGE_DEFAULT, D3D11_VIEWPORT, ID3D11Device, ID3D11RenderTargetView,
        ID3D11ShaderResourceView,
    },
    Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_SAMPLE_DESC},
};

use super::{
    Captured, D3D11Renderer, PipelineState, RENDER_TARGET_FORMAT, ShaderModule,
    create_opaque_blend_state,
};

// Matches Instance in glass_blur.hlsl.
#[repr(C)]
pub(in super::super) struct Instance {
    copy_size: [i32; 2],
    axis: [i32; 2],
    sigma: f32,
    radius: i32,
    padding: [u32; 2],
}

const _: () = {
    assert!(size_of::<Instance>() == 32);
    assert!(offset_of!(Instance, copy_size) == 0);
    assert!(offset_of!(Instance, axis) == 8);
    assert!(offset_of!(Instance, sigma) == 16);
    assert!(offset_of!(Instance, radius) == 20);
    assert!(offset_of!(Instance, padding) == 24);
};

pub(super) struct Targets {
    horizontal: Target,
    vertical: Target,
}

#[cfg(test)]
impl Targets {
    pub(super) fn resources(&self) -> Result<[windows::core::IUnknown; 2]> {
        use windows::core::Interface;

        // SAFETY: Each view keeps its underlying texture alive.
        unsafe {
            Ok([
                self.horizontal.input.GetResource()?.cast()?,
                self.vertical.input.GetResource()?.cast()?,
            ])
        }
    }
}

// Both views keep their single-mip texture alive.
struct Target {
    input: ID3D11ShaderResourceView,
    output: ID3D11RenderTargetView,
}

impl Target {
    fn new(device: &ID3D11Device, width: u32, height: u32, format: DXGI_FORMAT) -> Result<Self> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
            ..Default::default()
        };
        let mut texture = None;
        // SAFETY: The descriptor and output live through the call. Each pass
        // overwrites the full valid rectangle before any of it is sampled.
        unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture))? };
        let texture = texture.context("creating blur texture")?;
        let mut input = None;
        let mut output = None;
        // SAFETY: Both default views use the typed format and bind flags above.
        // The texture and output slots are live throughout both calls.
        unsafe {
            device.CreateShaderResourceView(&texture, None, Some(&mut input))?;
            device.CreateRenderTargetView(&texture, None, Some(&mut output))?;
        }
        Ok(Self {
            input: input.context("creating blur shader resource view")?,
            output: output.context("creating blur render target view")?,
        })
    }
}

impl D3D11Renderer {
    pub(super) fn blur_backdrop(&mut self, copy: Captured, blur: ScaledPixels) -> Result<Captured> {
        if blur.0 == 0. {
            return Ok(copy);
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        let device = &devices.device;
        let context = &devices.device_context;
        let resources = self.resources.as_mut().context("resources missing")?;
        let scratch = resources
            .backdrop_scratch
            .as_mut()
            .context("missing backdrop copy")?;
        let targets = match &mut scratch.blur {
            Some(targets) => targets,
            None => scratch.blur.insert(Targets {
                horizontal: Target::new(
                    device,
                    scratch.width,
                    scratch.height,
                    DXGI_FORMAT_R16G16B16A16_FLOAT,
                )?,
                vertical: Target::new(device, scratch.width, scratch.height, RENDER_TARGET_FORMAT)?,
            }),
        };
        let pipeline = match &mut self.pipelines.blur_pipeline {
            Some(pipeline) => pipeline,
            None => self.pipelines.blur_pipeline.insert(PipelineState::new(
                device,
                "blur_pipeline",
                ShaderModule::GlassBlur,
                2,
                create_opaque_blend_state(device)?,
            )?),
        };
        let batch = self
            .globals
            .batch_params_buffer
            .as_ref()
            .context("batch params buffer missing")?;
        let passes = [[1, 0], [0, 1]].map(|axis| Instance {
            copy_size: copy.size,
            axis,
            sigma: blur.0,
            radius: blur_reach(blur).0 as i32,
            padding: [0; 2],
        });
        pipeline.update_buffer(device, context, &passes)?;

        // The cached viewport omits this batch's fixed quad depth.
        let mut saved = D3D11_VIEWPORT::default();
        let mut count = 1;
        // SAFETY: The count describes exactly one writable viewport.
        unsafe { context.RSGetViewports(&mut count, Some(&mut saved)) };
        ensure!(count == 1, "expected one backdrop viewport");
        let viewport = D3D11_VIEWPORT {
            Width: copy.size[0] as f32,
            Height: copy.size[1] as f32,
            MaxDepth: 1.,
            ..Default::default()
        };
        // SAFETY: The slices cover one slot each. Detach any previous input
        // before writing, and restrict both passes to the copied rectangle.
        unsafe {
            context.VSSetShaderResources(0, Some(&[None]));
            context.PSSetShaderResources(0, Some(&[None]));
            context.RSSetViewports(Some(&[viewport]));
        }
        let draw = |index, input: &ID3D11ShaderResourceView, target: &Target| {
            // SAFETY: These are distinct textures on this device. Replacing
            // the RTV releases the previous output before binding it as input.
            unsafe { context.OMSetRenderTargets(Some(&[Some(target.output.clone())]), None) };
            // The helper clears VS and PS slot 0 before the next target change.
            let result = pipeline.draw_range_with_texture(
                context,
                &[Some(input.clone())],
                batch,
                &[None],
                index,
                1,
            );
            #[cfg(any(test, feature = "bench-support"))]
            if result.is_ok() {
                super::counts::blur(&viewport, passes[index as usize].radius);
            }
            result
        };
        let result = draw(0, &copy.view, &targets.horizontal)
            .and_then(|()| draw(1, &targets.horizontal.input, &targets.vertical));
        // SAFETY: pre_draw's views and the saved viewport are still live.
        // Restore them even if a batch buffer update failed between passes.
        unsafe {
            context.OMSetRenderTargets(
                Some(slice::from_ref(&resources.render_target_view)),
                resources.depth_stencil_view.as_ref(),
            );
            context.RSSetViewports(Some(&[saved]));
        }
        result?;
        Ok(Captured {
            view: targets.vertical.input.clone(),
            ..copy
        })
    }
}

#[test]
fn zero_blur_allocates_no_blur_resources() -> anyhow::Result<()> {
    use super::tests::{offscreen_renderer, scene, scratch};
    use gpui::{DevicePixels, ScaledPixels, size};

    let mut renderer = offscreen_renderer()?;
    renderer.try_resize(size(DevicePixels(64), DevicePixels(48)))?;
    let mut frame = scene(Some((12., 16.)));
    for sigma in [0., 3.] {
        let pane = &mut frame.backdrops[0];
        pane.blur = ScaledPixels(sigma);
        pane.copy.reach = ScaledPixels(4.) + gpui::blur_reach(pane.blur);
        renderer.render(&frame, [0., 0., 0., 1.])?;
        assert_eq!(scratch(&renderer).unwrap().blur.is_some(), sigma > 0.);
        assert_eq!(renderer.pipelines.blur_pipeline.is_some(), sigma > 0.);
    }
    Ok(())
}
