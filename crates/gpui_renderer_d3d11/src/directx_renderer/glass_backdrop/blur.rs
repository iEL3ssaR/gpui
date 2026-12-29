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

// Four halvings at the window's cap of 64, two Gaussian draws and one expansion.
const MAX_PASSES: usize = 7;
const GAUSSIAN: u32 = 0;
const HALVE: u32 = 1;
const EXPAND: u32 = 2;

// Matches Instance in glass_blur.hlsl.
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(in super::super) struct Instance {
    input_size: [i32; 2],
    output_size: [i32; 2],
    offset: [i32; 2],
    axis: [i32; 2],
    sigma: f32,
    radius: i32,
    operation: u32,
    factor: i32,
}

const _: () = {
    assert!(size_of::<Instance>() == 48);
    assert!(offset_of!(Instance, input_size) == 0);
    assert!(offset_of!(Instance, output_size) == 8);
    assert!(offset_of!(Instance, offset) == 16);
    assert!(offset_of!(Instance, axis) == 24);
    assert!(offset_of!(Instance, sigma) == 32);
    assert!(offset_of!(Instance, radius) == 36);
    assert!(offset_of!(Instance, operation) == 40);
    assert!(offset_of!(Instance, factor) == 44);
};

fn blur_passes(
    origin: [i32; 2],
    size: [i32; 2],
    blur: ScaledPixels,
    buffer: &mut [Instance; MAX_PASSES],
) -> &[Instance] {
    if blur.0 < 8. {
        for (pass, axis) in buffer.iter_mut().zip([[1, 0], [0, 1]]) {
            *pass = Instance {
                input_size: size,
                output_size: size,
                axis,
                sigma: blur.0,
                radius: blur_reach(blur).0 as i32,
                operation: GAUSSIAN,
                ..Default::default()
            };
        }
        return &buffer[..2];
    }

    // Keep at least four pixels of strength on the last level.
    let mut halves = 1;
    let mut factor = 2;
    while blur.0 >= 8. * factor as f32 && halves < MAX_PASSES - 3 {
        halves += 1;
        factor *= 2;
    }
    let f = factor as f32;
    let s = blur.0 / f;
    // Subtract the variances of the box average and bilinear reconstruction.
    let sigma = (s * s - (1. - 1. / (f * f)) / 12. - 1. / 6.).sqrt();
    let radius = (3. * s - 1.5).floor() as i32;

    // Align outwards to the window grid. U includes one cell on each side
    // for interpolation. P also includes the two Gaussian margins.
    let phase = origin.map(|p| p % factor);
    let extent = |i: usize| (phase[i] + size[i] + factor - 1) / factor + 2;
    let u = [extent(0), extent(1)];
    let padded = u.map(|n| n + 2 * radius);
    let mut input_size = size;
    for (i, pass) in buffer[..halves].iter_mut().enumerate() {
        let output_size = padded.map(|n| n * (factor >> (i + 1)));
        *pass = Instance {
            input_size,
            output_size,
            operation: HALVE,
            ..Default::default()
        };
        input_size = output_size;
    }
    // Only the first draw reads beyond the source. It repeats original
    // device pixels, including in cells that straddle a window edge.
    buffer[0].offset = phase.map(|p| -p - (radius + 1) * factor);

    // Consume the padding on one axis at a time, keeping complete kernels.
    for (i, axis) in [[1, 0], [0, 1]].into_iter().enumerate() {
        let mut output_size = input_size;
        output_size[i] = u[i];
        buffer[halves + i] = Instance {
            input_size,
            output_size,
            offset: axis.map(|v| v * radius),
            axis,
            sigma,
            radius,
            operation: GAUSSIAN,
            ..Default::default()
        };
        input_size = output_size;
    }
    buffer[halves + 2] = Instance {
        input_size: u,
        output_size: size,
        offset: phase.map(|p| p + factor),
        operation: EXPAND,
        factor,
        ..Default::default()
    };
    &buffer[..halves + 3]
}

pub(super) struct Targets {
    intermediate: [Option<Target>; 2],
    final_image: Target,
}

