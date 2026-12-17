//! Persistent global `ShellLayout` template (`StudioNavRail` + `TonalInspectorCard` + workspace).

use vstrem_domain::{PipAnchorCorner, StudioRoute};
use vstrem_i18n::I18nKey;

use super::props::StudioViewProps;
use crate::{
    layout_box::{BoxLayout, EdgeInsets},
    molecules::StagingCommitBar,
    organisms::{LivePiPMonitorFrame, StageOverlayMode, StageViewportSlot, StudioNavRail},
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
    /// Optional top sub-navigation bar (e.g. 4-segment `ExclusiveConnectedButtonGroup` for `Avatar`).
    pub top_tabs: Option<LayoutNode>,
    /// 3D overlay visualization mode requested for `StageViewportSlot`.
    pub stage_overlay: StageOverlayMode,
    /// Floating HUD pods or stage controls placed inside the inspector/chrome.
    pub stage_pods: Vec<LayoutNode>,
    /// Optional bottom stage bar (e.g. 5-stop aspect ratio slider on `LiveStudio`).
    pub stage_bottom: Option<LayoutNode>,
}

fn wrap_col_zero(id: u64, child: LayoutNode) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(id),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(0.0)
            .with_responsive(false),
        children: vec![child],
    }
}

fn build_top_bar(
    props: &StudioViewProps,
    route: StudioRoute,
    state: InteractionState,
    top_tabs: Option<LayoutNode>,
) -> Option<LayoutNode> {
    let mut items = Vec::new();
    let has_staging = !route.is_direct_live() && props.staged_diff_count > 0;
    if let Some(tabs) = top_tabs {
        items.push(if has_staging {
            wrap_col_zero(5024, tabs)
        } else {
            tabs
        });
    }
    if has_staging {
        let bar = LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(5021),
            pending_count: props.staged_diff_count,
            state,
        });
        items.push(if items.is_empty() {
            bar
        } else {
            wrap_col_zero(5023, bar)
        });
    }
    if items.is_empty() {
        return None;
    }
    if items.len() == 1 {
        return items.pop();
    }
    Some(LayoutNode::Box {
        id: WidgetId(5020),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(8.0)
            .with_responsive(false),
        children: items,
    })
}

fn build_workspace_column(
    props: &StudioViewProps,
    state: InteractionState,
    spec: ShellPageSpec,
    custom_workspace: Option<LayoutNode>,
) -> LayoutNode {
    let mut workspace_children = Vec::new();
    if let Some(top_bar) = build_top_bar(props, spec.route, state, spec.top_tabs) {
        workspace_children.push(top_bar);
    }
    if let Some(pane) = custom_workspace {
        workspace_children.push(pane);
    } else if spec.route.shows_3d_stage() {
        workspace_children.push(LayoutNode::StageViewportSlot(StageViewportSlot {
            id: WidgetId(5011),
            label: I18nKey::Page(vstrem_i18n::PageI18nKey::StageViewportRole),
            aspect_ratio: aspect_ratio_from_notch(props.selected_notch),
            overlay_mode: spec.stage_overlay,
        }));
    }
    if let Some(bottom_pod) = spec.stage_bottom {
        workspace_children.push(bottom_pod);
    }
    LayoutNode::Box {
        id: WidgetId(5003),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(8.0)
            .with_responsive(false),
        children: workspace_children,
    }
}

fn append_live_pip(
    props: &StudioViewProps,
    route: StudioRoute,
    inspector_children: &mut Vec<LayoutNode>,
) {
    if route.shows_live_pip() {
        inspector_children.push(LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
            id: WidgetId(5022),
            anchor: PipAnchorCorner::BottomRight,
            fps: props.fps,
            active: props.shell.virtual_camera_enabled,
        }));
    }
}

/// Composes the global persistent M3E shell around a screen's [`ShellPageSpec`] and optional custom right pane.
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
    let mut inspector_children = spec.inspector_children;
    inspector_children.extend(spec.stage_pods);
    append_live_pip(props, spec.route, &mut inspector_children);
    let spec_rest = ShellPageSpec {
        inspector_children: vec![],
        stage_pods: vec![],
        ..spec
    };
    if !shell.inspector_collapsed {
        root_children.push(LayoutNode::TonalInspectorCard(TonalInspectorCard {
            id: WidgetId(5002),
            title: spec_rest.inspector_title,
            compact: spec_rest.route.is_direct_live(),
            children: inspector_children,
        }));
    }
    root_children.push(build_workspace_column(
        props,
        state,
        spec_rest,
        custom_workspace,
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

/// Composes the global persistent M3E shell around a screen's [`ShellPageSpec`].
#[must_use]
pub fn build_shell_layout(
    props: &StudioViewProps,
    state: InteractionState,
    spec: ShellPageSpec,
) -> LayoutNode {
    build_shell_layout_with_workspace(props, state, spec, None)
}

const fn aspect_ratio_from_notch(notch: usize) -> f32 {
    match notch {
        0 => 21.0 / 9.0,
        2 => 4.0 / 3.0,
        3 => 1.0,
        4 => 9.0 / 16.0,
        _ => 16.0 / 9.0,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{NavDestination, StudioRoute};
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{ShellPageSpec, StudioViewProps, aspect_ratio_from_notch, build_shell_layout};
    use crate::organisms::StageOverlayMode;
    use crate::roles::InteractionState;
    use crate::tree::LayoutNode;

    #[test]
    fn shell_layout_respects_aspect_notches_and_live_pip_visibility()
    -> Result<(), vstrem_tokens::TokenError> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let props = StudioViewProps::default_with_tokens(&p, &d);
        assert!((aspect_ratio_from_notch(0) - 21.0 / 9.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(1) - 16.0 / 9.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(2) - 4.0 / 3.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(3) - 1.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(4) - 9.0 / 16.0).abs() < 1e-4);

        let spec = |route| ShellPageSpec {
            route,
            inspector_title: vstrem_i18n::I18nKey::NavLive,
            inspector_children: vec![],
            top_tabs: None,
            stage_overlay: StageOverlayMode::DirectOnAir,
            stage_pods: vec![],
            stage_bottom: None,
        };
        for (route, len) in [
            (StudioRoute::LiveStudio, 0_usize),
            (StudioRoute::default_for(NavDestination::System), 1),
        ] {
            let tree = build_shell_layout(&props, InteractionState::Resting, spec(route));
            assert!(
                matches!(tree, LayoutNode::Box { children, .. } if matches!(&children[1], LayoutNode::TonalInspectorCard(c) if c.children.len() == len))
            );
        }
        Ok(())
    }
}
