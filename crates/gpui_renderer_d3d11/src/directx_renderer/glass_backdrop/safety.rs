use anyhow::{Context, Result, ensure};
use gpui::{
    Backdrop, BackdropCopy, BackdropDrawing, Bounds, ContentMask, DevicePixels, Quad, ScaledPixels,
    Scene, point, size,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, D3D11_CREATE_DEVICE_DEBUG, D3D11_MESSAGE,
    D3D11_MESSAGE_SEVERITY_CORRUPTION, D3D11_MESSAGE_SEVERITY_ERROR,
    D3D11_MESSAGE_SEVERITY_WARNING, D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT, D3D11_VIEWPORT,
    ID3D11DeviceContext, ID3D11InfoQueue, ID3D11ShaderResourceView,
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
    for (bounds, sigma) in [
        (rect(8., 8., 24., 16.), 1.),
        (rect(48., 36., 16., 12.), 0.),
        // Three overlapping panes reuse that allocation across batches.
        (rect(8., 33., 14., 10.), 1.),
        (rect(14., 33., 14., 10.), 0.),
        (rect(20., 33., 14., 10.), 1.),
        // Reuse the two float targets across different numbers of halvings.
        (rect(22., 30., 18., 12.), 40.),
        (rect(24., 32., 12., 10.), 20.5),
        (rect(26., 34., 10., 8.), 3.),
    ] {
        let blur = ScaledPixels(sigma);
        scene.insert_primitive(Backdrop {
            order: 0,
            copy: BackdropCopy {
                bounds,
                content_mask: ContentMask { bounds },
                reach: ScaledPixels(4.) + gpui::blur_reach(blur),
            },
            blur,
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
        let resources = renderer.resources.as_ref().context("missing resources")?;
        let scratch = resources
            .backdrop_scratch
            .as_ref()
            .context("no backdrop copy was allocated")?;
        let mut textures = scratch
            .blur
            .as_ref()
            .context("no blur targets")?
            .resources()?;
        assert_eq!(textures.len(), 3);
        textures.push(scratch.texture.cast::<IUnknown>()?);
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
                    !textures.contains(&resource),
                    "frame {frame}, {stage} slot {slot} still holds a backdrop texture"
                );
            }
            if matches!(stage, "VS" | "PS") {
                ensure!(
                    views[0].is_none(),
                    "frame {frame}, {stage} slot 0 still bound"
                );
            }
        }
        let mut targets = [const { None }; D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT as usize];
        let mut depth = None;
        let mut viewport = D3D11_VIEWPORT::default();
        let mut count = 1;
        // SAFETY: The slices and output pointers cover the requested slots.
        // The returned views own their references through the checks below.
        unsafe {
            devices
                .device_context
                .OMGetRenderTargets(Some(&mut targets), Some(&mut depth));
            devices
                .device_context
                .RSGetViewports(&mut count, Some(&mut viewport));
        }
        assert!(targets[0].is_some() && targets[1..].iter().all(Option::is_none));
        assert_eq!(targets[0], resources.render_target_view);
        assert!(depth.is_some());
        assert_eq!(depth, resources.depth_stencil_view);
        // The last pane follows the only quad, so its fixed depth is 1.
        assert_eq!(count, 1);
        assert_eq!(
            viewport,
            D3D11_VIEWPORT {
                Width: 64.,
                Height: 48.,
                MinDepth: 1.,
                MaxDepth: 1.,
                ..Default::default()
            }
        );
        renderer.check_device()?;
    }
    Ok(())
}

#[test]
fn backdrop_debug_layer() -> Result<()> {
    let (devices, mut renderer, scene) = setup()?;
    println!("Offscreen adapter: {}", renderer.gpu_specs()?.device_name);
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
        let messages = report_messages(&queue, frame)?;
        rendered?;
        renderer.check_device()?;
        ensure!(messages == 0, "frame {frame}: {messages} D3D11 messages");
    }
    Ok(())
}

fn report_messages(queue: &ID3D11InfoQueue, frame: usize) -> Result<u64> {
    // SAFETY: No other thread reads or clears this device's queue.
    let count = unsafe { queue.GetNumStoredMessagesAllowedByRetrievalFilter() };
    println!("frame {frame}: {count} D3D11 messages");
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
    Ok(count)
}

// Headless screenshots always clear to opaque black. Use the same offscreen
// target twice with a transparent clear so readback includes the real alpha.
fn translucent_red(width: f32, sigma: f32) -> Result<(image::RgbaImage, image::RgbaImage)> {
    let mut renderer = super::tests::offscreen_renderer()?;
    renderer.try_resize(size(DevicePixels(64), DevicePixels(48)))?;
    let bounds = |w| {
        Bounds::new(
            point(ScaledPixels(0.), ScaledPixels(0.)),
            size(ScaledPixels(w), ScaledPixels(48.)),
        )
    };
    let mut capture = |glass| -> Result<_> {
        let mut scene = Scene::default();
        let mask = ContentMask {
            bounds: bounds(64.),
        };
        scene.insert_primitive(Quad {
            bounds: bounds(width),
            content_mask: mask,
            background: gpui::rgba(0xff000080).into(),
            ..Default::default()
        });
        if glass {
            let blur = ScaledPixels(sigma);
            scene.insert_primitive(Backdrop {
                order: 0,
                copy: BackdropCopy {
                    bounds: mask.bounds,
                    content_mask: mask,
                    reach: gpui::blur_reach(blur),
                },
                blur,
                drawing: BackdropDrawing {
                    offset: Default::default(),
                },
            });
        }
        scene.finish();
        renderer.render(&scene, [0.; 4])?;
        renderer.read_render_target()
    };
    Ok((capture(false)?, capture(true)?))
}

#[test]
fn blur_translucent_flat() -> Result<()> {
    for sigma in [3., 20.5, 40.] {
        let (sharp, blurred) = translucent_red(64., sigma)?;
        let alpha = sharp[(0, 0)][3];
        assert!((1..255).contains(&alpha));
        assert!(sharp.pixels().all(|p| p.0 == [alpha, 0, 0, alpha]));
        let maximum = sharp
            .iter()
            .zip(blurred.iter())
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        println!("flat red σ {sigma}: alpha {alpha}, max RGBA difference {maximum}");
        assert_eq!(maximum, 0);
    }
    Ok(())
}

#[test]
fn blur_translucent_edge() -> Result<()> {
    let (sharp, blurred) = translucent_red(32., 3.)?;
    let alpha = sharp[(0, 0)][3];
    assert!((1..255).contains(&alpha));
    for (x, _, pixel) in sharp.enumerate_pixels() {
        let a = if x < 32 { alpha } else { 0 };
        assert_eq!(pixel.0, [a, 0, 0, a]);
    }
    let maximum = blurred.pixels().map(|p| p[0].abs_diff(p[3])).max().unwrap();
    println!("red edge: alpha {alpha}, max red/alpha difference {maximum}");
    assert_eq!(maximum, 0);
    for y in 0..blurred.height() {
        let mut previous = alpha;
        for x in 0..blurred.width() {
            let pixel = blurred[(x, y)];
            let a = pixel[3];
            assert_eq!(pixel.0, [a, 0, 0, a]);
            assert!(a <= previous, "alpha increased at {x},{y}");
            previous = a;
        }
        assert_eq!(blurred[(0, y)][3], alpha);
        assert_eq!(previous, 0);
        // The fall must cross the original edge in both directions.
        assert!((1..alpha).contains(&blurred[(31, y)][3]));
        assert!((1..alpha).contains(&blurred[(32, y)][3]));
    }
    Ok(())
}
