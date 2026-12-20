//! Shared GPU renderer configuration, output frame, texture upload, and blit bind-group helpers.

use vstrem_domain::{ShaderDebugView, StudioRoute};
use wgpu::util::DeviceExt;

use crate::vrm::VrmTexture;

/// Per-pass visual options separating `LiveTarget` from `StagedTarget` diagnostics & turntable.
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderPassOptions {
    /// Diagnostic `MToon` view (`FullRender` for `LiveTarget`; `IsolateRim`/`IsolateShadow` for `Staged`).
    pub debug_view: ShaderDebugView,
    /// Additional turntable presentation yaw in radians (`screen-02` `StagedTarget` only).
    pub turntable_yaw_rad: f32,
    /// Selects the independent `StagedTarget` `SpringBoneSolver` instead of the `LiveTarget` solver.
    pub use_staged_springs: bool,
    /// Active Studio route for `StagedTarget`-exclusive `GizmoPass` (`None` on `LiveTarget`!).
    pub gizmo_route: Option<StudioRoute>,
}

/// Creates an initialized `wgpu::Buffer` from a raw byte slice.
#[must_use]
pub fn create_init_buf(
    device: &wgpu::Device,
    label: &str,
    contents: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents,
        usage,
    })
}

/// Offscreen renderer resolution configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderConfig {
    /// Output width in pixels.
    pub width: u32,
    /// Output height in pixels.
    pub height: u32,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
        }
    }
}

/// Premultiplied `Rgba8UnormSrgb` frame read back from the GPU offscreen render target.
#[derive(Debug, Clone)]
pub struct RenderedFrame {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Tightly packed premultiplied RGBA8 pixel buffer (`width * height * 4` bytes).
    pub rgba: Vec<u8>,
}

/// Creates a linear `wgpu::Sampler` with the requested UV address wrap mode.
#[must_use]
pub fn create_linear_sampler(
    device: &wgpu::Device,
    label: &str,
    address_mode: wgpu::AddressMode,
) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some(label),
        address_mode_u: address_mode,
        address_mode_v: address_mode,
        address_mode_w: address_mode,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..wgpu::SamplerDescriptor::default()
    })
}

/// Builds a single-uniform bind group for the particle pipeline.
#[must_use]
pub fn create_particle_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    scene_buf: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("particle_bg"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: scene_buf.as_entire_binding(),
        }],
    })
}

/// Builds a preview blit bind group sampling `color_view` with `sampler`.
#[must_use]
pub fn create_blit_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    color_view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("preview_blit_bg"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(color_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

struct TexUploadData<'a> {
    width: u32,
    height: u32,
    data: &'a [u8],
}

/// Parameters for creating a 2D `wgpu::Texture`.
pub struct Texture2dSpec<'a> {
    /// Debug label for the texture.
    pub label: &'a str,
    /// Texture width in pixels.
    pub width: u32,
    /// Texture height in pixels.
    pub height: u32,
    /// Pixel format.
    pub format: wgpu::TextureFormat,
    /// Usage flags.
    pub usage: wgpu::TextureUsages,
}

/// Creates a single-mip 2D `wgpu::Texture` from [`Texture2dSpec`].
#[must_use]
pub fn create_2d_texture(device: &wgpu::Device, spec: &Texture2dSpec<'_>) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(spec.label),
        size: wgpu::Extent3d {
            width: spec.width.max(1),
            height: spec.height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: spec.format,
        usage: spec.usage,
        view_formats: &[],
    })
}

/// Uploads an optional [`VrmTexture`] (`RGBA8`) to a `wgpu::TextureView` with a 1x1 fallback color.
#[must_use]
pub fn upload_rgba_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    tex: Option<&VrmTexture>,
    fallback: [u8; 4],
) -> wgpu::TextureView {
    let src = resolve_tex_upload(tex, &fallback);
    let gpu_tex = create_2d_texture(
        device,
        &Texture2dSpec {
            label: "vrm_base_tex",
            width: src.width,
            height: src.height,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        },
    );
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &gpu_tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        src.data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(src.width * 4),
            rows_per_image: Some(src.height),
        },
        wgpu::Extent3d {
            width: src.width,
            height: src.height,
            depth_or_array_layers: 1,
        },
    );
    gpu_tex.create_view(&wgpu::TextureViewDescriptor::default())
}

fn resolve_tex_upload<'a>(tex: Option<&'a VrmTexture>, fallback: &'a [u8; 4]) -> TexUploadData<'a> {
    tex.map_or(
        TexUploadData {
            width: 1,
            height: 1,
            data: fallback.as_slice(),
        },
        |t| TexUploadData {
            width: t.width.max(1),
            height: t.height.max(1),
            data: t.rgba.as_slice(),
        },
    )
}

/// Flattens per-target morph position deltas into a non-empty `vec4<f32>` GPU storage array.
#[must_use]
pub fn flatten_morph_deltas(targets: &[Vec<[f32; 3]>]) -> Vec<[f32; 4]> {
    let mut flat = Vec::new();
    for target in targets {
        for d in target {
            flat.push([d[0], d[1], d[2], 0.0]);
        }
    }
    if flat.is_empty() {
        flat.push([0.0; 4]);
    }
    flat
}

#[cfg(test)]
mod tests {
    use super::RenderConfig;

    #[test]
    fn default_render_config_is_720p() {
        let cfg = RenderConfig::default();
        assert_eq!(cfg.width, 1280);
        assert_eq!(cfg.height, 720);
    }
}
