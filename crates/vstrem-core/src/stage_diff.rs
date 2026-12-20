//! Pure structural difference counter (`StageDiff`) for Safe-Stream Staging (`BroadcastStore`).

use glam::{Quat, Vec3};
use vstrem_domain::{
    AppState, ExpressionState, LightingState, MToonShaderParams, MotionState, StageCameraState,
    UnifiedFacialState, WindPhysicsState,
};

/// Pure structural difference counter used by [`super::BroadcastStore`] to drive `StagingCommitBar`.
pub trait StageDiff {
    /// Returns the number of logical fields/subsystems that differ between `self` and `other`.
    fn diff_count(&self, other: &Self) -> usize;
}

const fn norm_f32_bits(value: f32) -> u32 {
    if value == 0.0 {
        0.0_f32.to_bits()
    } else {
        value.to_bits()
    }
}

const fn f32_eq(a: f32, b: f32) -> bool {
    norm_f32_bits(a) == norm_f32_bits(b)
}

const fn vec3_eq(a: Vec3, b: Vec3) -> bool {
    f32_eq(a.x, b.x) && f32_eq(a.y, b.y) && f32_eq(a.z, b.z)
}

fn quat_eq(a: Quat, b: Quat) -> bool {
    f32_eq(a.x, b.x) && f32_eq(a.y, b.y) && f32_eq(a.z, b.z) && f32_eq(a.w, b.w)
}

fn camera_differs(a: &StageCameraState, b: &StageCameraState) -> bool {
    !f32_eq(a.yaw_rad, b.yaw_rad)
        || !f32_eq(a.pitch_rad, b.pitch_rad)
        || !f32_eq(a.distance, b.distance)
        || !vec3_eq(a.target, b.target)
        || a.fov != b.fov
        || a.projection != b.projection
        || a.aspect_ratio != b.aspect_ratio
        || a.active_preset != b.active_preset
        || a.presets != b.presets
}

fn motion_differs(a: &MotionState, b: &MotionState) -> bool {
    !f32_eq(a.breathing_rate_hz, b.breathing_rate_hz)
        || a.breathing_amplitude != b.breathing_amplitude
        || !quat_eq(a.calibration.inv_rotation, b.calibration.inv_rotation)
        || !vec3_eq(a.calibration.ref_position, b.calibration.ref_position)
        || !f32_eq(a.osc_timeout_s, b.osc_timeout_s)
        || a.osc_status != b.osc_status
        || !quat_eq(a.raw_head_rotation, b.raw_head_rotation)
        || !vec3_eq(a.raw_root_position, b.raw_root_position)
}

fn expression_differs(a: &ExpressionState, b: &ExpressionState) -> bool {
    a.tracked_blendshapes != b.tracked_blendshapes
        || a.available_morph_mask != b.available_morph_mask
        || a.emotion != b.emotion
        || a.emotion_weight != b.emotion_weight
        || a.auto_blink != b.auto_blink
        || a.tracking_timeout_ms != b.tracking_timeout_ms
        || a.wink != b.wink
}

fn facial_differs(a: &UnifiedFacialState, b: &UnifiedFacialState) -> bool {
    a.profile != b.profile
        || a.saccades_enabled != b.saccades_enabled
        || a.eyelid_coupling != b.eyelid_coupling
        || a.capability != b.capability
        || a.protocol != b.protocol
}

impl StageDiff for AppState {
    fn diff_count(&self, other: &Self) -> usize {
        let checks = [
            self.avatar_path != other.avatar_path,
            self.reduced_motion != other.reduced_motion,
            camera_differs(&self.camera, &other.camera),
            motion_differs(&self.motion, &other.motion),
            expression_differs(&self.expression, &other.expression),
            facial_differs(&self.facial, &other.facial),
            self.wind.diff_count(&other.wind) > 0,
            self.lighting.diff_count(&other.lighting) > 0,
            self.props != other.props,
            self.peripheral_rig.mode_override != other.peripheral_rig.mode_override,
            self.pointer.mode != other.pointer.mode,
            self.system != other.system,
            self.mtoon.diff_count(&other.mtoon) > 0,
            self.bone_offsets != other.bone_offsets,
            self.spring_groups != other.spring_groups,
            self.expression_thresholds != other.expression_thresholds,
            tracking_tuning_differs(&self.tracking_tuning, &other.tracking_tuning),
            self.particle_preset != other.particle_preset,
        ];
        checks.into_iter().filter(|changed| *changed).count()
    }
}

fn tracking_tuning_differs(
    a: &vstrem_domain::TrackingTuning,
    b: &vstrem_domain::TrackingTuning,
) -> bool {
    a.osc_channels != b.osc_channels
        || a.kalman_smoothing != b.kalman_smoothing
        || a.gaze_mode != b.gaze_mode
        || !f32_eq(a.transition_stiffness, b.transition_stiffness)
        || !f32_eq(a.transition_damping, b.transition_damping)
        || a.selected_bone != b.selected_bone
        || a.bone_mirror_symmetry != b.bone_mirror_symmetry
        || a.transition_loop_active != b.transition_loop_active
        || !vec3_eq(a.gaze_target, b.gaze_target)
}

