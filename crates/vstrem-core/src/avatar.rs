//! Pure VRM avatar lifecycle transitions (`LoadAvatarRequested`, `AvatarLoaded`, `AvatarLoadFailed`).

use vstrem_domain::{
    AppEffect, AppState, ArkitBlendshape, AvatarAssetPath, EmotionPreset, I18nKey, UnitFloat,
    VrmMetadata, WinkState,
};

/// Produces the declarative disk-load effect for a requested `.vrm` asset path.
#[must_use]
pub const fn request_load(path: AvatarAssetPath) -> AppEffect {
    AppEffect::LoadVrmFromDisk(path)
}

/// Applies newly loaded VRM metadata and maps available `ARKit` blendshapes cleanly.
pub fn apply_loaded(state: &mut AppState, path: AvatarAssetPath, metadata: VrmMetadata) {
    state.expression.blendshapes.clear();
    for shape in ArkitBlendshape::ALL {
        let canonical = format!("{shape:?}");
        if metadata
            .available_morphs
            .iter()
            .any(|morph| morph.eq_ignore_ascii_case(&canonical))
        {
            state.expression.blendshapes.insert(shape, UnitFloat::ZERO);
        }
    }
    state.expression.emotion = EmotionPreset::Neutral;
    state.expression.emotion_weight = UnitFloat::ZERO;
    state.expression.current_emotion_weight = UnitFloat::ZERO;
    state.expression.wink = WinkState::None;
    state.avatar_path = Some(path);
    state.avatar = Some(metadata);
}

/// Emits the localized telemetry effect for a failed VRM load while preserving prior state.
#[must_use]
pub const fn load_failed_effect() -> AppEffect {
    AppEffect::EmitTelemetry {
        key: I18nKey::StatusAvatarLoadFailed,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        AppEffect, AppState, ArkitBlendshape, AvatarAssetPath, DomainError, EmotionPreset, I18nKey,
        UnitFloat, VrmMetadata, VrmVersion, WinkState,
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
            .blendshapes
            .insert(ArkitBlendshape::TongueOut, UnitFloat::ONE);

        let mut meta = VrmMetadata::new("Kuro", VrmVersion::Vrm10);
        meta.available_morphs.insert("eyeBlinkLeft".to_owned());
        meta.available_morphs.insert("MouthSmileRight".to_owned());
        meta.available_morphs
            .insert("UnknownCustomMorph".to_owned());

        apply_loaded(&mut state, path.clone(), meta);

        assert_eq!(state.avatar_path, Some(path));
        assert_eq!(state.expression.blendshapes.len(), 2);
        assert_eq!(
            state
                .expression
                .blendshapes
                .get(&ArkitBlendshape::EyeBlinkLeft),
            Some(&UnitFloat::ZERO)
        );
        assert_eq!(
            state
                .expression
                .blendshapes
                .get(&ArkitBlendshape::MouthSmileRight),
            Some(&UnitFloat::ZERO)
        );
        assert_eq!(state.expression.emotion, EmotionPreset::Neutral);
        assert_eq!(state.expression.emotion_weight, UnitFloat::ZERO);
        assert_eq!(state.expression.wink, WinkState::None);
        assert_eq!(
            load_failed_effect(),
            AppEffect::EmitTelemetry {
                key: I18nKey::StatusAvatarLoadFailed,
            }
        );
        Ok(())
    }
}
