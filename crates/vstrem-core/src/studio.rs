//! Pure studio parameter handlers (`MToon`, bone offsets with `L <-> R` mirror, `SpringBone` groups, Ghost-Thresholds).

use vstrem_domain::{AppEvent, AppState, HumanoidBone, SymmetricBoneOffset};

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
        AppEvent::SetSpringGroups(groups) => state.spring_groups = groups,
        AppEvent::SetExpressionThreshold { preset, rule } => {
            state.expression_thresholds.insert(preset, rule);
        }
        other => return Some(other),
    }
    None
}

fn apply_bone_offset(state: &mut AppState, offset: SymmetricBoneOffset) {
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

fn sagittal_twin(bone: HumanoidBone) -> Option<HumanoidBone> {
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
}
