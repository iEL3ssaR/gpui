use anyhow::{Context, Result, ensure};
use gpui::{
    Backdrop, BackdropCopy, BackdropDrawing, Bounds, ContentMask, DevicePixels, Quad, ScaledPixels,
    Scene, point, size,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, D3D11_CREATE_DEVICE_DEBUG, D3D11_MESSAGE,
    D3D11_MESSAGE_SEVERITY_CORRUPTION, D3D11_MESSAGE_SEVERITY_ERROR,
    D3D11_MESSAGE_SEVERITY_WARNING, ID3D11DeviceContext, ID3D11InfoQueue, ID3D11ShaderResourceView,
};
use windows::core::{IUnknown, Interface};

use super::D3D11Renderer;
use crate::{FontRenderingParams, directx_devices::DirectXDevices};

const BLACK: [f32; 4] = [0., 0., 0., 1.];

fn setup() -> Result<(DirectXDevices, D3D11Renderer, Scene)> {
    let devices = DirectXDevices::new()?;
    let mut renderer = D3D11Renderer::new_offscreen(
        &devices,
        FontRenderingParams {
            gamma_ratios: gpui::get_gamma_correction_ratios(1.8),
            grayscale_enhanced_contrast: 1.,
            subpixel_enhanced_contrast: 0.5,
            is_bgr: false,
        },
    )?;
    renderer.try_resize(size(DevicePixels(64), DevicePixels(48)))?;

    let rect = |x, y, w, h| {
        Bounds::new(
            point(ScaledPixels(x), ScaledPixels(y)),
            size(ScaledPixels(w), ScaledPixels(h)),
        )
    };
    let bounds = rect(0., 0., 64., 48.);
    let mut scene = Scene::default();
    scene.insert_primitive(Quad {
        bounds,
        content_mask: ContentMask { bounds },
        background: gpui::red().into(),
        ..Default::default()
    });
    // The second copy fits the first allocation, but its source extends
    // four pixels past the right and bottom edges before clipping.
    for bounds in [
        rect(8., 8., 24., 16.),
        rect(48., 36., 16., 12.),
        // Three overlapping panes reuse that allocation across batches.
        rect(8., 33., 14., 10.),
        rect(14., 33., 14., 10.),
        rect(20., 33., 14., 10.),
    ] {
        scene.insert_primitive(Backdrop {
            order: 0,
            copy: BackdropCopy {
                bounds,
                content_mask: ContentMask { bounds },
                reach: ScaledPixels(4.),
            },
            blur: ScaledPixels(0.),
            drawing: BackdropDrawing {
                offset: point(ScaledPixels(-4.), ScaledPixels(-4.)),
            },
        });
    }
    scene.finish();
    Ok((devices, renderer, scene))
}

#[test]
fn backdrop_shader_inputs() -> Result<()> {
    type GetViews =
        unsafe fn(&ID3D11DeviceContext, u32, Option<&mut [Option<ID3D11ShaderResourceView>]>);
    let stages: [(&str, GetViews); 6] = [
        ("VS", ID3D11DeviceContext::VSGetShaderResources),
        ("PS", ID3D11DeviceContext::PSGetShaderResources),
        ("GS", ID3D11DeviceContext::GSGetShaderResources),
        ("HS", ID3D11DeviceContext::HSGetShaderResources),
        ("DS", ID3D11DeviceContext::DSGetShaderResources),
        ("CS", ID3D11DeviceContext::CSGetShaderResources),
    ];
    let (devices, mut renderer, scene) = setup()?;
    for frame in 0..2 {
        renderer.render(&scene, BLACK)?;
        let scratch = renderer
            .resources
            .as_ref()
            .and_then(|resources| resources.backdrop_scratch.as_ref())
            .context("no backdrop copy was allocated")?;
        let copy: IUnknown = scratch.texture.cast()?;
        for (stage, get_views) in stages {
            let mut views = [const { None }; D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as usize];
            // SAFETY: The array covers all slots starting at zero. Each returned
            // reference is owned by the array and released at the end of this iteration.
            unsafe { get_views(&devices.device_context, 0, Some(&mut views)) };
            for (slot, view) in views.iter().enumerate() {
                let Some(view) = view else { continue };
                // SAFETY: The view keeps its underlying resource alive.
                let resource: IUnknown = unsafe { view.GetResource()? }.cast()?;
                ensure!(
                    resource != copy,
                    "frame {frame}, {stage} slot {slot} still holds the copy"
                );
            }
            if matches!(stage, "VS" | "PS") {
                ensure!(
                    views[0].is_none(),
                    "frame {frame}, {stage} slot 0 still bound"
                );
            }
        }
        renderer.check_device()?;
    }
    Ok(())
}

