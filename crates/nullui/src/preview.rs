//! Renders screens to PNG files without a window.

use std::path::{Path, PathBuf};

use nullui_core::Environment;
use nullui_render::Renderer;
use nullui_text::TextEngine;
use nullui_view::{Host, View};

use crate::{Error, settle, standard_screens};

/// Writes the current screen of `host`, as it looks in `environment`, to `path`.
///
/// # Errors
/// Returns an error without a GPU adapter or if the file cannot be written.
pub fn preview<S: View>(
    host: &mut Host<S>,
    environment: &Environment,
    path: impl AsRef<Path>,
) -> Result<(), Error> {
    let mut text = TextEngine::new();
    let scene = settle(host, environment, &mut text);
    let scale = environment.scale.max(1.0);
    let width = (environment.size.width * scale).round() as u32;
    let height = (environment.size.height * scale).round() as u32;

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    Renderer::new(&device, format).render(
        &device,
        &queue,
        &mut text,
        &scene,
        scale,
        (width, height),
        &target.create_view(&Default::default()),
    );
    let stride = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(stride) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        target.size(),
    );
    queue.submit([encoder.finish()]);
    let (sender, receiver) = std::sync::mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |result| {
        // The receiver outlives the poll below.
        let _ = sender.send(result);
    });
    device.poll(wgpu::PollType::wait_indefinitely())?;
    receiver.recv()??;
    let padded = buffer.get_mapped_range(..)?;
    let pixels: Vec<u8> = padded
        .chunks(stride as usize)
        .flat_map(|row| &row[..width as usize * 4])
        .copied()
        .collect();
    std::fs::write(path, crate::png::encode(width, height, &pixels))?;
    Ok(())
}

/// Writes phone and desktop previews, light and dark, into `directory` and
/// returns their paths.
///
/// # Errors
/// As [`preview`].
pub fn previews<S: View>(
    host: &mut Host<S>,
    directory: impl AsRef<Path>,
) -> Result<Vec<PathBuf>, Error> {
    std::fs::create_dir_all(&directory)?;
    standard_screens()
        .iter()
        .map(|(name, environment)| {
            let path = directory.as_ref().join(format!("{name}.png"));
            preview(host, environment, &path)?;
            Ok(path)
        })
        .collect()
}
