//! Declarative composition for Destination 4 — `Ambiance` (`screen-09-ambiance-wind`).

use vstrem_domain::AmbianceSubView;
use vstrem_i18n::{AmbianceI18nKey, I18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_batch_b_helpers::{seg_item, subnav_group};
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{self as w, BtnSpec};
use crate::{
    molecules::SegmentedItem,
    organisms::StageOverlayMode,
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState, WidgetId},
    tree::LayoutNode,
};

const fn akey(k: AmbianceI18nKey) -> I18nKey {
    I18nKey::Ambiance(k)
}

const AMBIANCE_TABS: &[SegmentedItem] = &[
    seg_item(5041, akey(AmbianceI18nKey::TabWind), IconGlyph::Wind),
    seg_item(
        5042,
        akey(AmbianceI18nKey::TabCielabLighting),
        IconGlyph::Light,
    ),
    seg_item(
        5043,
        akey(AmbianceI18nKey::TabMToonShader),
        IconGlyph::Ambiance,
    ),
];

/// Shared 3-segment `ExclusiveConnectedButtonGroup` sub-navigation for Destination 4 (`Ambiance`).
#[must_use]
pub fn ambiance_subnav(active: AmbianceSubView, state: InteractionState) -> LayoutNode {
    let idx = match active {
        AmbianceSubView::Wind => 0,
        AmbianceSubView::CielabLighting => 1,
        AmbianceSubView::MToonShader => 2,
    };
    subnav_group(5040, AMBIANCE_TABS, idx, state)
}

fn gust_controls(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    vec![
        w::switch_atom(
            5907,
            akey(AmbianceI18nKey::WindPeriodicGusts),
            fixture.switch_checked,
            state,
        ),
        w::slider_h(
            5908,
            akey(AmbianceI18nKey::WindGustPeak),
            fixture.threshold_rule.threshold,
            state,
        ),
        w::slider_h(
            5909,
            akey(AmbianceI18nKey::WindGustInterval),
            fixture.slider_value,
            state,
        ),
    ]
}

fn screen_09_inspector(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    let wind_header = w::inspector_row(
        5902,
        8.0,
        vec![
            w::switch_atom(
                5903,
                akey(AmbianceI18nKey::WindEnableStudio),
                fixture.switch_checked,
                state,
            ),
            LayoutNode::OrbitalDirectionSphere(crate::organisms::OrbitalDirectionSphere {
                id: WidgetId(5904),
                label: I18nKey::OrbitalSphereRole,
                direction: fixture.orbital_direction,
                state,
            }),
        ],
    );
    let mut nodes = vec![
        LayoutNode::TelemetryBadge(crate::atoms::TelemetryBadge {
            id: WidgetId(5901),
            label: akey(AmbianceI18nKey::WindSandboxBanner),
            value_text: format!("{} Δ", fixture.staged_diff_count),
            value_template: None,
            active: fixture.staged_diff_count > 0,
        }),
        wind_header,
        w::slider_h(
            5905,
            akey(AmbianceI18nKey::WindBaseStrength),
            fixture.slider_value,
            state,
        ),
        w::slider_h(
            5906,
            akey(AmbianceI18nKey::WindTurbulence),
            fixture.live_wave_value,
            state,
        ),
    ];
    nodes.extend(gust_controls(fixture, state));
    nodes
}

/// Declaratively composes `screen-09-ambiance-wind` inside `ShellLayout`.
#[must_use]
pub fn build_screen_09_ambiance_wind(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let impulse = BtnSpec {
        id: 5910,
        label: akey(AmbianceI18nKey::WindFireManualGust),
        icon: IconGlyph::Wind,
        variant: DecoratorButtonVariant::TertiaryExpressive,
    };
    let spec = ShellPageSpec {
        route: vstrem_domain::StudioRoute::Ambiance(AmbianceSubView::Wind),
        inspector_title: akey(AmbianceI18nKey::TabWind),
        inspector_children: screen_09_inspector(fixture, state),
        top_tabs: Some(ambiance_subnav(AmbianceSubView::Wind, state)),
        stage_overlay: StageOverlayMode::WindStreamlines,
        stage_pods: vec![w::dec_btn(impulse, state)],
        stage_bottom: None,
    };
    build_shell_layout(fixture, state, spec)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::AmbianceSubView;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{ambiance_subnav, build_screen_09_ambiance_wind};
    use crate::{
        roles::InteractionState,
        storybook::fixtures::{StoryFixtureState, StoryPreset},
        taffy_solve::solve_layout,
        tree::LayoutNode,
    };

    #[test]
    fn screen_09_wind_sandbox_tracks_staged_banner_and_subnav()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let clean = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let staged = StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &p, &d);
        let s_clean = solve_layout(&build_screen_09_ambiance_wind(&clean, None), &d, 1440, 900)?;
        let s_staged = solve_layout(&build_screen_09_ambiance_wind(&staged, None), &d, 1440, 900)?;
        assert!(s_staged.controls.len() > s_clean.controls.len());
        assert!(s_staged.controls.iter().any(|c| c.id.0 == 5904));
        assert!(s_staged.controls.iter().any(|c| c.id.0 == 5908));
        let tab_indices: Vec<usize> = [
            AmbianceSubView::Wind,
            AmbianceSubView::CielabLighting,
            AmbianceSubView::MToonShader,
        ]
        .into_iter()
        .filter_map(
            |sub| match ambiance_subnav(sub, InteractionState::Resting) {
                LayoutNode::SegmentedGroup(g) => Some(g.selected_index),
                _ => None,
            },
        )
        .collect();
        assert_eq!(tab_indices, [0, 1, 2]);
        Ok(())
    }
}