impl Targets {
    // All draws except the last alternate between two float textures. Each
    // writes a smaller rectangle than its predecessor, so size them from
    // their first use. Padding can grow even when the sharp copy still fits.
    fn prepare(&mut self, device: &ID3D11Device, passes: &[Instance]) -> Result<()> {
        for (slot, pass) in self
            .intermediate
            .iter_mut()
            .zip(&passes[..passes.len() - 1])
        {
            let [w, h] = pass.output_size.map(|v| v as u32);
            let [old_w, old_h] = slot.as_ref().map_or([0, 0], |target| target.size);
            if w > old_w || h > old_h {
                *slot = Some(Target::new(
                    device,
                    w.max(old_w),
                    h.max(old_h),
                    DXGI_FORMAT_R16G16B16A16_FLOAT,
                )?);
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn resources(&self) -> Result<Vec<windows::core::IUnknown>> {
        use windows::core::Interface;

        self.intermediate
            .iter()
            .flatten()
            .chain([&self.final_image])
            .map(|target| {
                // SAFETY: Each view keeps its underlying texture alive.
                Ok(unsafe { target.input.GetResource()? }.cast()?)
            })
            .collect()
    }
}

// Both views keep their single-mip texture alive.
struct Target {
    size: [u32; 2],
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
            size: [width, height],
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
                intermediate: [None, None],
                final_image: Target::new(
                    device,
                    scratch.width,
                    scratch.height,
                    RENDER_TARGET_FORMAT,
                )?,
            }),
        };
        let pipeline = match &mut self.pipelines.blur_pipeline {
            Some(pipeline) => pipeline,
            None => self.pipelines.blur_pipeline.insert(PipelineState::new(
                device,
                "blur_pipeline",
                ShaderModule::GlassBlur,
                MAX_PASSES,
                create_opaque_blend_state(device)?,
            )?),
        };
        let batch = self
            .globals
            .batch_params_buffer
            .as_ref()
            .context("batch params buffer missing")?;
        let mut buffer = [Instance::default(); MAX_PASSES];
        let passes = blur_passes(copy.origin, copy.size, blur, &mut buffer);
        targets.prepare(device, passes)?;
        pipeline.update_buffer(device, context, passes)?;

        // The cached viewport omits this batch's fixed quad depth.
        let mut saved = D3D11_VIEWPORT::default();
        let mut count = 1;
        // SAFETY: The count describes exactly one writable viewport.
        unsafe { context.RSGetViewports(&mut count, Some(&mut saved)) };
        ensure!(count == 1, "expected one backdrop viewport");
        // SAFETY: The slices cover one slot each. Detach inputs before writing.
        unsafe {
            context.VSSetShaderResources(0, Some(&[None]));
            context.PSSetShaderResources(0, Some(&[None]));
        }
        let mut input = &copy.view;
        let result = passes
            .iter()
            .enumerate()
            .try_for_each(|(index, pass)| -> Result<()> {
                let target = if index + 1 == passes.len() {
                    &targets.final_image
                } else {
                    targets.intermediate[index % 2]
                        .as_ref()
                        .context("missing blur target")?
                };
                let viewport = D3D11_VIEWPORT {
                    Width: pass.output_size[0] as f32,
                    Height: pass.output_size[1] as f32,
                    MaxDepth: 1.,
                    ..Default::default()
                };
                // SAFETY: These are distinct textures on this device. Replacing
                // the RTV releases the previous output before binding it as input.
                unsafe {
                    context.OMSetRenderTargets(Some(&[Some(target.output.clone())]), None);
                    context.RSSetViewports(Some(&[viewport]));
                }
                // The helper clears VS and PS slot 0 before the next target change.
                let result = pipeline.draw_range_with_texture(
                    context,
                    &[Some(input.clone())],
                    batch,
                    &[None],
                    index as u32,
                    1,
                );
                #[cfg(any(test, feature = "bench-support"))]
                if result.is_ok() {
                    // Halving and bilinear expansion each load a 2 × 2 block.
                    let reads = match pass.operation {
                        HALVE | EXPAND => 4,
                        _ => 1 + 2 * pass.radius as u64,
                    };
                    super::counts::blur(&viewport, reads);
                }
                input = &target.input;
                result
            });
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
            view: targets.final_image.input.clone(),
            ..copy
        })
    }
}

