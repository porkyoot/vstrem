//! Pure studio parameter handlers (`MToon`, bone offsets with `L <-> R` mirror, `SpringBone` groups, Ghost-Thresholds).

use vstrem_domain::{AppEvent, AppState, HumanoidBone, SymmetricBoneOffset};

use crate::tracking_tuning;

const SAGITTAL_PAIRS: &[(HumanoidBone, HumanoidBone)] = &[
    (HumanoidBone::LeftShoulder, HumanoidBone::RightShoulder),
    (HumanoidBone::LeftUpperArm, HumanoidBone::RightUpperArm),
    (HumanoidBone::LeftLowerArm, HumanoidBone::RightLowerArm),
    (HumanoidBone::LeftHand, HumanoidBone::RightHand),
    (HumanoidBone::LeftUpperLeg, HumanoidBone::RightUpperLeg),
    (HumanoidBone::LeftLowerLeg, HumanoidBone::RightLowerLeg),
    (HumanoidBone::LeftFoot, HumanoidBone::RightFoot),
    (HumanoidBone::LeftEye, HumanoidBone::RightEye),
];

/// Applies a studio configuration [`AppEvent`] to [`AppState`], returning `Some(event)` if unhandled.
pub(crate) fn apply_event(state: &mut AppState, event: AppEvent) -> Option<AppEvent> {
    match event {
        AppEvent::SetMToonParams(mtoon) => state.mtoon = mtoon,
        AppEvent::SetBoneOffset(offset) => apply_bone_offset(state, offset),
        AppEvent::SelectBoneOffset(bone) => state.tracking_tuning.selected_bone = bone,
        AppEvent::ResetBoneOffset(bone) => reset_bone_offset(state, bone),
        AppEvent::ResetAllBoneOffsets => state.bone_offsets.clear(),
        AppEvent::SetSpringGroups(groups) => state.spring_groups = groups,
        AppEvent::SetExpressionThreshold { preset, rule } => {
            state.expression_thresholds.insert(preset, rule);
        }
        other => return tracking_tuning::apply_event(state, other),
    }
    None
}

fn apply_bone_offset(state: &mut AppState, offset: SymmetricBoneOffset) {
    state.tracking_tuning.selected_bone = offset.bone;
    state.tracking_tuning.bone_mirror_symmetry = offset.mirror_symmetry;
    state.bone_offsets.insert(offset.bone, offset);
    if offset.mirror_symmetry
        && let Some(twin) = sagittal_twin(offset.bone)
    {
        state.bone_offsets.insert(
            twin,
            SymmetricBoneOffset {
                bone: twin,
                euler_offset_rad: offset.mirrored_euler_rad(),
                mirror_symmetry: true,
            },
        );
    }
}

fn reset_bone_offset(state: &mut AppState, bone: HumanoidBone) {
    state.bone_offsets.remove(&bone);
    if state.tracking_tuning.bone_mirror_symmetry
        && let Some(twin) = sagittal_twin(bone)
    {
        state.bone_offsets.remove(&twin);
    }
}

/// Returns the sagittal-plane mirrored twin of `bone` (`Left* <-> Right*`), if any.
#[must_use]
pub fn sagittal_twin(bone: HumanoidBone) -> Option<HumanoidBone> {
    for &(left, right) in SAGITTAL_PAIRS {
        if bone == left {
            return Some(right);
        }
        if bone == right {
            return Some(left);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use vstrem_domain::{
        AppEvent, AppState, EmotionPreset, GhostThreshold, HumanoidBone, MToonShaderParams,
        ShaderPipelineMode, SymmetricBoneOffset, ThresholdComparator, UnitFloat,
    };

    use super::apply_event;

    #[test]
    fn studio_events_mirror_bones_and_update_mtoon_and_thresholds() {
        let mut state = AppState::default();
        let mtoon = MToonShaderParams {
            pipeline: ShaderPipelineMode::LilToonStyle,
            ..MToonShaderParams::default()
        };
        assert!(apply_event(&mut state, AppEvent::SetMToonParams(mtoon)).is_none());
        assert_eq!(state.mtoon.pipeline, ShaderPipelineMode::LilToonStyle);

        let offset = SymmetricBoneOffset {
            bone: HumanoidBone::LeftUpperArm,
            euler_offset_rad: Vec3::new(0.1, 0.2, -0.3),
            mirror_symmetry: true,
        };
        assert!(apply_event(&mut state, AppEvent::SetBoneOffset(offset)).is_none());
        assert_eq!(
            state
                .bone_offsets
                .get(&HumanoidBone::RightUpperArm)
                .map(|b| b.euler_offset_rad),
            Some(Vec3::new(0.1, -0.2, 0.3))
        );

        let rule = GhostThreshold {
            comparator: ThresholdComparator::GreaterOrEqual,
            threshold: UnitFloat::clamped(0.6),
            disable_blink_while_active: true,
        };
        assert!(
            apply_event(
                &mut state,
                AppEvent::SetExpressionThreshold {
                    preset: EmotionPreset::Happy,
                    rule,
                }
            )
            .is_none()
        );
        assert_eq!(
            state.expression_thresholds.get(&EmotionPreset::Happy),
            Some(&rule)
        );
    }

    #[test]
    fn bone_selection_and_reset_events_clear_selected_and_all_offsets() {
        let mut state = AppState::default();
        let offset = SymmetricBoneOffset {
            bone: HumanoidBone::LeftUpperArm,
            euler_offset_rad: Vec3::new(0.1, 0.2, -0.3),
            mirror_symmetry: true,
        };
        assert!(apply_event(&mut state, AppEvent::SetBoneOffset(offset)).is_none());
        assert!(
            apply_event(
                &mut state,
                AppEvent::SelectBoneOffset(HumanoidBone::LeftLowerArm)
            )
            .is_none()
        );
        assert_eq!(
            state.tracking_tuning.selected_bone,
            HumanoidBone::LeftLowerArm
        );
        assert!(
            apply_event(
                &mut state,
                AppEvent::ResetBoneOffset(HumanoidBone::LeftUpperArm)
            )
            .is_none()
        );
        assert!(state.bone_offsets.is_empty());

        assert!(apply_event(&mut state, AppEvent::SetBoneOffset(offset)).is_none());
        assert_eq!(state.bone_offsets.len(), 2);
        assert!(apply_event(&mut state, AppEvent::ResetAllBoneOffsets).is_none());
        assert!(state.bone_offsets.is_empty());
    }
}
