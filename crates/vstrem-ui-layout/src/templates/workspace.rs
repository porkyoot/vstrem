//! Declarative `MainWorkspace` builder composing `Z0` full-bleed stage/TUI and `Z1` floating HUD overlays.

use vstrem_domain::{PipAnchorCorner, StudioRoute};
use vstrem_i18n::I18nKey;

use super::props::StudioViewProps;
use super::widgets::{BtnSpec, dec_btn};
use crate::{
    layout_box::{BoxLayout, EdgeInsets},
    molecules::StagingCommitBar,
    organisms::{LivePiPMonitorFrame, StageOverlayMode, StageViewportSlot},
    roles::{InteractionState, SurfaceRole, WidgetId},
    tree::{LayoutNode, StackDirection},
    z_layer::OverlayAnchor,
};

/// Declarative `Z1` floating HUD slots anchored inside `MainWorkspace` (`24px` internal margins).
#[derive(Default)]
pub struct StageOverlaySlots {
    /// `Top-Left` Z1 anchor (Environment Pod on `Live` or `ExclusiveConnectedButtonGroup` sub-tabs).
    pub top_left: Option<LayoutNode>,
    /// `Top-Right` Z1 anchor (Telemetry Chip on `Live` or stage layer/source chip).
    pub top_right: Option<LayoutNode>,
    /// `Right-Center` Z1 anchor (vertical Camera Floating Toolbar).
    pub right_center: Option<LayoutNode>,
    /// `Bottom-Center` Z1 anchor (Notched Ratio Toolbar, test pill, or paired with `StagingCommitBar`).
    pub bottom_center: Option<LayoutNode>,
}

impl StageOverlaySlots {
    /// Creates `Z1` overlay slots with a `Top-Left` sub-navigation bar only.
    #[must_use]
    pub const fn top_left_only(top_left: LayoutNode) -> Self {
        Self {
            top_left: Some(top_left),
            top_right: None,
            right_center: None,
            bottom_center: None,
        }
    }

    /// Creates `Z1` overlay slots with a `Top-Left` sub-navigation bar and `Bottom-Center` node.
    #[must_use]
    pub const fn top_left_and_bottom(top_left: LayoutNode, bottom_center: LayoutNode) -> Self {
        Self {
            top_left: Some(top_left),
            top_right: None,
            right_center: None,
            bottom_center: Some(bottom_center),
        }
    }

    /// Creates `Z1` overlay slots with a `Top-Left` sub-navigation bar and a `Bottom-Center` action button.
    #[must_use]
    pub const fn top_left_and_action(
        top_left: LayoutNode,
        action: BtnSpec,
        state: InteractionState,
    ) -> Self {
        Self::top_left_and_bottom(top_left, dec_btn(action, state))
    }
}

/// Bundled `MainWorkspace` parameters passed from [`super::shell`] without cyclic imports.
pub struct WorkspaceSpec {
    /// Active 2-level studio route.
    pub route: StudioRoute,
    /// 3D overlay visualization mode for `StageViewportSlot`.
    pub stage_overlay: StageOverlayMode,
    /// Floating `Z1` HUD overlays anchored over `MainWorkspace`.
    pub overlays: StageOverlaySlots,
    /// Optional custom `Z0` pane replacing `StageViewportSlot` (e.g. Kitty TUI on `screen-14`).
    pub custom_z0: Option<LayoutNode>,
}

fn overlay_wrap(
    id: u64,
    direction: StackDirection,
    anchor: OverlayAnchor,
    children: Vec<LayoutNode>,
) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(id),
        direction,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(8.0)
            .with_responsive(false)
            .with_overlay(anchor),
        children,
    }
}

