//! Persistent global `ShellLayout` template (`StudioNavRail` + `Inspector` + `Z0/Z1` `MainWorkspace`).

use vstrem_domain::StudioRoute;
use vstrem_i18n::I18nKey;

use super::props::StudioViewProps;
use super::widgets::BtnSpec;
pub use super::workspace::StageOverlaySlots;
use super::workspace::{WorkspaceSpec, build_main_workspace};
use crate::{
    layout_box::{BoxLayout, EdgeInsets},
    organisms::{StageOverlayMode, StudioNavRail},
    roles::{InteractionState, SurfaceRole, WidgetId},
    tree::{LayoutNode, StackDirection, TonalInspectorCard},
};

/// Declarative slot specification for composing a studio screen inside [`build_shell_layout`].
pub struct ShellPageSpec {
    /// Active 2-level studio route.
    pub route: StudioRoute,
    /// Localized inspector card title key.
    pub inspector_title: I18nKey,
    /// Child nodes placed inside `CollapsibleSupportingInspector`.
    pub inspector_children: Vec<LayoutNode>,
    /// 3D overlay visualization mode requested for `StageViewportSlot`.
    pub stage_overlay: StageOverlayMode,
    /// Floating `Z1` HUD overlays anchored over `MainWorkspace`.
    pub overlays: StageOverlaySlots,
}

/// Composes the global persistent M3E shell around a screen's [`ShellPageSpec`] and optional custom Z0 pane.
#[must_use]
pub fn build_shell_layout_with_workspace(
    props: &StudioViewProps,
    state: InteractionState,
    spec: ShellPageSpec,
    custom_workspace: Option<LayoutNode>,
) -> LayoutNode {
    let mut shell = props.shell;
    shell.route = spec.route;
    let mut root_children = vec![LayoutNode::StudioNavRail(StudioNavRail {
        id: WidgetId(5001),
        shell,
    })];
    let inspector_title = spec.inspector_title;
    let inspector_children = spec.inspector_children;
    if !shell.inspector_collapsed {
        root_children.push(LayoutNode::TonalInspectorCard(TonalInspectorCard {
            id: WidgetId(5002),
            title: inspector_title,
            compact: spec.route.is_direct_live(),
            children: inspector_children,
        }));
    }
    root_children.push(build_main_workspace(
        props,
        state,
        WorkspaceSpec {
            route: spec.route,
            stage_overlay: spec.stage_overlay,
            overlays: spec.overlays,
            custom_z0: custom_workspace,
        },
    ));
    LayoutNode::Box {
        id: WidgetId(5000),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::all(4.0))
            .with_gap(8.0)
            .with_responsive(false),
        children: root_children,
    }
}

/// Static route metadata for a staged configuration screen.
#[derive(Clone, Copy)]
pub struct StagedRouteMeta {
    /// Active 2-level studio route.
    pub route: StudioRoute,
    /// Localized inspector card title key.
    pub inspector_title: I18nKey,
    /// 3D overlay visualization mode requested for `StageViewportSlot`.
    pub stage_overlay: StageOverlayMode,
    /// Optional `Bottom-Center` expressive action pill.
    pub bottom_action: Option<BtnSpec>,
}

/// Dynamic sub-navigation and inspector children for [`build_staged_screen`].
pub struct StagedScreenParts {
    /// `Top-Left` `ExclusiveConnectedButtonGroup` sub-navigation bar.
    pub subnav: LayoutNode,
    /// Child nodes placed inside `CollapsibleSupportingInspector`.
    pub inspector: Vec<LayoutNode>,
}

/// Composes a staged configuration screen from static [`StagedRouteMeta`] and [`StagedScreenParts`].
#[must_use]
pub fn build_staged_screen(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
    meta: StagedRouteMeta,
    parts: StagedScreenParts,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let overlays = match meta.bottom_action {
        Some(action) => StageOverlaySlots::top_left_and_action(parts.subnav, action, state),
        None => StageOverlaySlots::top_left_only(parts.subnav),
    };
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: meta.route,
            inspector_title: meta.inspector_title,
            inspector_children: parts.inspector,
            stage_overlay: meta.stage_overlay,
            overlays,
        },
    )
}

/// Composes the global persistent M3E shell around a screen's [`ShellPageSpec`].
#[must_use]
pub fn build_shell_layout(
    props: &StudioViewProps,
    state: InteractionState,
    spec: ShellPageSpec,
) -> LayoutNode {
    build_shell_layout_with_workspace(props, state, spec, None)
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{NavDestination, StudioRoute};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{ShellPageSpec, StageOverlaySlots, StudioViewProps, build_shell_layout};
    use crate::organisms::StageOverlayMode;
    use crate::roles::InteractionState;
    use crate::taffy_solve::solve_layout;
    use crate::z_layer::ZLayer;

    fn empty_spec(route: StudioRoute) -> ShellPageSpec {
        ShellPageSpec {
            route,
            inspector_title: vstrem_i18n::I18nKey::NavLive,
            inspector_children: vec![],
            stage_overlay: StageOverlayMode::DirectOnAir,
            overlays: StageOverlaySlots::default(),
        }
    }

    #[test]
    fn shell_layout_solves_fullbleed_z0_and_bottom_right_pip_z1()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let props = StudioViewProps::default_with_tokens(&p, &d);
        let live_solved = solve_layout(
            &build_shell_layout(
                &props,
                InteractionState::Resting,
                empty_spec(StudioRoute::LiveStudio),
            ),
            &d,
            1600,
            1000,
        )?;
        let stage = live_solved
            .controls
            .iter()
            .find(|c| c.id.0 == 5011)
            .ok_or("missing stage")?;
        assert_eq!(stage.z_layer, ZLayer::StageBackground);
        assert!(stage.width >= 1160.0 && stage.height >= 990.0);
        assert!(!live_solved.controls.iter().any(|c| c.id.0 == 5022));

        let sys_solved = solve_layout(
            &build_shell_layout(
                &props,
                InteractionState::Resting,
                empty_spec(StudioRoute::default_for(NavDestination::System)),
            ),
            &d,
            1600,
            1000,
        )?;
        let pip = sys_solved
            .controls
            .iter()
            .find(|c| c.id.0 == 5022)
            .ok_or("missing pip")?;
        assert_eq!(pip.z_layer, ZLayer::Chrome);
        assert!(pip.x > 1300.0 && pip.y > 800.0);
        Ok(())
    }
}
