//! Declarative composition for Destination 4 — `Ambiance` (`screen-09-ambiance-wind`).

use vstrem_domain::AmbianceSubView;
use vstrem_i18n::{AmbianceI18nKey, I18nKey};

use crate::templates::StudioViewProps;
use crate::templates::{self as w, BtnSpec};
use crate::templates::{ShellPageSpec, StageOverlaySlots, build_shell_layout};
use crate::templates::{seg_item, subnav_group};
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

fn gust_controls(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    vec![
        w::switch_atom(
            5907,
            akey(AmbianceI18nKey::WindPeriodicGusts),
            props.wind.periodic_gusts,
            state,
        ),
        w::slider_h(
            5908,
            akey(AmbianceI18nKey::WindGustPeak),
            props.wind.gust_peak,
            state,
        ),
        w::slider_h(
            5909,
            akey(AmbianceI18nKey::WindGustInterval),
            props.wind.gust_interval,
            state,
        ),
    ]
}

fn screen_09_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let wind_header = w::inspector_row(
        5902,
        8.0,
        vec![
            w::switch_atom(
                5903,
                akey(AmbianceI18nKey::WindEnableStudio),
                props.wind.enabled,
                state,
            ),
            LayoutNode::OrbitalDirectionSphere(crate::organisms::OrbitalDirectionSphere {
                id: WidgetId(5904),
                label: I18nKey::OrbitalSphereRole,
                direction: props.orbital_direction,
                variant: crate::organisms::OrbitalSphereVariant::Full,
                icon: Some(IconGlyph::Wind),
                rotary_value: None,
                state,
            }),
        ],
    );
    let mut nodes = vec![
        w::badge(
            5901,
            akey(AmbianceI18nKey::WindSandboxBanner),
            format!("{} Δ", props.staged_diff_count),
            props.staged_diff_count > 0,
        ),
        wind_header,
        w::slider_h(
            5905,
            akey(AmbianceI18nKey::WindBaseStrength),
            props.wind.base_strength,
            state,
        ),
        w::slider_h(
            5906,
            akey(AmbianceI18nKey::WindTurbulence),
            props.wind.turbulence,
            state,
        ),
    ];
    nodes.extend(gust_controls(props, state));
    nodes
}

/// Declaratively composes `screen-09-ambiance-wind` inside `ShellLayout`.
#[must_use]
pub fn build_screen_09_ambiance_wind(
    props: &StudioViewProps,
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
        inspector_children: screen_09_inspector(props, state),
        stage_overlay: StageOverlayMode::WindStreamlines,
        overlays: StageOverlaySlots {
            top_left: Some(ambiance_subnav(AmbianceSubView::Wind, state)),
            top_right: None,
            right_center: None,
            bottom_center: Some(w::dec_btn(impulse, state)),
        },
    };
    build_shell_layout(props, state, spec)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::AmbianceSubView;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{ambiance_subnav, build_screen_09_ambiance_wind};
    use crate::{
        roles::InteractionState, taffy_solve::solve_layout, templates::StudioViewProps,
        tree::LayoutNode,
    };

    #[test]
    fn screen_09_wind_sandbox_tracks_staged_banner_and_subnav()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let clean = StudioViewProps::default_with_tokens(&p, &d);
        let mut staged = clean.clone();
        staged.staged_diff_count = 3;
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
