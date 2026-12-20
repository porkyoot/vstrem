//! Subsystem structural diff helpers (`WindPhysicsState`, `LightingState`, `MToonShaderParams`).

use vstrem_domain::{LightingState, MToonShaderParams, WindPhysicsState};

use super::stage_diff::{StageDiff, f32_eq};

impl StageDiff for WindPhysicsState {
    fn diff_count(&self, other: &Self) -> usize {
        let checks = [
            self.enabled != other.enabled,
            self.periodic_gusts != other.periodic_gusts,
            !f32_eq(self.direction_rad, other.direction_rad),
            self.speed != other.speed,
            self.gust_strength != other.gust_strength,
            self.gust_peak != other.gust_peak,
            self.gust_interval != other.gust_interval,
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
        LightingState, MToonShaderParams, ShaderPipelineMode, UnitFloat, WindPhysicsState,
    };

    use super::StageDiff;

    #[test]
    fn subsystem_stage_diffs_count_wind_lighting_and_mtoon_changes() {
        let w1 = WindPhysicsState::default();
        let mut w2 = w1;
        w2.direction_rad = 1.25;
        w2.periodic_gusts = false;
        assert_eq!(w1.diff_count(&w2), 2);

        let l1 = LightingState::default();
        let mut l2 = l1.clone();
        l2.ambient_intensity = UnitFloat::ONE;
        assert_eq!(l1.diff_count(&l2), 1);

        let m1 = MToonShaderParams::default();
        let m2 = MToonShaderParams {
            pipeline: ShaderPipelineMode::Unlit,
            outline_width: UnitFloat::ONE,
            emissive_multiplier: 2.0,
            ..m1
        };
        assert_eq!(m1.diff_count(&m2), 3);
    }
}