#[test]
fn backdrop_debug_layer() -> Result<()> {
    let (devices, mut renderer, scene) = setup()?;
    // SAFETY: The renderer and its device are alive throughout both frames.
    let flags = unsafe { devices.device.GetCreationFlags() };
    if flags & D3D11_CREATE_DEVICE_DEBUG.0 == 0 {
        eprintln!("D3D11 debug layer unavailable, cannot check messages");
        ensure!(
            std::env::var_os("CI").is_some(),
            "D3D11 debug layer required outside CI"
        );
        return Ok(());
    }

    let queue: ID3D11InfoQueue = devices.device.cast()?;
    println!("D3D11 debug layer active");
    // SAFETY: This test owns the device and queue. Discard only setup messages.
    unsafe { queue.ClearStoredMessages() };
    for frame in 0..2 {
        let rendered = renderer.render(&scene, BLACK);
        renderer.flush();
        // WARP can lose the device on an invalid copy. Print the cause first.
        let warnings = report_messages(&queue, frame)?;
        rendered?;
        renderer.check_device()?;
        ensure!(
            warnings == 0,
            "frame {frame}: {warnings} D3D11 warnings or errors"
        );
    }
    Ok(())
}

fn report_messages(queue: &ID3D11InfoQueue, frame: usize) -> Result<usize> {
    // SAFETY: No other thread reads or clears this device's queue.
    let count = unsafe { queue.GetNumStoredMessagesAllowedByRetrievalFilter() };
    println!("frame {frame}: {count} D3D11 messages");
    let mut warnings = 0;
    for index in 0..count {
        let mut bytes = 0;
        // SAFETY: A null message requests the required buffer size for this index.
        unsafe { queue.GetMessage(index, None, &mut bytes)? };
        ensure!(bytes >= size_of::<D3D11_MESSAGE>(), "short D3D11 message");
        let mut buffer = vec![D3D11_MESSAGE::default(); bytes.div_ceil(size_of::<D3D11_MESSAGE>())];
        // SAFETY: The buffer is aligned and has space for both the header and description.
        unsafe { queue.GetMessage(index, Some(buffer.as_mut_ptr()), &mut bytes)? };
        let message = &buffer[0];
        if matches!(
            message.Severity,
            D3D11_MESSAGE_SEVERITY_WARNING
                | D3D11_MESSAGE_SEVERITY_ERROR
                | D3D11_MESSAGE_SEVERITY_CORRUPTION
        ) {
            warnings += 1;
            let description = if message.pDescription.is_null() {
                "<no description>".into()
            } else {
                // SAFETY: GetMessage returned this many description bytes within
                // the buffer, which remains alive until the message is printed.
                let text = unsafe {
                    std::slice::from_raw_parts(message.pDescription, message.DescriptionByteLength)
                };
                String::from_utf8_lossy(text)
            };
            eprintln!(
                "frame {frame}: {:?} ID {}: {}",
                message.Severity,
                message.ID.0,
                description.trim_end_matches('\0')
            );
        }
    }
    // SAFETY: All messages for this frame have been read.
    unsafe { queue.ClearStoredMessages() };
    Ok(warnings)
}
