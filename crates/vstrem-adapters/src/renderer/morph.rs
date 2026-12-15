//! Pure morph target weight resolver from [`ExpressionState`] + [`VrmExpressionBinding`].

use vstrem_domain::{ArkitBlendshape, EmotionPreset, ExpressionState, WinkState};

use crate::vrm::VrmExpressionBinding;

/// Maximum number of GPU morph targets supported per mesh in the vertex shader.
pub const MAX_MORPH_TARGETS: usize = 64;

/// Resolves active GPU morph target weights `[f32; MAX_MORPH_TARGETS]` for a mesh
/// from `ExpressionState` (52 `ARKit` blendshapes, emotion preset, auto-blink, and wink).
#[must_use]
pub fn resolve_morph_weights(
    expression: &ExpressionState,
    bindings: &[VrmExpressionBinding],
) -> [f32; MAX_MORPH_TARGETS] {
    let mut weights = [0.0_f32; MAX_MORPH_TARGETS];
    for binding in bindings {
        let val = expression_weight_for_name(expression, &binding.name);
        if val <= 0.0 {
            continue;
        }
        for bind in &binding.morph_binds {
            if bind.morph_index < MAX_MORPH_TARGETS {
                let next = val.mul_add(bind.weight, weights[bind.morph_index]);
                weights[bind.morph_index] = next.clamp(0.0, 1.0);
            }
        }
    }
    weights
}

const EMOTION_NAMES: &[(&str, EmotionPreset)] = &[
    ("happy", EmotionPreset::Happy),
    ("joy", EmotionPreset::Happy),
    ("angry", EmotionPreset::Angry),
    ("sad", EmotionPreset::Sad),
    ("sorrow", EmotionPreset::Sad),
    ("relaxed", EmotionPreset::Relaxed),
    ("fun", EmotionPreset::Relaxed),
    ("surprised", EmotionPreset::Surprised),
];

const VISEME_NAMES: &[(&str, ArkitBlendshape)] = &[
    ("aa", ArkitBlendshape::JawOpen),
    ("jawopen", ArkitBlendshape::JawOpen),
    ("ih", ArkitBlendshape::MouthSmileLeft),
    ("mouthsmileleft", ArkitBlendshape::MouthSmileLeft),
    ("ou", ArkitBlendshape::MouthFunnel),
    ("mouthfunnel", ArkitBlendshape::MouthFunnel),
    ("ee", ArkitBlendshape::MouthStretchLeft),
    ("mouthstretchleft", ArkitBlendshape::MouthStretchLeft),
    ("oh", ArkitBlendshape::MouthPucker),
    ("mouthpucker", ArkitBlendshape::MouthPucker),
];

/// Evaluates the normalized `[0.0, 1.0]` weight of a canonical VRM/ARKit expression name.
#[must_use]
pub fn expression_weight_for_name(expression: &ExpressionState, name: &str) -> f32 {
    let lower = name.to_ascii_lowercase();
    if let Some((_, preset)) = EMOTION_NAMES.iter().find(|&&(k, _)| k == lower) {
        return emotion_match(
            expression.emotion,
            *preset,
            expression.current_emotion_weight.get(),
        );
    }
    match lower.as_str() {
        "blinkleft" | "eyeblinkleft" => return resolve_eye_blink(expression, true),
        "blinkright" | "eyeblinkright" => return resolve_eye_blink(expression, false),
        "blink" => {
            return resolve_eye_blink(expression, true).max(resolve_eye_blink(expression, false));
        }
        _ => {}
    }
    if let Some((_, shape)) = VISEME_NAMES.iter().find(|&&(k, _)| k == lower) {
        return arkit_weight(expression, *shape);
    }
    lookup_arkit_by_name(expression, &lower)
}

const fn emotion_match(active: EmotionPreset, expected: EmotionPreset, weight: f32) -> f32 {
    if matches!(
        (active, expected),
        (EmotionPreset::Neutral, EmotionPreset::Neutral)
            | (EmotionPreset::Happy, EmotionPreset::Happy)
            | (EmotionPreset::Angry, EmotionPreset::Angry)
            | (EmotionPreset::Sad, EmotionPreset::Sad)
            | (EmotionPreset::Relaxed, EmotionPreset::Relaxed)
            | (EmotionPreset::Surprised, EmotionPreset::Surprised)
    ) {
        weight.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn resolve_eye_blink(expression: &ExpressionState, is_left: bool) -> f32 {
    let wink_hit = (is_left && expression.wink == WinkState::Left)
        || (!is_left && expression.wink == WinkState::Right);
    if wink_hit {
        return 1.0;
    }
    let shape = if is_left {
        ArkitBlendshape::EyeBlinkLeft
    } else {
        ArkitBlendshape::EyeBlinkRight
    };
    arkit_weight(expression, shape)
}

fn arkit_weight(expression: &ExpressionState, shape: ArkitBlendshape) -> f32 {
    expression
        .blendshapes
        .get(&shape)
        .map_or(0.0, |u| u.get().clamp(0.0, 1.0))
}

fn lookup_arkit_by_name(expression: &ExpressionState, lower: &str) -> f32 {
    for shape in ArkitBlendshape::ALL {
        if format!("{shape:?}").to_ascii_lowercase() == lower {
            return arkit_weight(expression, shape);
        }
    }
    0.0
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{ArkitBlendshape, EmotionPreset, ExpressionState, UnitFloat, WinkState};

    use super::{expression_weight_for_name, resolve_morph_weights};
    use crate::vrm::{MorphBind, VrmExpressionBinding};

    #[test]
    fn resolves_emotion_wink_and_arkit_morph_weights() {
        let mut expr = ExpressionState {
            emotion: EmotionPreset::Happy,
            current_emotion_weight: UnitFloat::clamped(0.75),
            wink: WinkState::Left,
            ..ExpressionState::default()
        };
        expr.blendshapes
            .insert(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.5));

        let bindings = vec![
            VrmExpressionBinding {
                name: "happy".to_owned(),
                morph_binds: vec![MorphBind {
                    target_node_or_mesh: 0,
                    morph_index: 0,
                    weight: 1.0,
                }],
            },
            VrmExpressionBinding {
                name: "blinkLeft".to_owned(),
                morph_binds: vec![MorphBind {
                    target_node_or_mesh: 0,
                    morph_index: 1,
                    weight: 1.0,
                }],
            },
        ];

        let weights = resolve_morph_weights(&expr, &bindings);
        assert!((weights[0] - 0.75).abs() < 1e-5);
        assert!((weights[1] - 1.0).abs() < 1e-5);
        assert!((expression_weight_for_name(&expr, "aa") - 0.5).abs() < 1e-5);
    }
}
