//! Pure morph target weight resolver from [`ExpressionState`] + [`VrmExpressionBinding`].

use vstrem_domain::{ExpressionState, VrmVersion};

pub use super::expr_names::expression_weight_for_name;
use super::expr_names::resolve_eye_blink;
use crate::vrm::{MorphBind, VrmExpressionBinding};

/// Maximum number of GPU morph targets supported per mesh in the vertex shader.
pub const MAX_MORPH_TARGETS: usize = 384;

/// Target mesh/node identifier for per-mesh morph target filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MorphTargetFilter {
    /// Loaded VRM specification version (1.0 targets glTF nodes; 0.x targets glTF meshes).
    pub version: VrmVersion,
    /// glTF node index referencing this mesh, if any.
    pub node_index: Option<usize>,
    /// glTF mesh index.
    pub mesh_index: usize,
}

/// Resolves active GPU morph target weights `[f32; MAX_MORPH_TARGETS]` across all bindings.
#[must_use]
pub fn resolve_morph_weights(
    expression: &ExpressionState,
    bindings: &[VrmExpressionBinding],
) -> [f32; MAX_MORPH_TARGETS] {
    resolve_filtered_morph_weights(expression, bindings, None)
}

/// Resolves active GPU morph target weights for a specific mesh/node according to VRM version.
#[must_use]
pub fn resolve_mesh_morph_weights(
    expression: &ExpressionState,
    bindings: &[VrmExpressionBinding],
    filter: MorphTargetFilter,
) -> [f32; MAX_MORPH_TARGETS] {
    resolve_filtered_morph_weights(expression, bindings, Some(filter))
}

fn resolve_filtered_morph_weights(
    expression: &ExpressionState,
    bindings: &[VrmExpressionBinding],
    filter: Option<MorphTargetFilter>,
) -> [f32; MAX_MORPH_TARGETS] {
    let mut weights = [0.0_f32; MAX_MORPH_TARGETS];
    let has_blink = has_combined_blink_binding(bindings);
    for binding in bindings {
        let val = binding_weight(expression, binding, has_blink);
        if val > 0.0 {
            accumulate_morph_binds(&binding.morph_binds, filter, val, &mut weights);
        }
    }
    weights
}

fn accumulate_morph_binds(
    binds: &[MorphBind],
    filter: Option<MorphTargetFilter>,
    val: f32,
    weights: &mut [f32; MAX_MORPH_TARGETS],
) {
    for bind in binds {
        if bind.morph_index < MAX_MORPH_TARGETS
            && morph_target_matches(filter, bind.target_node_or_mesh)
        {
            let next = val.mul_add(bind.weight, weights[bind.morph_index]);
            weights[bind.morph_index] = next.clamp(0.0, 1.0);
        }
    }
}

fn morph_target_matches(filter: Option<MorphTargetFilter>, target: usize) -> bool {
    let Some(f) = filter else {
        return true;
    };
    match f.version {
        VrmVersion::Vrm10 => f.node_index.is_none_or(|n| n == target),
        VrmVersion::Vrm0x => f.mesh_index == target,
    }
}

/// Evaluates a binding's effective weight after applying VRM `isBinary` snapping
/// and symmetric `blink` vs `blinkLeft`/`blinkRight` deduplication.
#[must_use]
pub fn binding_weight(
    expression: &ExpressionState,
    binding: &VrmExpressionBinding,
    has_combined_blink: bool,
) -> f32 {
    let raw = effective_expression_weight(expression, &binding.name, has_combined_blink);
    if binding.is_binary {
        if raw >= 0.5 { 1.0 } else { 0.0 }
    } else {
        raw.clamp(0.0, 1.0)
    }
}

/// Returns `true` when `bindings` contains a combined `"blink"` expression.
#[must_use]
pub fn has_combined_blink_binding(bindings: &[VrmExpressionBinding]) -> bool {
    bindings
        .iter()
        .any(|b| b.name.eq_ignore_ascii_case("blink"))
}

fn effective_expression_weight(
    expression: &ExpressionState,
    name: &str,
    has_combined_blink: bool,
) -> f32 {
    let lower = name.to_ascii_lowercase();
    let left = resolve_eye_blink(expression, true);
    let right = resolve_eye_blink(expression, false);
    let symmetric_blink = (left - right).abs() < 1e-4 && left > 0.0;
    match lower.as_str() {
        "blink" => {
            if symmetric_blink {
                return left;
            }
            return 0.0;
        }
        "blinkleft" | "eyeblinkleft" => {
            if has_combined_blink && symmetric_blink {
                return 0.0;
            }
            return left;
        }
        "blinkright" | "eyeblinkright" => {
            if has_combined_blink && symmetric_blink {
                return 0.0;
            }
            return right;
        }
        _ => {}
    }
    expression_weight_for_name(expression, name)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        ArkitBlendshape, EmotionPreset, ExpressionState, UnitFloat, VrmVersion, WinkState,
    };

    use super::{
        MorphTargetFilter, expression_weight_for_name, resolve_mesh_morph_weights,
        resolve_morph_weights,
    };
    use crate::vrm::{MorphBind, VrmExpressionBinding};

    #[test]
    fn resolves_emotion_wink_arkit_and_node_filtered_morph_weights() {
        let mut expr = ExpressionState {
            emotion: EmotionPreset::Happy,
            current_emotion_weight: UnitFloat::clamped(0.75),
            wink: WinkState::Left,
            ..ExpressionState::default()
        };
        expr.blendshapes
            .insert(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.5));
        let bindings = vec![VrmExpressionBinding {
            name: "happy".to_owned(),
            is_binary: true,
            morph_binds: vec![MorphBind {
                target_node_or_mesh: 7,
                morph_index: 0,
                weight: 1.0,
            }],
            texture_transform_binds: Vec::new(),
            material_color_binds: Vec::new(),
        }];
        let all = resolve_morph_weights(&expr, &bindings);
        assert!((all[0] - 1.0).abs() < 1e-5);
        assert!((expression_weight_for_name(&expr, "aa") - 0.5).abs() < 1e-5);
        let filtered = resolve_mesh_morph_weights(
            &expr,
            &bindings,
            MorphTargetFilter {
                version: VrmVersion::Vrm10,
                node_index: Some(99),
                mesh_index: 1,
            },
        );
        assert!(filtered[0].abs() < f32::EPSILON);
    }
}
