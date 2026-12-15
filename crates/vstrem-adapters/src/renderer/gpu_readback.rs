//! GPU adapter selection, offscreen render targets, and `Rgba8UnormSrgb` staging readback.

use super::gpu_types::RenderedFrame;
use crate::error::AdapterError;

/// Offscreen `Rgba8UnormSrgb` color target + `Depth32Float` depth buffer.
pub struct OffscreenTargets {
    /// Color render target texture (supports `COPY_SRC` for readback and `TEXTURE_BINDING` for blit).
    pub color_tex: wgpu::Texture,
    /// Color texture view.
    pub color_view: wgpu::TextureView,
    /// Depth texture view.
    pub depth_view: wgpu::TextureView,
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

/// Creates the offscreen `Rgba8UnormSrgb` color texture and `Depth32Float` depth buffer.
#[must_use]
pub fn create_offscreen_targets(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> OffscreenTargets {
    let w = width.max(1);
    let h = height.max(1);
    let size = wgpu::Extent3d {
        width: w,
        height: h,
        depth_or_array_layers: 1,
    };
    let color_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("vstrem_offscreen_color"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("vstrem_offscreen_depth"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    OffscreenTargets {
        color_view: color_tex.create_view(&wgpu::TextureViewDescriptor::default()),
        depth_view: depth_tex.create_view(&wgpu::TextureViewDescriptor::default()),
        color_tex,
        width: w,
        height: h,
    }
}

/// Requests the best available `wgpu::Adapter` (hardware first, then software fallback).
///
/// # Errors
///
/// Returns [`AdapterError::GpuInit`] if neither hardware nor software adapter is available.
pub async fn request_best_adapter(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, AdapterError> {
    let hw = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        })
        .await;
    if let Ok(adapter) = hw {
        return Ok(adapter);
    }
    instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface,
            force_fallback_adapter: true,
            apply_limit_buckets: false,
        })
        .await
        .map_err(|e| AdapterError::GpuInit(format!("no hardware or fallback adapter: {e}")))
}

struct StagingTarget<'a> {
    buffer: &'a wgpu::Buffer,
    layout: CopyLayout,
}

/// Copies the offscreen `Rgba8UnormSrgb` color texture into a tightly packed CPU RGBA8 buffer.
///
/// # Errors
///
/// Returns [`AdapterError::GpuRender`] if GPU buffer mapping or polling fails.
pub fn readback_offscreen_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    targets: &OffscreenTargets,
) -> Result<RenderedFrame, AdapterError> {
    let layout = compute_copy_layout(targets.width, targets.height);
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("vstrem_readback"),
        size: u64::from(layout.padded_bpr) * u64::from(layout.height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let dst = StagingTarget {
        buffer: &staging,
        layout,
    };
    submit_texture_copy(device, queue, targets, &dst);
    map_staging_rows(device, &dst)
}

const fn compute_copy_layout(width: u32, height: u32) -> CopyLayout {
    let unpadded = width * 4;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    CopyLayout {
        width,
        height,
        unpadded_bpr: unpadded,
        padded_bpr: unpadded.div_ceil(align) * align,
    }
}

fn submit_texture_copy(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    targets: &OffscreenTargets,
    dst: &StagingTarget<'_>,
) {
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
            buffer: dst.buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(dst.layout.padded_bpr),
                rows_per_image: Some(dst.layout.height),
            },
        },
        wgpu::Extent3d {
            width: dst.layout.width,
            height: dst.layout.height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
}

fn map_staging_rows(
    device: &wgpu::Device,
    dst: &StagingTarget<'_>,
) -> Result<RenderedFrame, AdapterError> {
    let slice = dst.buffer.slice(..);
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
    let row_bytes = usize::try_from(dst.layout.unpadded_bpr).unwrap_or(0);
    let stride = usize::try_from(dst.layout.padded_bpr).unwrap_or(0);
    let rows = usize::try_from(dst.layout.height).unwrap_or(0);
    let mut rgba = Vec::with_capacity(row_bytes * rows);
    for row in 0..rows {
        let start = row * stride;
        rgba.extend_from_slice(&mapped[start..start + row_bytes]);
    }
    drop(mapped);
    dst.buffer.unmap();
    Ok(RenderedFrame {
        width: dst.layout.width,
        height: dst.layout.height,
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
