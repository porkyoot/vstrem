//! Pure projection of [`StoryFixtureState`] into [`crate::templates::StudioViewProps`].

use vstrem_domain::{
    AppState, ArkitBlendshape, BoneGizmoMode, FaceCameraSource, PipeWireTransportMode,
    SphericalDirection,
};

use super::fixtures::StoryFixtureState;
use crate::templates::StudioViewProps;

impl StoryFixtureState {
    fn build_staged_fixture_app(&self, live: &AppState) -> AppState {
        let mut st = live.clone();
        st.wind.enabled = self.switch_checked;
        st.wind.periodic_gusts = self.switch_checked;
        st.wind.speed = self.slider_value;
        st.wind.gust_strength = self.live_wave_value;
        st.wind.gust_peak = self.threshold_rule.threshold;
        st.wind.gust_interval = self.slider_value;
        st.wind.spring_stiffness_scale = self.slider_value;
        st.wind.spring_damping = self.live_wave_value;
        st.wind.gravity_scale = self.threshold_rule.threshold;
        st.mtoon = self.mtoon;
        st.particle_preset = self.particles.clone();
        st.system = self.system;
        if self.selected_segment % 2 == 1 {
            st.tracking_tuning.camera_source = FaceCameraSource::Vmc;
            st.tracking_tuning.bone_gizmo_mode = BoneGizmoMode::Translate;
        }
        st
    }

    /// Projects this Storybook fixture into a pure production-compatible [`StudioViewProps`].
    #[must_use]
    pub fn as_view_props(&self) -> StudioViewProps {
        let mut live = AppState::default();
        if self.live_detected {
            live.expression
                .tracked_blendshapes
                .set(ArkitBlendshape::BrowInnerUp, self.live_wave_value);
        }
        let st = self.build_staged_fixture_app(&live);
        let pw = if self.shell.virtual_camera_enabled {
            PipeWireTransportMode::CpuShmRgba
        } else {
            PipeWireTransportMode::Disconnected
        };
        let mut p =
            StudioViewProps::from_app_state(&live, &st, &self.shell, self.staged_diff_count)
                .with_fps(self.fps)
                .with_pipewire_mode(pw);
        p.threshold_rule = self.threshold_rule;
        p.selected_notch = self.selected_notch;
        p.live.camera_zoom = self.slider_value;
        p.live.auto_screen_sync = self.switch_checked;
        p.orbital_direction = self.orbital_direction;
        p.live_wind_strength = self.slider_value;
        p.live_key_light_strength = self.slider_value;
        p.key_light_direction = SphericalDirection::new(-0.65, 0.55);
        p.key_light_strength = self.slider_value;
        p.ambient_fill_power = self.live_wave_value;
        p.lighting_source_index = self.selected_segment % 2;
        p.live_color = self.live_color;
        p.staged_color = self.staged_color;
        p.spring = self.spring;
        p
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{BoneGizmoMode, FaceCameraSource, PipeWireTransportMode};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use crate::storybook::{StoryFixtureState, StoryPreset};

    #[test]
    fn projects_story_fixture_to_view_props_honestly() -> Result<(), vstrem_tokens::TokenError> {
        let (palettes, dims) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &palettes, &dims);
        fix.selected_segment = 1;
        fix.shell.virtual_camera_enabled = true;
        let props = fix.as_view_props();
        assert_eq!(props.tracking.camera_source, FaceCameraSource::Vmc);
        assert_eq!(props.tracking.bone_gizmo_mode, BoneGizmoMode::Translate);
        assert_eq!(
            props.telemetry.pipewire_mode,
            PipeWireTransportMode::CpuShmRgba
        );
        Ok(())
    }
}
