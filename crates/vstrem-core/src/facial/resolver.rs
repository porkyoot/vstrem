//! Capability-aware VRM morph resolver, viseme synthesis, and anti-clipping energy conservation.

use std::collections::BTreeMap;

use vstrem_domain::{
    ArkitBlendshape, BlendshapeArray, EmotionPreset, ExpressionState, FacialRigCapability,
    GhostThreshold, TrackingProfile, UnifiedFacialState,
};

use super::effective::{
    resolve_effective_blendshapes, resolve_effective_blendshapes_with_thresholds,
};

/// Resolved mesh-safe VRM 0.x/1.0 preset expression weights after bilabial occlusion,
/// vowel budget normalization (`aa + ih + ou + ee + oh <= 1.0`), and eyelid orthogonality.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ResolvedVrmPresets {
    /// Open vowel `aa` weight in `[0.0, 1.0]`.
    pub aa: f32,
    /// Spread vowel `ih` weight in `[0.0, 1.0]`.
    pub ih: f32,
    /// Rounded vowel `ou` weight in `[0.0, 1.0]`.
    pub ou: f32,
    /// Stretched vowel `ee` weight in `[0.0, 1.0]`.
    pub ee: f32,
    /// Mid-rounded vowel `oh` weight in `[0.0, 1.0]`.
    pub oh: f32,
    /// Budget-clamped left eyelid blink weight in `[0.0, 1.0]`.
    pub blink_left: f32,
    /// Budget-clamped right eyelid blink weight in `[0.0, 1.0]`.
    pub blink_right: f32,
    /// Gaze look-left morph weight in `[0.0, 1.0]`.
    pub look_left: f32,
    /// Gaze look-right morph weight in `[0.0, 1.0]`.
    pub look_right: f32,
    /// Gaze look-up morph weight in `[0.0, 1.0]`.
    pub look_up: f32,
    /// Gaze look-down morph weight in `[0.0, 1.0]`.
    pub look_down: f32,
}

const UE_MARKERS: &[&str] = &[
    "eyelidleft",
    "cheeksuckleft",
    "lipsuckupper",
    "tongueroll",
    "tonguecurlup",
    "browpinchleft",
];
const ARKIT_MARKERS: &[&str] = &[
    "jawopen",
    "mouthsmileleft",
    "mouthfunnel",
    "mouthpucker",
    "browinnerup",
    "cheekpuff",
    "tongueout",
    "eyewideleft",
];

/// Classifies a loaded VRM avatar's [`FacialRigCapability`] from its declared expression/morph names.
#[must_use]
pub fn classify_rig_capability<I, S>(names: I) -> FacialRigCapability
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let lowered: Vec<String> = names
        .into_iter()
        .map(|s| s.as_ref().to_ascii_lowercase())
        .collect();
    if lowered.iter().any(|n| UE_MARKERS.contains(&n.as_str())) {
        FacialRigCapability::UnifiedExpressions
    } else if lowered
        .iter()
        .filter(|n| ARKIT_MARKERS.contains(&n.as_str()))
        .count()
        >= 5
    {
        FacialRigCapability::PerfectSyncArkit52
    } else {
        FacialRigCapability::StandardVrmPresets
    }
}

/// Resolves mesh-safe standard VRM preset weights from [`UnifiedFacialState`] + [`ExpressionState`].
#[must_use]
pub fn resolve_vrm_presets(
    facial: &UnifiedFacialState,
    expr: &ExpressionState,
) -> ResolvedVrmPresets {
    let effective = resolve_effective_blendshapes(expr, facial);
    resolve_vrm_presets_from_effective(facial, expr, &effective)
}

/// Resolves mesh-safe VRM preset weights while enforcing active `screen-06` Ghost-Threshold rules.
#[must_use]
pub fn resolve_vrm_presets_with_thresholds(
    facial: &UnifiedFacialState,
    expr: &ExpressionState,
    thresholds: &BTreeMap<EmotionPreset, GhostThreshold>,
) -> ResolvedVrmPresets {
    let effective = resolve_effective_blendshapes_with_thresholds(expr, facial, thresholds);
    resolve_vrm_presets_from_effective(facial, expr, &effective)
}

fn resolve_vrm_presets_from_effective(
    facial: &UnifiedFacialState,
    expr: &ExpressionState,
    effective: &BlendshapeArray,
) -> ResolvedVrmPresets {
    let vowels = compute_vrm_vowels(facial, effective);
    let (blink_left, blink_right) = compute_eyelid_blinks(facial, expr, effective);
    let avg_x = f32::midpoint(facial.eye_left_x.get(), facial.eye_right_x.get());
    let avg_y = f32::midpoint(facial.eye_left_y.get(), facial.eye_right_y.get());
    ResolvedVrmPresets {
        aa: vowels[0],
        ih: vowels[1],
        ou: vowels[2],
        ee: vowels[3],
        oh: vowels[4],
        blink_left,
        blink_right,
        look_left: (-avg_x).clamp(0.0, 1.0),
        look_right: avg_x.clamp(0.0, 1.0),
        look_up: avg_y.clamp(0.0, 1.0),
        look_down: (-avg_y).clamp(0.0, 1.0),
    }
}

