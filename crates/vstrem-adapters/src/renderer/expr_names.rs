//! Pure VRM / `ARKit` canonical expression name weight lookup.

use vstrem_domain::{ArkitBlendshape, BlendshapeArray, EmotionPreset, ExpressionState, WinkState};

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

/// Evaluates left or right eye blink weight, respecting active manual wink overrides.
#[must_use]
pub fn resolve_eye_blink(expression: &ExpressionState, is_left: bool) -> f32 {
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

const fn arkit_weight(expression: &ExpressionState, shape: ArkitBlendshape) -> f32 {
    expression.tracked_blendshapes.get(shape).get()
}

fn lookup_arkit_by_name(expression: &ExpressionState, lower: &str) -> f32 {
    ArkitBlendshape::from_name_ignore_ascii_case(lower)
        .map_or(0.0, |shape| arkit_weight(expression, shape))
}

/// Evaluates the normalized `[0.0, 1.0]` weight of a canonical VRM/ARKit expression name
/// using pre-resolved effective blendshapes.
#[must_use]
fn effective_expression_weight_for_name(
    effective: &BlendshapeArray,
    expression: &ExpressionState,
    name: &str,
) -> f32 {
    let lower = name.to_ascii_lowercase();
    if let Some((_, preset)) = EMOTION_NAMES.iter().find(|&&(k, _)| k == lower) {
        return emotion_match(
            expression.emotion,
            *preset,
            expression.current_emotion_weight.get(),
        );
    }
    if let Some((_, shape)) = VISEME_NAMES.iter().find(|&&(k, _)| k == lower) {
        return effective.get(*shape).get();
    }
    ArkitBlendshape::from_name_ignore_ascii_case(&lower)
        .map_or(0.0, |shape| effective.get(shape).get())
}

pub(super) fn binding_weight_effective(
    effective: &BlendshapeArray,
    expression: &ExpressionState,
    binding: &crate::vrm::VrmExpressionBinding,
    has_combined_blink: bool,
) -> f32 {
    let lower = binding.name.to_ascii_lowercase();
    let left = effective.get(ArkitBlendshape::EyeBlinkLeft).get();
    let right = effective.get(ArkitBlendshape::EyeBlinkRight).get();
    let sym = (left - right).abs() < 1e-4 && left > 0.0;
    let suppress = has_combined_blink && sym;
    match lower.as_str() {
        "blink" => {
            if sym {
                left
            } else {
                0.0
            }
        }
        "blinkleft" | "eyeblinkleft" => {
            if suppress {
                0.0
            } else {
                left
            }
        }
        "blinkright" | "eyeblinkright" => {
            if suppress {
                0.0
            } else {
                right
            }
        }
        _ => effective_expression_weight_for_name(effective, expression, &binding.name),
    }
}

pub(super) fn preset_override(
    presets: &vstrem_core::facial::ResolvedVrmPresets,
    name: &str,
    has_combined_blink: bool,
) -> Option<f32> {
    let lower = name.to_ascii_lowercase();
    let table: &[(&str, f32)] = &[
        ("aa", presets.aa),
        ("a", presets.aa),
        ("ih", presets.ih),
        ("i", presets.ih),
        ("ou", presets.ou),
        ("u", presets.ou),
        ("ee", presets.ee),
        ("e", presets.ee),
        ("oh", presets.oh),
        ("o", presets.oh),
        ("lookleft", presets.look_left),
        ("lookright", presets.look_right),
        ("lookup", presets.look_up),
        ("lookdown", presets.look_down),
    ];
    if let Some(&(_, weight)) = table.iter().find(|&&(k, _)| k == lower) {
        return Some(weight);
    }
    blink_preset_override(presets, &lower, has_combined_blink)
}

fn blink_preset_override(
    presets: &vstrem_core::facial::ResolvedVrmPresets,
    lower: &str,
    has_combined_blink: bool,
) -> Option<f32> {
    let sym = (presets.blink_left - presets.blink_right).abs() < 1e-4 && presets.blink_left > 0.0;
    let suppress_side = has_combined_blink && sym;
    match lower {
        "blink" => Some(if sym { presets.blink_left } else { 0.0 }),
        "blinkleft" | "eyeblinkleft" => Some(if suppress_side {
            0.0
        } else {
            presets.blink_left
        }),
        "blinkright" | "eyeblinkright" => Some(if suppress_side {
            0.0
        } else {
            presets.blink_right
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{ArkitBlendshape, ExpressionState, UnitFloat, WinkState};

    use super::{expression_weight_for_name, resolve_eye_blink};

    #[test]
    fn resolves_viseme_and_wink_weights() {
        let mut expr = ExpressionState {
            wink: WinkState::Left,
            ..ExpressionState::default()
        };
        expr.tracked_blendshapes
            .set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.5));
        assert!((expression_weight_for_name(&expr, "aa") - 0.5).abs() < 1e-5);
        assert!((resolve_eye_blink(&expr, true) - 1.0).abs() < 1e-5);
        assert!(resolve_eye_blink(&expr, false).abs() < 1e-5);
    }
}
