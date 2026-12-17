//! Rasterization and depth-write pipeline variant set for VRM `MToon` meshes.

use super::gpu_types::create_blit_bind_group;
use crate::vrm::{MToonMaterialParams, MaterialAlphaMode};

/// Blit pipeline, bind group layout, and primary offscreen bind group for `--preview-window`.
pub struct PreviewBlitResources {
    /// Blit bind group layout (reusable for secondary `PiP` overlays).
    pub layout: wgpu::BindGroupLayout,
    /// Fullscreen blit render pipeline targeting the window surface format.
    pub pipeline: wgpu::RenderPipeline,
    /// Primary bind group sampling the offscreen avatar color target.
    pub bind_group: wgpu::BindGroup,
    /// Linear clamp-to-edge sampler for preview blitting.
    pub sampler: wgpu::Sampler,
}

impl PreviewBlitResources {
    /// Creates a blit bind group sampling an arbitrary 2D texture view (e.g. face-cam `PiP`).
    #[must_use]
    pub fn bind_texture(&self, device: &wgpu::Device, view: &wgpu::TextureView) -> wgpu::BindGroup {
        create_blit_bind_group(device, &self.layout, view, &self.sampler)
    }
}

/// Render pipeline rasterization/depth variant for a VRM `MToon` mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshPipelineKind {
    /// Depth writes enabled + back-face culling (`doubleSided == false`).
    OpaqueCulled,
    /// Depth writes enabled + no face culling (`doubleSided == true`).
    OpaqueDoubleSided,
    /// Depth writes disabled + back-face culling (`BLEND` + `doubleSided == false`).
    BlendCulled,
    /// Depth writes disabled + no face culling (`BLEND` + `doubleSided == true`).
    BlendDoubleSided,
}

impl MeshPipelineKind {
    /// Selects the pipeline variant from a material's `alphaMode`, `transparentWithZWrite`,
    /// and `doubleSided` flags.
    #[must_use]
    pub const fn from_material(alpha_mode: MaterialAlphaMode, mtoon: &MToonMaterialParams) -> Self {
        let depth_write =
            !matches!(alpha_mode, MaterialAlphaMode::Blend) || mtoon.transparent_with_z_write;
        match (depth_write, mtoon.double_sided) {
            (true, false) => Self::OpaqueCulled,
            (true, true) => Self::OpaqueDoubleSided,
            (false, false) => Self::BlendCulled,
            (false, true) => Self::BlendDoubleSided,
        }
    }

    /// Returns whether this variant writes to the depth buffer.
    #[must_use]
    pub const fn depth_write(self) -> bool {
        matches!(self, Self::OpaqueCulled | Self::OpaqueDoubleSided)
    }

    /// Returns the `wgpu` face culling mode for this variant.
    #[must_use]
    pub const fn cull_mode(self) -> Option<wgpu::Face> {
        match self {
            Self::OpaqueCulled | Self::BlendCulled => Some(wgpu::Face::Back),
            Self::OpaqueDoubleSided | Self::BlendDoubleSided => None,
        }
    }
}

/// All 4 VRM `MToon` pipeline variants sharing a single bind group layout.
pub struct VrmPipelineSet {
    /// `OpaqueCulled` pipeline.
    pub opaque_culled: wgpu::RenderPipeline,
    /// `OpaqueDoubleSided` pipeline.
    pub opaque_double: wgpu::RenderPipeline,
    /// `BlendCulled` pipeline.
    pub blend_culled: wgpu::RenderPipeline,
    /// `BlendDoubleSided` pipeline.
    pub blend_double: wgpu::RenderPipeline,
}

impl VrmPipelineSet {
    /// Selects the pipeline matching `kind`.
    #[must_use]
    pub const fn for_kind(&self, kind: MeshPipelineKind) -> &wgpu::RenderPipeline {
        match kind {
            MeshPipelineKind::OpaqueCulled => &self.opaque_culled,
            MeshPipelineKind::OpaqueDoubleSided => &self.opaque_double,
            MeshPipelineKind::BlendCulled => &self.blend_culled,
            MeshPipelineKind::BlendDoubleSided => &self.blend_double,
        }
    }
}

/// Builds a `Depth32Float` stencil state with configurable depth write enable.
#[must_use]
pub const fn depth_stencil_state(write_enabled: bool) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: wgpu::TextureFormat::Depth32Float,
        depth_write_enabled: Some(write_enabled),
        depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil: wgpu::StencilState {
            front: wgpu::StencilFaceState::IGNORE,
            back: wgpu::StencilFaceState::IGNORE,
            read_mask: 0,
            write_mask: 0,
        },
        bias: wgpu::DepthBiasState {
            constant: 0,
            slope_scale: 0.0,
            clamp: 0.0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::MeshPipelineKind;
    use crate::vrm::{MToonMaterialParams, MaterialAlphaMode};

    #[test]
    fn maps_double_sided_and_blend_to_expected_cull_and_depth_modes() {
        let single = MToonMaterialParams::default();
        let kind =
            MeshPipelineKind::from_material(MaterialAlphaMode::Mask { cutoff: 0.5 }, &single);
        assert_eq!(kind, MeshPipelineKind::OpaqueCulled);
        assert_eq!(kind.cull_mode(), Some(wgpu::Face::Back));
        assert!(kind.depth_write());

        let wings = MToonMaterialParams {
            double_sided: true,
            ..MToonMaterialParams::default()
        };
        let blend = MeshPipelineKind::from_material(MaterialAlphaMode::Blend, &wings);
        assert_eq!(blend, MeshPipelineKind::BlendDoubleSided);
        assert_eq!(blend.cull_mode(), None);
        assert!(!blend.depth_write());
    }
}
