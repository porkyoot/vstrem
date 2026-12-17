//! Declarative composition for Destination 4 — `Ambiance` (`screen-10-ambiance-cielab-lighting`).

use vstrem_domain::{AmbianceSubView, StudioRoute};
use vstrem_i18n::{AmbianceI18nKey, I18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_ambiance_env::ambiance_subnav;
use super::pages_batch_b_helpers::{exclusive_group, seg_item};
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::slider_h;
use crate::molecules::SegmentedItem;
use crate::organisms::{CielabRadialColorPicker, OrbitalDirectionSphere, StageOverlayMode};
use crate::roles::{IconGlyph, InteractionState, WidgetId};
use crate::tree::LayoutNode;

const fn akey(k: AmbianceI18nKey) -> I18nKey {
    I18nKey::Ambiance(k)
}

const LIGHT_SOURCES: &[SegmentedItem] = &[
    seg_item(
        6002,
        akey(AmbianceI18nKey::LightSourceFixedCielab),
        IconGlyph::Light,
    ),
    seg_item(
        6003,
        akey(AmbianceI18nKey::LightSourceAutoScreen),
        IconGlyph::AspectRatio,
    ),
];

fn screen_10_inspector(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    vec![
        exclusive_group(6001, LIGHT_SOURCES, fixture.selected_segment),
        LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
            id: WidgetId(6004),
            live_color: fixture.live_color,
            staged_color: fixture.staged_color,
            state,
        }),
        slider_h(
            6006,
            akey(AmbianceI18nKey::LightMainKeyStrength),
            fixture.slider_value,
            state,
        ),
        slider_h(
            6007,
            akey(AmbianceI18nKey::LightAmbientFillPower),
            fixture.live_wave_value,
            state,
        ),
    ]
}

/// Declaratively composes `screen-10-ambiance-cielab-lighting` inside `ShellLayout`.
#[must_use]
pub fn build_screen_10_ambiance_cielab_lighting(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let light_dir_sphere = LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
        id: WidgetId(6005),
        label: I18nKey::OrbitalSphereRole,
        direction: fixture.orbital_direction,
        state,
    });
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::Ambiance(AmbianceSubView::CielabLighting),
            inspector_title: akey(AmbianceI18nKey::TabCielabLighting),
            inspector_children: screen_10_inspector(fixture, state),
            top_tabs: Some(ambiance_subnav(AmbianceSubView::CielabLighting, state)),
            stage_overlay: StageOverlayMode::CielabLightRay,
            stage_pods: vec![light_dir_sphere],
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_10_ambiance_cielab_lighting;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn screen_10_couples_cielab_picker_and_light_direction_sphere()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let solved = solve_layout(
            &build_screen_10_ambiance_cielab_lighting(&fix, None),
            &d,
            1440,
            900,
        )?;
        assert_eq!(solved.surfaces.len(), 1);
        let has_picker = solved.controls.iter().any(|c| c.id.0 == 6004);
        let has_sphere = solved.controls.iter().any(|c| c.id.0 == 6005);
        assert!(has_picker && has_sphere);
        Ok(())
    }
}
