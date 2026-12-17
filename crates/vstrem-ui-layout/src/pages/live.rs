//! Declarative composition for `screen-01-live-studio` (Destination 1 — `Live Studio`).

use vstrem_domain::StudioRoute;
use vstrem_i18n::{I18nKey, PageI18nKey};

use super::live_pods::{build_bottom_stage_bar, build_live_toolbars, row_box};
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::molecules::{SliderKind, SliderMolecule};
use crate::organisms::{CielabRadialColorPicker, OrbitalDirectionSphere, StageOverlayMode};
use crate::roles::{InteractionState, SurfaceRole, WidgetId};
use crate::templates::{ShellPageSpec, StudioViewProps, build_shell_layout, switch_atom};
use crate::tree::{LayoutNode, StackDirection};

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn build_env_pod(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(5130),
        direction: StackDirection::Column,
        surface: SurfaceRole::FloatingToolbar,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(4.0)
            .with_responsive(false),
        children: vec![
            switch_atom(
                5134,
                pkey(PageI18nKey::LiveAutoScreenSync),
                props.switch_checked,
                state,
            ),
            LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
                id: WidgetId(5133),
                live_color: props.live_color,
                staged_color: props.staged_color,
                state,
            }),
        ],
    }
}

fn build_live_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let (presets, fx) = build_live_toolbars(state);
    let camera_row = row_box(
        5150,
        SurfaceRole::FloatingToolbar,
        vec![
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(5152),
                label: I18nKey::OrbitalElevationLabel,
                direction: props.orbital_direction,
                state,
            }),
            LayoutNode::Slider(SliderMolecule {
                id: WidgetId(5153),
                label: pkey(PageI18nKey::LiveCameraZoom),
                kind: SliderKind::VrStepperVertical {
                    value: props.slider_value,
                },
                state,
                scroll_wheel_first: true,
            }),
        ],
    );
    vec![
        presets,
        switch_atom(
            5111,
            pkey(PageI18nKey::LivePropHeadphones),
            props.switch_checked,
            state,
        ),
        switch_atom(5112, pkey(PageI18nKey::LivePropMic), true, state),
        switch_atom(5113, pkey(PageI18nKey::LivePropGlasses), false, state),
        fx,
        camera_row,
        build_env_pod(props, state),
    ]
}

/// Declaratively composes `screen-01-live-studio` inside `ShellLayout`.
#[must_use]
pub fn build_screen_01_live_studio(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::LiveStudio,
            inspector_title: pkey(PageI18nKey::ScreenLiveStudio),
            inspector_children: build_live_inspector(props, state),
            top_tabs: None,
            stage_overlay: StageOverlayMode::DirectOnAir,
            stage_pods: vec![],
            stage_bottom: Some(build_bottom_stage_bar(props, state)),
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_01_live_studio;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_01_live_studio_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        let solved = solve_layout(&build_screen_01_live_studio(&fix, None), &d, 1440, 900)?;
        assert!(solved.controls.len() >= 10);
        Ok(())
    }
}
