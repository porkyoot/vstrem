//! Leaf material & UV/color expression bind types for VRM 0.x / 1.0 assets.

/// 2D texture coordinate transform (`KHR_texture_transform` / VRM `textureTransformBinds`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvTransform {
    /// UV translation offset `[u, v]`.
    pub offset: [f32; 2],
    /// UV scale `[u, v]`.
    pub scale: [f32; 2],
    /// Counter-clockwise rotation in radians around `(0, 0)`.
    pub rotation: f32,
}

impl Default for UvTransform {
    fn default() -> Self {
        Self {
            offset: [0.0, 0.0],
            scale: [1.0, 1.0],
            rotation: 0.0,
        }
    }
}

/// glTF 2.0 / VRM 1.0 material alpha blending mode.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum MaterialAlphaMode {
    /// Fully opaque (`alpha` forced to `1.0`).
    #[default]
    Opaque,
    /// Binary alpha cutout discarding fragments below `cutoff`.
    Mask {
        /// Normalized alpha threshold in `[0.0, 1.0]`.
        cutoff: f32,
    },
    /// Premultiplied translucent alpha blending.
    Blend,
}

/// Texture UV transform bind targeting a glTF material index (`VRMC_vrm` / VRM 0.x `_MainTex_ST`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureTransformBind {
    /// glTF material index.
    pub material_index: usize,
    /// Target UV scale `[u, v]`.
    pub scale: [f32; 2],
    /// Target UV offset `[u, v]`.
    pub offset: [f32; 2],
}

/// Material color bind channel in VRM 1.0 `materialColorBinds` / VRM 0.x `materialValues`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialColorChannel {
    /// Base diffuse color (`color` / `_Color`).
    BaseColor,
    /// `MToon` shade color (`shadeColor` / `_ShadeColor`).
    ShadeColor,
}

/// Material color bind targeting a glTF material index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialColorBind {
    /// glTF material index.
    pub material_index: usize,
    /// Target color channel.
    pub channel: MaterialColorChannel,
    /// Target RGBA color value.
    pub target_value: [f32; 4],
}

/// Full VRM 1.0 (`VRMC_materials_mtoon`) / VRM 0.x `MToon` material shading parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MToonMaterialParams {
    /// Emissive linear RGB factor (`material.emissiveFactor`).
    pub emissive_factor: [f32; 3],
    /// Cel-shading sharpness (`shadingToonyFactor`, `[0.0, 1.0]`, default `0.9`).
    pub shading_toony: f32,
    /// Cel-shading terminator shift (`shadingShiftFactor`, `[-1.0, 1.0]`, default `0.0`).
    pub shading_shift: f32,
    /// Global illumination equalization (`giEqualizationFactor`, `[0.0, 1.0]`, default `0.9`).
    pub gi_equalization: f32,
    /// Parametric rim RGB color (`parametricRimColorFactor`).
    pub rim_color: [f32; 3],
    /// Parametric rim Fresnel exponent (`parametricRimFresnelPowerFactor`, default `5.0`).
    pub rim_fresnel_power: f32,
    /// Parametric rim lift (`parametricRimLiftFactor`, default `0.0`).
    pub rim_lift: f32,
    /// Parametric rim lighting mix (`rimLightingMixFactor`, default `1.0`).
    pub rim_lighting_mix: f32,
    /// Normalized silhouette outline width (`outlineWidthFactor`, `[0.0, 1.0]`, default `0.0`).
    pub outline_width: f32,
    /// `MatCap` RGB multiplier (`matcapFactor`).
    pub matcap_factor: [f32; 3],
    /// Render queue draw-order offset (`renderQueueOffsetNumber`, ascending).
    pub render_queue_offset: i32,
    /// Whether `BLEND` materials write to the depth buffer (`transparentWithZWrite`).
    pub transparent_with_z_write: bool,
    /// Whether back-face culling is disabled (`material.doubleSided`, glTF default `false`).
    pub double_sided: bool,
}

impl Default for MToonMaterialParams {
    fn default() -> Self {
        Self {
            emissive_factor: [0.0, 0.0, 0.0],
            shading_toony: 0.9,
            shading_shift: 0.0,
            gi_equalization: 0.9,
            rim_color: [0.0, 0.0, 0.0],
            rim_fresnel_power: 5.0,
            rim_lift: 0.0,
            rim_lighting_mix: 1.0,
            outline_width: 0.0,
            matcap_factor: [0.0, 0.0, 0.0],
            render_queue_offset: 0,
            transparent_with_z_write: false,
            double_sided: false,
        }
    }
}

/// Extracted extension material parameters for a single glTF material entry.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ParsedMaterialProps {
    /// Base `KHR_texture_transform` UV transform from `baseColorTexture`.
    pub uv_transform: UvTransform,
    /// Optional `MToon` `shadeColorFactor` linear RGB.
    pub mtoon_shade_rgb: Option<[f32; 3]>,
    /// glTF 2.0 `alphaMode` (`OPAQUE`, `MASK`, `BLEND`) and `alphaCutoff`.
    pub alpha_mode: MaterialAlphaMode,
    /// Full `MToon` 1.0 / 0.x shading and render-queue parameters.
    pub mtoon: MToonMaterialParams,
    /// Optional glTF texture index for `VRMC_materials_mtoon.shadeMultiplyTexture`.
    pub shade_tex_index: Option<usize>,
    /// Optional glTF texture index for `material.emissiveTexture`.
    pub emissive_tex_index: Option<usize>,
    /// Optional glTF texture index for `VRMC_materials_mtoon.matcapTexture`.
    pub matcap_tex_index: Option<usize>,
    /// Whether this material carries explicit `MToon` extension data.
    pub is_mtoon: bool,
}

#[cfg(test)]
mod tests {
    use super::{MToonMaterialParams, MaterialAlphaMode, UvTransform};

    #[test]
    fn defaults_uv_alpha_and_mtoon_params_cleanly() {
        let uv = UvTransform::default();
        assert_eq!(uv.scale, [1.0, 1.0]);
        assert_eq!(MaterialAlphaMode::default(), MaterialAlphaMode::Opaque);
        let mt = MToonMaterialParams::default();
        assert!((mt.shading_toony - 0.9).abs() < f32::EPSILON);
        assert!(!mt.transparent_with_z_write);
    }
}
