//! Pure structural difference counter (`StageDiff`) for Safe-Stream Staging (`BroadcastStore`).

use vstrem_domain::{AppState, LightingState, MToonShaderParams, WindPhysicsState};

/// Pure structural difference counter used by [`super::BroadcastStore`] to drive `StagingCommitBar`.
pub trait StageDiff {
    /// Returns the number of logical fields/subsystems that differ between `self` and `other`.
    fn diff_count(&self, other: &Self) -> usize;
}

impl StageDiff for AppState {
    fn diff_count(&self, other: &Self) -> usize {
        let checks = [
            self.avatar_path != other.avatar_path,
            self.reduced_motion != other.reduced_motion,
            self.camera != other.camera,
            self.motion != other.motion,
            self.expression != other.expression,
            self.facial != other.facial,
            self.wind != other.wind,
            self.lighting != other.lighting,
            self.props != other.props,
            self.stage_fx != other.stage_fx,
            self.peripheral_rig != other.peripheral_rig,
            self.pointer != other.pointer,
        ];
        checks.into_iter().filter(|changed| *changed).count()
    }
}

impl StageDiff for WindPhysicsState {
    fn diff_count(&self, other: &Self) -> usize {
        let checks = [
            self.enabled != other.enabled,
            self.direction_rad.to_bits() != other.direction_rad.to_bits(),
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
            self.emissive_multiplier.to_bits() != other.emissive_multiplier.to_bits(),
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
    fn stage_diff_counts_changed_fields_across_all_configs() {
        let a = AppState::default();
        let mut b = a.clone();
        b.reduced_motion = true;
        b.wind.enabled = true;
        assert_eq!(a.diff_count(&a), 0);
        assert_eq!(a.diff_count(&b), 2);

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
}
