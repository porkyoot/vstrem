//! Pure VRM avatar lifecycle transitions (`LoadAvatarRequested`, `AvatarLoaded`, `AvatarLoadFailed`).

use vstrem_domain::{
    AppEffect, AppState, AvatarAssetPath, BlendshapeArray, EmotionPreset, MorphMask,
    TelemetryEvent, UnitFloat, VrmMetadata, WinkState,
};

/// Produces the declarative disk-load effect for a requested `.vrm` asset path.
#[must_use]
pub const fn request_load(path: AvatarAssetPath) -> AppEffect {
    AppEffect::LoadVrmFromDisk(path)
}

/// Applies newly loaded VRM metadata, maps available `ARKit` blendshapes, and auto-frames
/// stage camera presets and 3D gaze convergence to `metadata.bounds` when present.
pub fn apply_loaded(state: &mut AppState, path: AvatarAssetPath, metadata: VrmMetadata) {
    state.expression.tracked_blendshapes = BlendshapeArray::ZERO;
    state.expression.available_morph_mask =
        MorphMask::from_morph_names(metadata.available_morphs.iter().map(String::as_str));
    state.expression.emotion = EmotionPreset::Neutral;
    state.expression.emotion_weight = UnitFloat::ZERO;
    state.expression.current_emotion_weight = UnitFloat::ZERO;
    state.expression.wink = WinkState::None;
    if let Some(bounds) = metadata.bounds {
        super::camera_framing::adapt_to_avatar_bounds(&mut state.camera, bounds, true);
        let center = bounds.center();
        let scale = bounds.scale_factor();
        state.tracking_tuning.gaze_target =
            glam::Vec3::new(center.x, bounds.head_y, scale.mul_add(0.70, bounds.max.z));
    }
    state.avatar_path = Some(path);
    state.avatar = Some(metadata);
}

/// Emits the localized telemetry effect for a failed VRM load while preserving prior state.
#[must_use]
pub const fn load_failed_effect() -> AppEffect {
    AppEffect::EmitTelemetry(TelemetryEvent::AvatarLoadFailed)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        AppEffect, AppState, ArkitBlendshape, AvatarAssetPath, DomainError, EmotionPreset,
        TelemetryEvent, UnitFloat, VrmMetadata, VrmVersion, WinkState,
    };

    use super::{apply_loaded, load_failed_effect, request_load};

    #[test]
    fn avatar_lifecycle_maps_available_blendshapes_and_emits_effects() -> Result<(), DomainError> {
        let path = AvatarAssetPath::new("avatars/kuro.vrm")?;
        assert_eq!(
            request_load(path.clone()),
            AppEffect::LoadVrmFromDisk(path.clone())
        );

        let mut state = AppState::default();
        state.expression.emotion = EmotionPreset::Happy;
        state.expression.emotion_weight = UnitFloat::ONE;
        state.expression.wink = WinkState::Left;
        state
            .expression
            .tracked_blendshapes
            .set(ArkitBlendshape::TongueOut, UnitFloat::ONE);

        let mut meta = VrmMetadata::new("Kuro", VrmVersion::Vrm10);
        meta.available_morphs.insert("eyeBlinkLeft".to_owned());
        meta.available_morphs.insert("MouthSmileRight".to_owned());
        meta.available_morphs
            .insert("UnknownCustomMorph".to_owned());

        apply_loaded(&mut state, path.clone(), meta);

        assert_eq!(state.avatar_path, Some(path));
        assert_eq!(state.expression.available_morph_mask.count(), 2);
        assert!(
            state
                .expression
                .available_morph_mask
                .contains(ArkitBlendshape::EyeBlinkLeft)
        );
        assert!(
            state
                .expression
                .available_morph_mask
                .contains(ArkitBlendshape::MouthSmileRight)
        );
        assert_eq!(
            state
                .expression
                .tracked_blendshapes
                .get(ArkitBlendshape::TongueOut),
            UnitFloat::ZERO
        );
        assert_eq!(state.expression.emotion, EmotionPreset::Neutral);
        assert_eq!(state.expression.emotion_weight, UnitFloat::ZERO);
        assert_eq!(state.expression.wink, WinkState::None);
        assert_eq!(
            load_failed_effect(),
            AppEffect::EmitTelemetry(TelemetryEvent::AvatarLoadFailed)
        );
        Ok(())
    }
}
