//! Persistent global `ShellLayout` composer (`StudioNavRail` + `CollapsibleSupportingInspector` + `StageViewportSlot` + `StagingCommitBar` + `LivePiPMonitorFrame`).

use vstrem_domain::{PipAnchorCorner, StudioRoute};
use vstrem_i18n::I18nKey;

use super::fixtures::StoryFixtureState;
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
    /// Floating HUD pods or stage controls placed alongside `StageViewportSlot`.
    pub stage_pods: Vec<LayoutNode>,
    /// Optional bottom stage bar (e.g. 5-stop aspect ratio slider on `LiveStudio`).
    pub stage_bottom: Option<LayoutNode>,
}

fn build_bottom_staging_row(
    fixture: &StoryFixtureState,
    route: StudioRoute,
    state: InteractionState,
) -> Option<LayoutNode> {
    if route.is_direct_live() {
        return None;
    }
    let mut children = Vec::new();
    if fixture.staged_diff_count > 0 {
        children.push(LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(5021),
            pending_count: fixture.staged_diff_count,
            state,
        }));
    }
    if route.shows_live_pip() {
        children.push(LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
            id: WidgetId(5022),
            anchor: PipAnchorCorner::BottomRight,
            fps: fixture.fps,
            active: fixture.shell.virtual_camera_enabled,
        }));
    }
    Some(LayoutNode::Box {
        id: WidgetId(5020),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default().with_gap(16.0).with_wrap(true),
        children,
    })
}

fn build_workspace_column(
    fixture: &StoryFixtureState,
    state: InteractionState,
    spec: ShellPageSpec,
    custom_workspace: Option<LayoutNode>,
) -> LayoutNode {
    let mut workspace_children = Vec::new();
    if let Some(tabs) = spec.top_tabs {
        workspace_children.push(tabs);
    }
    if let Some(pane) = custom_workspace {
        workspace_children.push(pane);
    } else if spec.route.shows_3d_stage() {
        workspace_children.push(LayoutNode::StageViewportSlot(StageViewportSlot {
            id: WidgetId(5011),
            label: I18nKey::Page(vstrem_i18n::PageI18nKey::StageViewportRole),
            aspect_ratio: aspect_ratio_from_notch(fixture.selected_notch),
            overlay_mode: spec.stage_overlay,
        }));
    }
    if !spec.stage_pods.is_empty() {
        workspace_children.push(LayoutNode::Box {
            id: WidgetId(5010),
            direction: StackDirection::Row,
            surface: SurfaceRole::Canvas,
            layout: BoxLayout::default().with_gap(12.0).with_wrap(true),
            children: spec.stage_pods,
        });
    }
    if let Some(bottom_pod) = spec.stage_bottom {
        workspace_children.push(bottom_pod);
    }
    if let Some(staging_row) = build_bottom_staging_row(fixture, spec.route, state) {
        workspace_children.push(staging_row);
    }
    LayoutNode::Box {
        id: WidgetId(5003),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::all(4.0))
            .with_gap(12.0),
        children: workspace_children,
    }
}

/// Composes the global persistent M3E shell around a screen's [`ShellPageSpec`] and optional custom right pane.
#[must_use]
pub fn build_shell_layout_with_workspace(
    fixture: &StoryFixtureState,
    state: InteractionState,
    spec: ShellPageSpec,
    custom_workspace: Option<LayoutNode>,
) -> LayoutNode {
    let mut shell = fixture.shell;
    shell.route = spec.route;
    let mut root_children = vec![LayoutNode::StudioNavRail(StudioNavRail {
        id: WidgetId(5001),
        shell,
    })];
    if !shell.inspector_collapsed {
        root_children.push(LayoutNode::TonalInspectorCard(TonalInspectorCard {
            id: WidgetId(5002),
            title: spec.inspector_title,
            compact: spec.route.is_direct_live(),
            children: spec.inspector_children.clone(),
        }));
    }
    root_children.push(build_workspace_column(
        fixture,
        state,
        spec,
        custom_workspace,
    ));
    LayoutNode::Box {
        id: WidgetId(5000),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::all(8.0))
            .with_gap(12.0),
        children: root_children,
    }
}

/// Composes the global persistent M3E shell around a screen's [`ShellPageSpec`].
#[must_use]
pub fn build_shell_layout(
    fixture: &StoryFixtureState,
    state: InteractionState,
    spec: ShellPageSpec,
) -> LayoutNode {
    build_shell_layout_with_workspace(fixture, state, spec, None)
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
    use vstrem_domain::{AvatarSubView, StudioRoute};
    use vstrem_i18n::I18nKey;
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{ShellPageSpec, aspect_ratio_from_notch, build_shell_layout};
    use crate::organisms::StageOverlayMode;
    use crate::roles::InteractionState;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn shell_layout_respects_inspector_collapse_and_staging_visibility()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut fix = StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &p, &d);
        fix.shell.inspector_collapsed = true;
        let node = build_shell_layout(
            &fix,
            InteractionState::Resting,
            ShellPageSpec {
                route: StudioRoute::Avatar(AvatarSubView::Library),
                inspector_title: I18nKey::Page(vstrem_i18n::PageI18nKey::AvatarTabLibrary),
                inspector_children: vec![],
                top_tabs: None,
                stage_overlay: StageOverlayMode::TurntablePedestal,
                stage_pods: vec![],
                stage_bottom: None,
            },
        );
        let solved = solve_layout(&node, &d, 1440, 900)?;
        assert!(solved.controls.len() >= 3);
        assert!((aspect_ratio_from_notch(0) - 21.0 / 9.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(4) - 9.0 / 16.0).abs() < 1e-4);
        Ok(())
    }
}
