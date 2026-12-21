//! Pure `VRCFaceTracking` v2 (`Unified Expressions`), biological ocular dynamics,
//! and capability-aware VRM morph resolution.

pub mod effective;
pub mod envelope;
pub mod ocular;
pub mod resolver;
pub mod vrcft;
mod vrcft_map;

use vstrem_domain::{AppEvent, AppState};

pub use self::effective::{
    resolve_effective_blendshapes, resolve_effective_blendshapes_for_state,
    resolve_effective_blendshapes_with_sensitivity, resolve_effective_blendshapes_with_thresholds,
    tracking_sensitivity_multiplier,
};
pub use self::envelope::{EnvelopeTau, asymmetric_envelope, snap_unit_weight};
pub use self::ocular::{clamp_vergence, tick_ocular_dynamics};
pub use self::resolver::{
    ResolvedVrmPresets, classify_rig_capability, resolve_vrm_presets,
    resolve_vrm_presets_for_state, resolve_vrm_presets_with_thresholds,
};
pub use self::vrcft::{apply_vrcft_param, split_eyelid_range, split_signed_axis};

/// Applies a facial-tracking [`AppEvent`] to [`AppState`], returning `Some(event)` if unhandled.
pub(crate) fn apply_event(state: &mut AppState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::SetVrcftParam { param, value } => {
            apply_vrcft_param(&mut state.facial, &mut state.expression, param, value);
        }
        AppEvent::SetTrackingProfile(profile) => state.facial.profile = profile,
        AppEvent::SetTrackingSaccades(enabled) => state.facial.saccades_enabled = enabled,
        AppEvent::SetEyelidCoupling(weight) => state.facial.eyelid_coupling = weight,
        AppEvent::SetFacialRigCapability(cap) => state.facial.capability = cap,
        other => return Some(other),
    }
    None
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        AppEvent, AppState, FacialRigCapability, TrackingProfile, UnitFloat, VrcftParam,
    };

    use super::apply_event;

    #[test]
    fn routes_tracking_profile_saccades_coupling_and_vrcft_params() {
        let mut state = AppState::default();
        assert!(
            apply_event(
                &mut state,
                AppEvent::SetTrackingProfile(TrackingProfile::Cinematic)
            )
            .is_none()
        );
        assert!(apply_event(&mut state, AppEvent::SetTrackingSaccades(false)).is_none());
        assert!(
            apply_event(
                &mut state,
                AppEvent::SetEyelidCoupling(UnitFloat::clamped(0.5))
            )
            .is_none()
        );
        assert!(
            apply_event(
                &mut state,
                AppEvent::SetFacialRigCapability(FacialRigCapability::UnifiedExpressions)
            )
            .is_none()
        );
        assert!(
            apply_event(
                &mut state,
                AppEvent::SetVrcftParam {
                    param: VrcftParam::JawOpen,
                    value: 0.7,
                }
            )
            .is_none()
        );
        assert_eq!(state.facial.profile, TrackingProfile::Cinematic);
        assert!(!state.facial.saccades_enabled);
        assert!((state.facial.eyelid_coupling.get() - 0.5).abs() < 1e-5);
        assert_eq!(
            state.facial.capability,
            FacialRigCapability::UnifiedExpressions
        );
        assert_eq!(state.facial.packet_count, 1);
    }
}
