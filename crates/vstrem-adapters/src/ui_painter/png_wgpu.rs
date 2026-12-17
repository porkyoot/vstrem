//! Offscreen `wgpu` resource helpers for [`super::png_snapshot::HeadlessUiRenderer`].

use egui_wgpu::wgpu::{
    self, Buffer, BufferDescriptor, BufferUsages, CommandEncoder, Device, DeviceDescriptor,
    Extent3d, Instance, InstanceDescriptor, Queue, RequestAdapterOptions, TexelCopyBufferInfo,
    TexelCopyBufferLayout, Texture, TextureDescriptor, TextureDimension, TextureFormat,
    TextureUsages,
};

pub const SNAPSHOT_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;
pub const BYTES_PER_PIXEL: u32 = 4;
const ROW_ALIGN: u32 = 256;

/// Offscreen render target configuration for [`super::png_snapshot::HeadlessUiRenderer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapshotConfig {
    /// Output image width in pixels.
    pub width: u32,
    /// Output image height in pixels.
    pub height: u32,
    /// Linear RGBA clear color.
    pub clear_rgba: [f64; 4],
}

pub struct OffscreenTarget {
    pub texture: Texture,
    pub readback: Buffer,
    pub padded_row: u32,
}

const fn aligned_bytes_per_row(width: u32) -> u32 {
    width
        .saturating_mul(BYTES_PER_PIXEL)
        .div_ceil(ROW_ALIGN)
        .saturating_mul(ROW_ALIGN)
}

pub async fn request_headless_device() -> Result<(Device, Queue), String> {
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let primary = RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..RequestAdapterOptions::default()
    };
    let adapter = match instance.request_adapter(&primary).await {
        Ok(a) => a,
        Err(_) => instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                force_fallback_adapter: true,
                ..RequestAdapterOptions::default()
            })
            .await
            .map_err(|e| format!("headless wgpu adapter: {e}"))?,
    };
    adapter
        .request_device(&DeviceDescriptor::default())
        .await
        .map_err(|e| format!("headless wgpu device: {e}"))
}

pub fn create_offscreen_target(device: &Device, cfg: SnapshotConfig) -> OffscreenTarget {
    let texture = device.create_texture(&TextureDescriptor {
        label: Some("storybook_snapshot_tex"),
        size: Extent3d {
            width: cfg.width,
            height: cfg.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: SNAPSHOT_FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let padded_row = aligned_bytes_per_row(cfg.width);
    let readback = device.create_buffer(&BufferDescriptor {
        label: Some("storybook_snapshot_readback"),
        size: u64::from(padded_row) * u64::from(cfg.height),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    OffscreenTarget {
        texture,
        readback,
        padded_row,
    }
}

pub fn copy_target_to_readback(
    enc: &mut CommandEncoder,
    target: &OffscreenTarget,
    cfg: SnapshotConfig,
) {
    enc.copy_texture_to_buffer(
        target.texture.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &target.readback,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(target.padded_row),
                rows_per_image: Some(cfg.height),
            },
        },
        Extent3d {
            width: cfg.width,
            height: cfg.height,
            depth_or_array_layers: 1,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::aligned_bytes_per_row;

    #[test]
    fn aligns_rows_to_256_bytes() {
        assert_eq!(aligned_bytes_per_row(1), 256);
        assert_eq!(aligned_bytes_per_row(64), 256);
        assert_eq!(aligned_bytes_per_row(65), 512);
        assert_eq!(aligned_bytes_per_row(1280), 5120);
    }
}