fn build_bottom_overlay(
    props: &StudioViewProps,
    route: StudioRoute,
    state: InteractionState,
    bottom_center: Option<LayoutNode>,
) -> Option<LayoutNode> {
    let mut items = Vec::new();
    if let Some(pod) = bottom_center {
        items.push(pod);
    }
    if !route.is_direct_live() && props.staged_diff_count > 0 {
        items.push(LayoutNode::StagingCommitBar(StagingCommitBar {
            id: WidgetId(5021),
            pending_count: props.staged_diff_count,
            state,
        }));
    }
    if items.is_empty() {
        return None;
    }
    let anchor = if route.shows_live_pip() {
        OverlayAnchor::BottomCenterWithPip
    } else {
        OverlayAnchor::BottomCenter
    };
    Some(overlay_wrap(5015, StackDirection::Column, anchor, items))
}

fn push_z0_layer(layers: &mut Vec<LayoutNode>, props: &StudioViewProps, spec: &mut WorkspaceSpec) {
    let z0 = spec.custom_z0.take().or_else(|| {
        spec.route.shows_3d_stage().then(|| {
            LayoutNode::StageViewportSlot(StageViewportSlot {
                id: WidgetId(5011),
                label: I18nKey::Page(vstrem_i18n::PageI18nKey::StageViewportRole),
                aspect_ratio: aspect_ratio_from_notch(props.selected_notch),
                overlay_mode: spec.stage_overlay,
            })
        })
    });
    if let Some(node) = z0 {
        layers.push(overlay_wrap(
            5009,
            StackDirection::Column,
            OverlayAnchor::FullBleedZ0,
            vec![node],
        ));
    }
}

fn push_z1_overlays(
    layers: &mut Vec<LayoutNode>,
    props: &StudioViewProps,
    state: InteractionState,
    spec: WorkspaceSpec,
) {
    if let Some(tl) = spec.overlays.top_left {
        layers.push(overlay_wrap(
            5012,
            StackDirection::Row,
            OverlayAnchor::TopLeft,
            vec![tl],
        ));
    }
    if let Some(tr) = spec.overlays.top_right {
        layers.push(overlay_wrap(
            5013,
            StackDirection::Row,
            OverlayAnchor::TopRight,
            vec![tr],
        ));
    }
    if let Some(rc) = spec.overlays.right_center {
        layers.push(overlay_wrap(
            5014,
            StackDirection::Column,
            OverlayAnchor::RightCenter,
            vec![rc],
        ));
    }
    if let Some(bc) = build_bottom_overlay(props, spec.route, state, spec.overlays.bottom_center) {
        layers.push(bc);
    }
    if spec.route.shows_live_pip() {
        let pip = LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
            id: WidgetId(5022),
            anchor: PipAnchorCorner::BottomRight,
            fps: props.fps,
            active: props.shell.virtual_camera_enabled,
        });
        layers.push(overlay_wrap(
            5016,
            StackDirection::Row,
            OverlayAnchor::BottomRight,
            vec![pip],
        ));
    }
}

/// Builds the `MainWorkspace` (`Position::Relative`, `flex_grow: 1.0`) containing `Z0` and `Z1` layers.
pub fn build_main_workspace(
    props: &StudioViewProps,
    state: InteractionState,
    mut spec: WorkspaceSpec,
) -> LayoutNode {
    let mut layers = Vec::new();
    push_z0_layer(&mut layers, props, &mut spec);
    push_z1_overlays(&mut layers, props, state, spec);
    LayoutNode::Box {
        id: WidgetId(5003),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::ZERO)
            .with_gap(0.0)
            .with_responsive(false),
        children: layers,
    }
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
    use super::aspect_ratio_from_notch;

    #[test]
    fn maps_all_five_aspect_ratio_notches() {
        assert!((aspect_ratio_from_notch(0) - 21.0 / 9.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(1) - 16.0 / 9.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(2) - 4.0 / 3.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(3) - 1.0).abs() < 1e-4);
        assert!((aspect_ratio_from_notch(4) - 9.0 / 16.0).abs() < 1e-4);
    }
}