impl StageDiff for WindPhysicsState {
    fn diff_count(&self, other: &Self) -> usize {
        let checks = [
            self.enabled != other.enabled,
            !f32_eq(self.direction_rad, other.direction_rad),
            self.speed != other.speed,
            self.gust_strength != other.gust_strength,
            self.spring_damping != other.spring_damping,
            self.spring_stiffness_scale != other.spring_stiffness_scale,
            self.gravity_scale != other.gravity_scale,
        ];
        checks.into_iter().filter(|changed| *changed).count()
    }
}

impl StageDiff for LightingState {
    fn diff_count(&self, other: &Self) -> usize {
        let checks = [
            self.ambient_color != other.ambient_color,
            self.ambient_intensity != other.ambient_intensity,
            self.key_light != other.key_light,
            self.fill_light != other.fill_light,
            self.rim_light != other.rim_light,
            self.screen_sync != other.screen_sync,
        ];
        checks.into_iter().filter(|changed| *changed).count()
    }
}

impl StageDiff for MToonShaderParams {
    fn diff_count(&self, other: &Self) -> usize {
        let checks = [
            self.pipeline != other.pipeline,
            self.shade_toony != other.shade_toony,
            self.shade_shift != other.shade_shift,
            self.rim_intensity != other.rim_intensity,
            self.rim_fresnel_power != other.rim_fresnel_power,
            self.rim_lift != other.rim_lift,
            self.outline_width != other.outline_width,
            !f32_eq(self.emissive_multiplier, other.emissive_multiplier),
        ];
        checks.into_iter().filter(|changed| *changed).count()
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{
        AppState, LightingState, MToonShaderParams, ShaderPipelineMode, UnitFloat, WindPhysicsState,
    };

    use super::StageDiff;

    #[test]
    fn stage_diff_counts_changed_fields_and_normalizes_signed_zero() {
        let a = AppState::default();
        let mut b = a.clone();
        b.reduced_motion = true;
        b.wind.enabled = true;
        b.system.osc_in_port = 39_540;
        assert_eq!(a.diff_count(&a), 0);
        assert_eq!(a.diff_count(&b), 3);
        let mut proj = a.clone();
        proj.camera.projection = proj.camera.projection.toggle();
        assert_eq!(a.diff_count(&proj), 1);

        let mut neg_zero = a.clone();
        neg_zero.wind.direction_rad = -0.0;
        assert_eq!(a.diff_count(&neg_zero), 0);

        let mut mtoon_pos = MToonShaderParams {
            emissive_multiplier: 0.0,
            ..MToonShaderParams::default()
        };
        let mut mtoon_neg = mtoon_pos;
        mtoon_neg.emissive_multiplier = -0.0;
        assert_eq!(mtoon_pos.diff_count(&mtoon_neg), 0);
        mtoon_pos.emissive_multiplier = 1.0;
        assert_eq!(mtoon_pos.diff_count(&mtoon_neg), 1);

        let w1 = WindPhysicsState::default();
        let mut w2 = w1;
        w2.direction_rad = 1.25;
        assert_eq!(w1.diff_count(&w2), 1);

        let l1 = LightingState::default();
        let mut l2 = l1.clone();
        l2.ambient_intensity = UnitFloat::ONE;
        assert_eq!(l1.diff_count(&l2), 1);

        let m1 = MToonShaderParams::default();
        let mut m2 = m1;
        m2.pipeline = ShaderPipelineMode::Unlit;
        m2.emissive_multiplier = 2.0;
        assert_eq!(m1.diff_count(&m2), 2);
    }

    #[test]
    fn stage_diff_counts_every_tracking_tuning_field() {
        let base = AppState::default();
        let cases: [fn(&mut AppState); 9] = [
            |s| {
                s.tracking_tuning.osc_channels = s
                    .tracking_tuning
                    .osc_channels
                    .toggle(vstrem_domain::OscChannel::Body);
            },
            |s| s.tracking_tuning.kalman_smoothing = UnitFloat::ONE,
            |s| s.tracking_tuning.gaze_mode = vstrem_domain::GazeMode::Cursor,
            |s| s.tracking_tuning.transition_stiffness = 500.0,
            |s| s.tracking_tuning.transition_damping = 0.5,
            |s| s.tracking_tuning.selected_bone = vstrem_domain::HumanoidBone::Head,
            |s| s.tracking_tuning.bone_mirror_symmetry = false,
            |s| s.tracking_tuning.transition_loop_active = true,
            |s| s.tracking_tuning.gaze_target.x = 0.5,
        ];
        for mutate in cases {
            let mut next = base.clone();
            mutate(&mut next);
            assert_eq!(base.diff_count(&next), 1);
        }
        let mut p = base.clone();
        p.particle_preset.emission.rate_per_sec = 42.0;
        assert_eq!(base.diff_count(&p), 1);
    }
}
