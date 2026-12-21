//! Pure OSC channel gating, Kalman/gaze/spring tuning, and transition preview loop (`screens 03, 07, 08`).

use core::f32::consts::TAU;

use vstrem_domain::{AppEvent, AppState, EmotionPreset, GazeMode, OscChannel, UnitFloat};

/// Returns `true` when an incoming OSC tracking event is permitted by `tracking_tuning.osc_channels`.
#[must_use]
pub const fn osc_channel_allows(state: &AppState, event: &AppEvent) -> bool {
    let mask = state.tracking_tuning.osc_channels;
    match event {
        AppEvent::SetHeadRotation(_)
        | AppEvent::SetNeckRotation(_)
        | AppEvent::SetRootPose { .. } => mask.is_enabled(OscChannel::Body),
        AppEvent::SetBlendshape { .. } | AppEvent::SetVrcftParam { .. } => {
            mask.is_enabled(OscChannel::Face)
        }
        _ => true,
    }
}

/// Advances the `screen-08` expression transition preview loop when active.
pub fn tick_transition_loop(state: &mut AppState, dt_s: f32) {
    if !state.tracking_tuning.transition_loop_active || !dt_s.is_finite() || dt_s <= 0.0 {
        return;
    }
    let phase = (state.tracking_tuning.transition_loop_phase_s + dt_s.min(10.0)).rem_euclid(2.0);
    state.tracking_tuning.transition_loop_phase_s = phase;
    let wave = 0.5_f32.mul_add(-(phase * TAU * 0.5).cos(), 0.5);
    if state.expression.emotion == EmotionPreset::Neutral {
        state.expression.emotion = EmotionPreset::Happy;
    }
    state.expression.emotion_weight = UnitFloat::clamped(wave);
}

/// Applies a tracking-tuning [`AppEvent`] to [`AppState`], returning `Some(event)` if unhandled.
pub fn apply_event(state: &mut AppState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::SetOscChannelMask(mask) => state.tracking_tuning.osc_channels = mask,
        AppEvent::SetKalmanSmoothing(s) => state.tracking_tuning.kalman_smoothing = s,
        AppEvent::SetTrackingSensitivity(s) => state.tracking_tuning.global_sensitivity = s,
        AppEvent::SetGazeMode(mode) => {
            state.tracking_tuning.gaze_mode = mode;
            state.facial.saccades_enabled =
                matches!(mode, GazeMode::MicroSaccades) || state.facial.saccades_enabled;
        }
        AppEvent::SetExpressionSpring {
            stiffness,
            damping_ratio,
        } => {
            if stiffness.is_finite() {
                state.tracking_tuning.transition_stiffness = stiffness.clamp(60.0, 800.0);
            }
            if damping_ratio.is_finite() {
                state.tracking_tuning.transition_damping = damping_ratio.clamp(0.2, 1.8);
            }
        }
        AppEvent::ToggleTransitionLoop => {
            state.tracking_tuning.transition_loop_active =
                !state.tracking_tuning.transition_loop_active;
            state.tracking_tuning.transition_loop_phase_s = 0.0;
        }
        other => return Some(other),
    }
    None
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        AppEvent, AppState, ArkitBlendshape, EmotionPreset, GazeMode, OscChannel, OscChannelMask,
        UnitFloat,
    };

    use super::{apply_event, osc_channel_allows, tick_transition_loop};

    #[test]
    fn osc_channel_gating_and_transition_loop_behave_deterministically() {
        let mut state = AppState::default();
        let no_face = OscChannelMask::ALL.toggle(OscChannel::Face);
        assert!(apply_event(&mut state, AppEvent::SetOscChannelMask(no_face)).is_none());
        assert!(!osc_channel_allows(
            &state,
            &AppEvent::SetBlendshape {
                shape: ArkitBlendshape::JawOpen,
                weight: UnitFloat::ONE,
            }
        ));
        assert!(osc_channel_allows(
            &state,
            &AppEvent::SetHeadRotation(glam::Quat::IDENTITY)
        ));
        let no_body = OscChannelMask::ALL.toggle(OscChannel::Body);
        assert!(apply_event(&mut state, AppEvent::SetOscChannelMask(no_body)).is_none());
        assert!(!osc_channel_allows(
            &state,
            &AppEvent::SetHeadRotation(glam::Quat::IDENTITY)
        ));
    }

    #[test]
    fn gaze_mode_spring_and_transition_loop_behave_deterministically() {
        let mut state = AppState::default();
        assert!(
            apply_event(
                &mut state,
                AppEvent::SetKalmanSmoothing(UnitFloat::clamped(0.75))
            )
            .is_none()
        );
        assert!((state.tracking_tuning.kalman_smoothing.get() - 0.75).abs() < 1e-5);
        assert!(
            apply_event(
                &mut state,
                AppEvent::SetTrackingSensitivity(UnitFloat::clamped(0.80))
            )
            .is_none()
        );
        assert!((state.tracking_tuning.global_sensitivity.get() - 0.80).abs() < 1e-5);
        state.facial.saccades_enabled = false;
        assert!(apply_event(&mut state, AppEvent::SetGazeMode(GazeMode::MicroSaccades)).is_none());
        assert!(state.facial.saccades_enabled);
        assert!(apply_event(&mut state, AppEvent::SetGazeMode(GazeMode::Cursor)).is_none());
        assert_eq!(state.tracking_tuning.gaze_mode, GazeMode::Cursor);
        assert!(state.facial.saccades_enabled);
        assert!(
            apply_event(
                &mut state,
                AppEvent::SetExpressionSpring {
                    stiffness: 520.0,
                    damping_ratio: 0.65,
                }
            )
            .is_none()
        );
        assert!((state.tracking_tuning.transition_stiffness - 520.0).abs() < 1e-4);
        assert!((state.tracking_tuning.transition_damping - 0.65).abs() < 1e-4);

        assert!(apply_event(&mut state, AppEvent::ToggleTransitionLoop).is_none());
        assert!(state.tracking_tuning.transition_loop_active);
        tick_transition_loop(&mut state, -0.5);
        assert!((state.tracking_tuning.transition_loop_phase_s).abs() < 1e-6);
        tick_transition_loop(&mut state, 0.25);
        assert!((state.tracking_tuning.transition_loop_phase_s - 0.25).abs() < 1e-5);
        let expected_w = 0.5_f32.mul_add(-(0.25_f32 * core::f32::consts::PI).cos(), 0.5);
        assert!((state.expression.emotion_weight.get() - expected_w).abs() < 1e-4);
        assert_eq!(state.expression.emotion, EmotionPreset::Happy);
    }
}