fn compute_vrm_vowels(facial: &UnifiedFacialState, effective: &BlendshapeArray) -> [f32; 5] {
    let jaw = effective.get(ArkitBlendshape::JawOpen).get();
    let mouth_closed = if facial.profile == TrackingProfile::Raw {
        facial.mouth_closed.get()
    } else {
        facial.env_mouth_closed.get().max(facial.mouth_closed.get())
    };
    let effective_jaw = (jaw * (1.0 - mouth_closed)).clamp(0.0, 1.0);
    let pucker = effective.get(ArkitBlendshape::MouthPucker).get();
    let funnel = effective.get(ArkitBlendshape::MouthFunnel).get();
    let stretch = f32::midpoint(
        effective.get(ArkitBlendshape::MouthStretchLeft).get(),
        effective.get(ArkitBlendshape::MouthStretchRight).get(),
    );
    let smile = f32::midpoint(
        effective.get(ArkitBlendshape::MouthSmileLeft).get(),
        effective.get(ArkitBlendshape::MouthSmileRight).get(),
    );
    let rounded_ou = pucker.mul_add(0.85, funnel * 0.35).clamp(0.0, 1.0);
    let mid_oh = (effective_jaw * funnel.max(pucker * 0.7)).clamp(0.0, 1.0);
    let vowel_ee = (stretch * effective_jaw.mul_add(0.6, 0.4)).clamp(0.0, 1.0);
    let vowel_ih = (smile * effective_jaw.mul_add(0.5, 0.3)).clamp(0.0, 1.0);
    let vowel_aa =
        (effective_jaw * pucker.mul_add(-0.75, 1.0) * stretch.mul_add(-0.4, 1.0)).clamp(0.0, 1.0);
    let sum = vowel_aa + vowel_ih + rounded_ou + vowel_ee + mid_oh;
    let inv = 1.0 / sum.max(1.0);
    [
        vowel_aa * inv,
        vowel_ih * inv,
        rounded_ou * inv,
        vowel_ee * inv,
        mid_oh * inv,
    ]
}

fn compute_eyelid_blinks(
    facial: &UnifiedFacialState,
    expr: &ExpressionState,
    effective: &BlendshapeArray,
) -> (f32, f32) {
    let happy_close = if expr.emotion == EmotionPreset::Happy {
        expr.current_emotion_weight.get() * 0.65
    } else {
        0.0
    };
    let left_raw = if facial.profile == TrackingProfile::Raw {
        effective.get(ArkitBlendshape::EyeBlinkLeft).get()
    } else {
        facial
            .env_blink_left
            .get()
            .max(effective.get(ArkitBlendshape::EyeBlinkLeft).get() * 0.25)
    };
    let right_raw = if facial.profile == TrackingProfile::Raw {
        effective.get(ArkitBlendshape::EyeBlinkRight).get()
    } else {
        facial
            .env_blink_right
            .get()
            .max(effective.get(ArkitBlendshape::EyeBlinkRight).get() * 0.25)
    };
    (
        clamp_eyelid_budget(
            left_raw,
            happy_close,
            effective.get(ArkitBlendshape::EyeSquintLeft).get(),
        ),
        clamp_eyelid_budget(
            right_raw,
            happy_close,
            effective.get(ArkitBlendshape::EyeSquintRight).get(),
        ),
    )
}

fn clamp_eyelid_budget(blink: f32, happy_close: f32, squint: f32) -> f32 {
    let available = (1.0 - (happy_close + squint).clamp(0.0, 1.0)).max(0.0);
    blink.clamp(0.0, available)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        ArkitBlendshape, EmotionPreset, ExpressionState, UnifiedFacialState, UnitFloat,
    };

    use super::resolve_vrm_presets;

    #[test]
    fn enforces_vowel_and_eyelid_budgets_and_bilabial_occlusion() {
        let mut facial = UnifiedFacialState {
            env_blink_left: UnitFloat::ONE,
            ..UnifiedFacialState::default()
        };
        let mut expr = ExpressionState {
            emotion: EmotionPreset::Happy,
            current_emotion_weight: UnitFloat::ONE,
            ..ExpressionState::default()
        };
        for (k, v) in [
            (ArkitBlendshape::JawOpen, UnitFloat::ONE),
            (ArkitBlendshape::MouthPucker, UnitFloat::ONE),
            (ArkitBlendshape::MouthStretchLeft, UnitFloat::ONE),
            (ArkitBlendshape::MouthStretchRight, UnitFloat::ONE),
            (ArkitBlendshape::EyeSquintLeft, UnitFloat::clamped(0.2)),
        ] {
            expr.tracked_blendshapes.set(k, v);
        }
        let res = resolve_vrm_presets(&facial, &expr);
        assert!(res.aa + res.ih + res.ou + res.ee + res.oh <= 1.0 + 1e-5);
        assert!(res.blink_left + 0.65 + 0.2 <= 1.0 + 1e-5);
        facial.mouth_closed = UnitFloat::ONE;
        assert!(resolve_vrm_presets(&facial, &expr).aa < 1e-5);
        facial.mouth_closed = UnitFloat::ZERO;
        let rules = std::collections::BTreeMap::new();
        assert!(super::resolve_vrm_presets_with_thresholds(&facial, &expr, &rules).ou > 0.1);
    }
}
