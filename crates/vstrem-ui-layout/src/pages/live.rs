//! Declarative composition for `screen-01-live-studio` (Destination 1 — `Live Studio`).

use vstrem_domain::StudioRoute;
use vstrem_i18n::{I18nKey, PageI18nKey};

use super::live_pods::{
    build_camera_presets_grid, build_camera_vertical_pod, build_env_pod, build_fx_pads_grid,
    build_telemetry_chip,
};
use crate::organisms::StageOverlayMode;
use crate::roles::InteractionState;
use crate::templates::{
    ShellPageSpec, StageOverlaySlots, StudioViewProps, aspect_ratio_bar, build_shell_layout,
    switch_atom, tonal_module_card,
};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn build_live_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let props_card = tonal_module_card(
        5110,
        vec![
            switch_atom(
                5111,
                pkey(PageI18nKey::LivePropHeadphones),
                props.switch_checked,
                state,
            ),
            switch_atom(5112, pkey(PageI18nKey::LivePropMic), true, state),
            switch_atom(5113, pkey(PageI18nKey::LivePropGlasses), false, state),
        ],
    );
    vec![
        build_camera_presets_grid(),
        props_card,
        build_fx_pads_grid(),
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
            stage_overlay: StageOverlayMode::DirectOnAir,
            overlays: StageOverlaySlots {
                top_left: Some(build_env_pod(props, state)),
                top_right: Some(build_telemetry_chip()),
                right_center: Some(build_camera_vertical_pod(props, state)),
                bottom_center: Some(aspect_ratio_bar(props.selected_notch, state)),
            },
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
        let solved = solve_layout(&build_screen_01_live_studio(&fix, None), &d, 1600, 1000)?;
        assert!(solved.controls.len() >= 15);
        Ok(())
    }
}
