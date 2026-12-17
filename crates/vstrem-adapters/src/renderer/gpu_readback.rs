//! Offscreen render targets and pre-allocated `Rgba8UnormSrgb` staging readback.

use super::gpu_types::{RenderedFrame, Texture2dSpec, create_2d_texture};
use crate::error::AdapterError;

/// Offscreen `Rgba8UnormSrgb` color target, `Depth32Float` depth buffer, and pre-allocated staging buffer.
pub struct OffscreenTargets {
    /// Color render target texture (supports `COPY_SRC` for readback and `TEXTURE_BINDING` for blit).
    pub color_tex: wgpu::Texture,
    /// Color texture view.
    pub color_view: wgpu::TextureView,
    /// Depth texture view.
    pub depth_view: wgpu::TextureView,
    /// Pre-allocated CPU readback staging buffer reused across frames.
    pub staging: wgpu::Buffer,
    copy_layout: CopyLayout,
    /// Target width in pixels.
    pub width: u32,
    /// Target height in pixels.
    pub height: u32,
}

#[derive(Clone, Copy)]
struct CopyLayout {
    width: u32,
    height: u32,
    unpadded_bpr: u32,
    padded_bpr: u32,
}

/// Computes `wgpu::COPY_BYTES_PER_ROW_ALIGNMENT`-aligned bytes per row for an `RGBA8` image of `width`.
#[must_use]
pub const fn aligned_rgba_bytes_per_row(width: u32) -> u32 {
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    width
        .saturating_mul(4)
        .div_ceil(align)
        .saturating_mul(align)
}

/// Creates the offscreen `Rgba8UnormSrgb` color texture, `Depth32Float` depth buffer, and staging buffer.
#[must_use]
pub fn create_offscreen_targets(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> OffscreenTargets {
    let w = width.max(1);
    let h = height.max(1);
    let color_tex = create_2d_texture(
        device,
        &Texture2dSpec {
            label: "vstrem_offscreen_color",
            width: w,
            height: h,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::TEXTURE_BINDING,
        },
    );
    let depth_tex = create_2d_texture(
        device,
        &Texture2dSpec {
            label: "vstrem_offscreen_depth",
            width: w,
            height: h,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        },
    );
    let copy_layout = compute_copy_layout(w, h);
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("vstrem_readback"),
        size: u64::from(copy_layout.padded_bpr) * u64::from(copy_layout.height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    OffscreenTargets {
        color_view: color_tex.create_view(&wgpu::TextureViewDescriptor::default()),
        depth_view: depth_tex.create_view(&wgpu::TextureViewDescriptor::default()),
        color_tex,
        staging,
        copy_layout,
        width: w,
        height: h,
    }
}

/// Copies the offscreen `Rgba8UnormSrgb` color texture into a tightly packed CPU RGBA8 buffer
/// using the pre-allocated staging buffer in `targets`.
///
/// # Errors
///
/// Returns [`AdapterError::GpuRender`] if GPU buffer mapping or polling fails.
pub fn readback_offscreen_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    targets: &OffscreenTargets,
) -> Result<RenderedFrame, AdapterError> {
    submit_texture_copy(device, queue, targets);
    map_staging_rows(device, &targets.staging, targets.copy_layout)
}

const fn compute_copy_layout(width: u32, height: u32) -> CopyLayout {
    CopyLayout {
        width,
        height,
        unpadded_bpr: width.saturating_mul(4),
        padded_bpr: aligned_rgba_bytes_per_row(width),
    }
}

fn submit_texture_copy(device: &wgpu::Device, queue: &wgpu::Queue, targets: &OffscreenTargets) {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("vstrem_copy_enc"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &targets.color_tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &targets.staging,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(targets.copy_layout.padded_bpr),
                rows_per_image: Some(targets.copy_layout.height),
            },
        },
        wgpu::Extent3d {
            width: targets.copy_layout.width,
            height: targets.copy_layout.height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
}

fn map_staging_rows(
    device: &wgpu::Device,
    buffer: &wgpu::Buffer,
    layout: CopyLayout,
) -> Result<RenderedFrame, AdapterError> {
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        if let Err(err) = tx.send(res) {
            tracing::warn!(error = %err, "readback_callback_channel_closed");
        }
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|e| AdapterError::GpuRender(format!("device poll: {e}")))?;
    rx.recv()
        .map_err(|e| AdapterError::GpuRender(format!("readback channel: {e}")))?
        .map_err(|e| AdapterError::GpuRender(format!("map_async: {e}")))?;

    let mapped = slice
        .get_mapped_range()
        .map_err(|e| AdapterError::GpuRender(format!("get_mapped_range: {e}")))?;
    let row_bytes = usize::try_from(layout.unpadded_bpr).unwrap_or(0);
    let stride = usize::try_from(layout.padded_bpr).unwrap_or(0);
    let rows = usize::try_from(layout.height).unwrap_or(0);
    let mut rgba = Vec::with_capacity(row_bytes * rows);
    for row in 0..rows {
        let start = row * stride;
        rgba.extend_from_slice(&mapped[start..start + row_bytes]);
    }
    drop(mapped);
    buffer.unmap();
    Ok(RenderedFrame {
        width: layout.width,
        height: layout.height,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::compute_copy_layout;
    use crate::renderer::gpu_types::RenderConfig;

    #[test]
    fn aligns_bytes_per_row_and_defaults_to_720p() {
        let layout = compute_copy_layout(10, 4);
        assert_eq!(layout.unpadded_bpr, 40);
        assert_eq!(layout.padded_bpr % wgpu::COPY_BYTES_PER_ROW_ALIGNMENT, 0);
        assert!(layout.padded_bpr >= layout.unpadded_bpr);
        let cfg = RenderConfig::default();
        assert_eq!(cfg.width, 1280);
        assert_eq!(cfg.height, 720);
    }
}
