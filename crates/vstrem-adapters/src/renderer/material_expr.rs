//! Pure VRM 1.0 `textureTransformBinds` & `materialColorBinds` (and VRM 0.x `materialValues`) resolver.

use vstrem_domain::ExpressionState;

use super::morph::{binding_weight, has_combined_blink_binding};
use crate::vrm::{
    MaterialColorBind, MaterialColorChannel, TextureTransformBind, UvTransform,
    VrmExpressionBinding,
};

/// Base material colors and UV transform before active VRM expression overrides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedMaterialState {
    /// Linear base diffuse RGBA color.
    pub base_color: [f32; 4],
    /// Linear `MToon` shade RGBA color.
    pub shade_color: [f32; 4],
    /// Active UV texture transform (`KHR_texture_transform` + `textureTransformBinds`).
    pub uv_transform: UvTransform,
}

struct BindApplyCtx {
    mat_idx: usize,
    val: f32,
    base: ResolvedMaterialState,
}

/// Resolves VRM 1.0 `textureTransformBinds` and `materialColorBinds` (and VRM 0.x `materialValues`)
/// on top of a material's base colors and `KHR_texture_transform`.
///
/// For `textureTransformBinds` targeting the same material (e.g. a scarf expression atlas),
/// the dominant active expression (weight >= 0.5) selects its exact atlas cell so overlapping
/// blink/emotion transitions never overshoot or produce half-offset sprite-sheet glitches.
#[must_use]
pub fn resolve_material_overrides(
    expression: &ExpressionState,
    bindings: &[VrmExpressionBinding],
    material_index: Option<usize>,
    base: ResolvedMaterialState,
) -> ResolvedMaterialState {
    let Some(mat_idx) = material_index else {
        return base;
    };
    let mut out = base;
    let has_blink = has_combined_blink_binding(bindings);
    let mut best_tex: Option<(f32, TextureTransformBind)> = None;

    for binding in bindings {
        let val = binding_weight(expression, binding, has_blink);
        if val <= 0.0 {
            continue;
        }
        pick_dominant_tex_bind(
            &binding.texture_transform_binds,
            mat_idx,
            val,
            &mut best_tex,
        );
        let ctx = BindApplyCtx { mat_idx, val, base };
        apply_color_binds(&binding.material_color_binds, &ctx, &mut out);
    }
    if let Some((w, tb)) = best_tex
        && w >= 0.5
    {
        out.uv_transform.scale = tb.scale;
        out.uv_transform.offset = tb.offset;
    }
    out
}

fn pick_dominant_tex_bind(
    binds: &[TextureTransformBind],
    mat_idx: usize,
    val: f32,
    best: &mut Option<(f32, TextureTransformBind)>,
) {
    for &tb in binds.iter().filter(|b| b.material_index == mat_idx) {
        if best.is_none_or(|(prev_w, _)| val > prev_w) {
            *best = Some((val, tb));
        }
    }
}

fn apply_color_binds(
    binds: &[MaterialColorBind],
    ctx: &BindApplyCtx,
    out: &mut ResolvedMaterialState,
) {
    for cb in binds.iter().filter(|b| b.material_index == ctx.mat_idx) {
        let (dst, src) = match cb.channel {
            MaterialColorChannel::BaseColor => (&mut out.base_color, &ctx.base.base_color),
            MaterialColorChannel::ShadeColor => (&mut out.shade_color, &ctx.base.shade_color),
        };
        for i in 0..4 {
            dst[i] = (cb.target_value[i] - src[i])
                .mul_add(ctx.val, dst[i])
                .clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{ArkitBlendshape, EmotionPreset, ExpressionState, UnitFloat};

    use super::{ResolvedMaterialState, resolve_material_overrides};
    use crate::vrm::{
        MaterialColorBind, MaterialColorChannel, TextureTransformBind, UvTransform,
        VrmExpressionBinding,
    };

    fn scarf_bindings() -> Vec<VrmExpressionBinding> {
        vec![
            VrmExpressionBinding {
                name: "blink".to_owned(),
                is_binary: false,
                morph_binds: Vec::new(),
                texture_transform_binds: vec![TextureTransformBind {
                    material_index: 2,
                    scale: [0.25, 0.5],
                    offset: [0.25, 0.0],
                }],
                material_color_binds: Vec::new(),
            },
            VrmExpressionBinding {
                name: "blinkLeft".to_owned(),
                is_binary: false,
                morph_binds: Vec::new(),
                texture_transform_binds: vec![TextureTransformBind {
                    material_index: 2,
                    scale: [0.25, 0.5],
                    offset: [0.5, 0.0],
                }],
                material_color_binds: Vec::new(),
            },
            VrmExpressionBinding {
                name: "happy".to_owned(),
                is_binary: true,
                morph_binds: Vec::new(),
                texture_transform_binds: vec![TextureTransformBind {
                    material_index: 2,
                    scale: [0.25, 0.5],
                    offset: [0.75, 0.5],
                }],
                material_color_binds: vec![MaterialColorBind {
                    material_index: 2,
                    channel: MaterialColorChannel::BaseColor,
                    target_value: [1.0, 0.5, 0.5, 1.0],
                }],
            },
        ]
    }

    fn base_scarf() -> ResolvedMaterialState {
        ResolvedMaterialState {
            base_color: [1.0; 4],
            shade_color: [0.7; 4],
            uv_transform: UvTransform {
                scale: [0.25, 0.5],
                offset: [0.0, 0.0],
                rotation: 0.0,
            },
        }
    }

    #[test]
    fn symmetric_blink_selects_single_atlas_cell_without_double_offset() {
        let mut blink = ExpressionState::default();
        blink
            .tracked_blendshapes
            .set(ArkitBlendshape::EyeBlinkLeft, UnitFloat::ONE);
        blink
            .tracked_blendshapes
            .set(ArkitBlendshape::EyeBlinkRight, UnitFloat::ONE);
        let res = resolve_material_overrides(&blink, &scarf_bindings(), Some(2), base_scarf());
        assert_eq!(res.uv_transform.scale, [0.25, 0.5]);
        assert_eq!(res.uv_transform.offset, [0.25, 0.0]);
    }

    #[test]
    fn happy_expression_applies_uv_cell_and_material_color_bind() {
        let happy = ExpressionState {
            emotion: EmotionPreset::Happy,
            current_emotion_weight: UnitFloat::ONE,
            ..ExpressionState::default()
        };
        let res = resolve_material_overrides(&happy, &scarf_bindings(), Some(2), base_scarf());
        assert_eq!(res.uv_transform.offset, [0.75, 0.5]);
        assert!((res.base_color[1] - 0.5).abs() < 1e-5);
    }
}
