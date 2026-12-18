//! Multi-tick `proptest` invariants for pure effective blendshape projection (non-drift & exact reset).

use proptest::prelude::*;
use vstrem_core::facial::resolve_effective_blendshapes;
use vstrem_core::reduce;
use vstrem_domain::{
    AppEvent, AppState, ArkitBlendshape, DeltaTime, ExpressionState, UnifiedFacialState, UnitFloat,
    VrcftParam,
};

#[test]
fn neutral_effective_matches_tracked_blendshapes() {
    let mut expr = ExpressionState::default();
    expr.tracked_blendshapes
        .set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.4));
    let eff = resolve_effective_blendshapes(&expr, &UnifiedFacialState::default());
    assert_eq!(eff, expr.tracked_blendshapes);
}

proptest! {
    #[test]
    fn multi_tick_palpebral_and_duchenne_never_drift_and_reset_to_tracked(
        eye_y in 0.1_f32..1.0_f32,
        smile in 0.1_f32..1.0_f32,
        coupling in 0.1_f32..1.0_f32,
    ) {
        let mut state = AppState::default();
        (state, _) = reduce(&state, AppEvent::SetEyelidCoupling(UnitFloat::clamped(coupling)));
        (state, _) = reduce(
            &state,
            AppEvent::SetVrcftParam {
                param: VrcftParam::EyeY,
                value: eye_y,
            },
        );
        (state, _) = reduce(
            &state,
            AppEvent::SetVrcftParam {
                param: VrcftParam::MouthSmileLeft,
                value: smile,
            },
        );
        (state, _) = reduce(
            &state,
            AppEvent::SetVrcftParam {
                param: VrcftParam::MouthSmileRight,
                value: smile,
            },
        );
        let Ok(dt) = DeltaTime::new(1.0 / 60.0) else {
            return Err(proptest::test_runner::TestCaseError::fail("invalid dt"));
        };
        let mut first_wide = 0.0_f32;
        for step in 0..200_u32 {
            (state, _) = reduce(&state, AppEvent::Tick(dt));
            let eff = resolve_effective_blendshapes(&state.expression, &state.facial);
            let wide = eff.get(ArkitBlendshape::EyeWideLeft).get();
            if step == 0 {
                first_wide = wide;
            }
            prop_assert!(wide < 1.0);
            prop_assert!((wide - first_wide).abs() < 1e-5);
        }

        // Return gaze and smile to 0.0: EyeWide and CheekSquint must drop back to 0.0.
        (state, _) = reduce(
            &state,
            AppEvent::SetVrcftParam {
                param: VrcftParam::EyeY,
                value: 0.0,
            },
        );
        (state, _) = reduce(
            &state,
            AppEvent::SetVrcftParam {
                param: VrcftParam::MouthSmileLeft,
                value: 0.0,
            },
        );
        (state, _) = reduce(
            &state,
            AppEvent::SetVrcftParam {
                param: VrcftParam::MouthSmileRight,
                value: 0.0,
            },
        );
        (state, _) = reduce(&state, AppEvent::Tick(dt));
        let eff_after = resolve_effective_blendshapes(&state.expression, &state.facial);
        prop_assert!(eff_after.get(ArkitBlendshape::EyeWideLeft).get() < 1e-6);
        prop_assert!(eff_after.get(ArkitBlendshape::EyeWideRight).get() < 1e-6);
        prop_assert!(eff_after.get(ArkitBlendshape::CheekSquintLeft).get() < 1e-6);
        prop_assert!(eff_after.get(ArkitBlendshape::CheekSquintRight).get() < 1e-6);
    }

    #[test]
    fn ocular_and_expression_converge_without_drift_over_many_ticks(
        eye_x in -1.0_f32..=1.0_f32,
        eye_y in -1.0_f32..=1.0_f32,
        jaw in 0.0_f32..=1.0_f32,
        ticks in 60_usize..90_usize,
    ) {
        let mut state = AppState::default();
        let Ok(dt) = DeltaTime::new(1.0 / 60.0) else {
            return Err(TestCaseError::fail("invalid dt"));
        };
        for (param, value) in [
            (VrcftParam::EyeLeftX, eye_x),
            (VrcftParam::EyeRightX, eye_x),
            (VrcftParam::EyeY, eye_y),
            (VrcftParam::JawOpen, jaw),
        ] {
            (state, _) = reduce(&state, AppEvent::SetVrcftParam { param, value });
        }
        for _ in 0..ticks {
            (state, _) = reduce(&state, AppEvent::Tick(dt));
        }
        let settled_left = state.motion.left_eye_rotation;
        let settled_right = state.motion.right_eye_rotation;
        let settled_emotion = state.expression.current_emotion_weight.get();
        for _ in 0..10 {
            (state, _) = reduce(&state, AppEvent::Tick(dt));
        }
        prop_assert!(state.motion.left_eye_rotation.is_normalized());
        prop_assert!(state.motion.right_eye_rotation.is_normalized());
        prop_assert!((state.motion.left_eye_rotation.dot(settled_left).abs() - 1.0).abs() < 1e-3);
        prop_assert!((state.motion.right_eye_rotation.dot(settled_right).abs() - 1.0).abs() < 1e-3);
        prop_assert!((state.expression.current_emotion_weight.get() - settled_emotion).abs() < 1e-4);
    }
}