#[test]
fn blur_pass_instances() {
    // Independent values from the phase A review, in device pixels.
    for (strength, halves, radius, variance) in [
        (7.99, 0, 24, 63.8401),
        (8., 1, 10, 15.7708),
        (15.99, 1, 22, 63.6909),
        (16., 2, 10, 15.7552),
        (20.5, 2, 13, 26.0208),
        (31.99, 2, 22, 63.7152),
        (32., 3, 10, 15.7513),
        (40., 3, 13, 24.7513),
        (64., 4, 10, 15.7503),
    ] {
        let mut buffer = [Instance::default(); MAX_PASSES];
        let passes = blur_passes([10, 27], [83, 91], ScaledPixels(strength), &mut buffer);
        assert_eq!(
            passes.iter().filter(|p| p.operation == HALVE).count(),
            halves,
            "σ {strength}"
        );
        for (i, axis) in [[1, 0], [0, 1]].into_iter().enumerate() {
            let pass = &passes[halves + i];
            assert_eq!(pass.axis, axis);
            assert_eq!(pass.radius, radius, "σ {strength}");
            let actual = pass.sigma * pass.sigma;
            assert!(
                (actual - variance).abs() <= 0.001,
                "σ {strength}: variance {actual}"
            );
        }
    }
}

#[test]
fn first_halving_origin() {
    // At σ 40 both copies start in the cell at (8,24). 14 more cells
    // of padding on the left and top put the first block at (-104,-88).
    for (origin, offset) in [([10, 27], [-114, -115]), ([15, 28], [-119, -116])] {
        let mut buffer = [Instance::default(); MAX_PASSES];
        let passes = blur_passes(origin, [83, 91], ScaledPixels(40.), &mut buffer);
        assert_eq!(passes[0].offset, offset);
    }
}

#[test]
fn small_texture_lifetime() -> Result<()> {
    use super::tests::{offscreen_renderer, scene, scratch};
    use crate::directx_devices::DirectXDevices;
    use gpui::{DevicePixels, size};

    let mut renderer = offscreen_renderer()?;
    renderer.try_resize(size(DevicePixels(192), DevicePixels(160)))?;
    let frame = |width, strength| {
        let mut frame = scene(Some((width, 16.)));
        let pane = &mut frame.backdrops[0];
        pane.blur = ScaledPixels(strength);
        pane.copy.reach = ScaledPixels(4.) + blur_reach(pane.blur);
        frame
    };
    let textures = |renderer: &D3D11Renderer| -> Result<_> {
        let scratch = scratch(renderer).unwrap();
        let targets = scratch.blur.as_ref().unwrap().resources()?;
        assert_eq!(targets.len(), 3);
        Ok((scratch.texture.clone(), targets))
    };
    let black = [0., 0., 0., 1.];
    let original = frame(24., 20.5);
    renderer.render(&original, black)?;
    let expected = renderer.read_render_target()?;
    assert!((1..255).contains(&expected[(20, 12)][0]));
    let first = textures(&renderer)?;
    renderer.render(&original, black)?;
    assert_eq!(textures(&renderer)?, first);
    renderer.render(&frame(12., 20.5), black)?;
    assert_eq!(textures(&renderer)?, first);
    renderer.render(&frame(32., 20.5), black)?;
    let grown = textures(&renderer)?;
    assert_ne!(grown.0, first.0);
    assert!(grown.1.iter().all(|t| !first.1.contains(t)));
    drop((first, grown));

    renderer.render(&scene(None), black)?;
    assert!(scratch(&renderer).is_none());
    renderer.render(&original, black)?;
    textures(&renderer)?;
    renderer.try_resize(size(DevicePixels(180), DevicePixels(150)))?;
    assert!(scratch(&renderer).is_none());
    renderer.try_resize(size(DevicePixels(192), DevicePixels(160)))?;
    renderer.render(&original, black)?;
    textures(&renderer)?;
    renderer.handle_device_lost(&DirectXDevices::new()?)?;
    assert!(scratch(&renderer).is_none());
    renderer.mark_drawable();
    renderer.render(&original, black)?;
    textures(&renderer)?;
    assert_eq!(renderer.read_render_target()?, expected);
    Ok(())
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
        if let Some(targets) = &scratch(&renderer).unwrap().blur {
            assert_eq!(targets.resources()?.len(), 2);
        }
    }
    Ok(())
}
