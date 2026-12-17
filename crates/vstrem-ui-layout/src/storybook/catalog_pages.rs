//! Real-life composited Studio Sandbox page demonstrating nested responsive `Box` layouts.

use vstrem_domain::{I18nKey, PipAnchorCorner};

use super::fixtures::StoryFixtureState;
use crate::atoms::{
    AnchoredBadge, IconButton, M3BadgeKind, M3ChipKind, MaterialChip, RoundedMediaThumbnail,
    TelemetryBadge,
};
use crate::layout_box::{BoxLayout, EdgeInsets};
use crate::molecules::{SegmentedGroupMolecule, SegmentedItem, StagingCommitBar};
use crate::organisms::{FloatingToolbar, LivePiPMonitorFrame, StudioNavRail};
use crate::roles::{
    IconGlyph, InteractionState, MediaAspect, SegmentedGroupKind, SurfaceRole, WidgetId,
};
use crate::tree::{LayoutNode, StackDirection, TonalInspectorCard};

fn build_chip_row(state: InteractionState) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(4110),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(4.0, 2.0))
            .with_gap(8.0)
            .with_wrap(true),
        children: vec![
            LayoutNode::MaterialChip(MaterialChip {
                id: WidgetId(4111),
                label: I18nKey::StatusPipeWireLive,
                icon: Some(IconGlyph::Camera),
                kind: M3ChipKind::Filter,
                selected: true,
                state,
            }),
            LayoutNode::MaterialChip(MaterialChip {
                id: WidgetId(4112),
                label: I18nKey::NavFace,
                icon: Some(IconGlyph::Face),
                kind: M3ChipKind::Input,
                selected: false,
                state,
            }),
        ],
    }
}

fn build_status_row(state: InteractionState) -> LayoutNode {
    LayoutNode::Box {
        id: WidgetId(4130),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(4.0, 2.0))
            .with_gap(12.0),
        children: vec![
            LayoutNode::AnchoredBadge(AnchoredBadge {
                id: WidgetId(4131),
                icon: IconGlyph::Face,
                label: I18nKey::NavFace,
                badge: Some(M3BadgeKind::LargeCount("3".to_owned())),
                selected: true,
                state,
            }),
            LayoutNode::AnchoredBadge(AnchoredBadge {
                id: WidgetId(4132),
                icon: IconGlyph::System,
                label: I18nKey::NavSystem,
                badge: Some(M3BadgeKind::SmallDot),
                selected: false,
                state,
            }),
        ],
    }
}

fn build_inspector_panel(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    let seg_group = LayoutNode::SegmentedGroup(SegmentedGroupMolecule {
        id: WidgetId(4120),
        role_label: I18nKey::SegmentedGroupRole,
        kind: SegmentedGroupKind::ExclusiveConnected,
        items: vec![
            SegmentedItem {
                id: WidgetId(4121),
                label: I18nKey::NavLive,
                icon: IconGlyph::Camera,
            },
            SegmentedItem {
                id: WidgetId(4122),
                label: I18nKey::NavAmbiance,
                icon: IconGlyph::Ambiance,
            },
        ],
        selected_index: 0,
        state,
    });
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(4100),
        title: I18nKey::StorybookChapterPages,
        compact: false,
        children: vec![
            LayoutNode::TelemetryBadge(TelemetryBadge {
                id: WidgetId(4101),
                label: I18nKey::StatusPipeWireLive,
                value_text: format!("{} FPS", fixture.fps),
                active: fixture.shell.virtual_camera_enabled,
            }),
            build_chip_row(state),
            seg_group,
            build_status_row(state),
        ],
    })
}

fn build_center_stage(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    let toolbar = LayoutNode::FloatingToolbar(FloatingToolbar {
        id: WidgetId(4021),
        label: I18nKey::ToolbarFloatingRole,
        horizontal: true,
        items: vec![
            IconButton {
                id: WidgetId(4022),
                label: I18nKey::NavLive,
                icon: IconGlyph::Play,
                state,
            },
            IconButton {
                id: WidgetId(4023),
                label: I18nKey::ShellVirtualCamera,
                icon: IconGlyph::Camera,
                state,
            },
            IconButton {
                id: WidgetId(4024),
                label: I18nKey::ShellThemeToggle,
                icon: IconGlyph::ThemeMode,
                state,
            },
        ],
    });
    LayoutNode::Box {
        id: WidgetId(4020),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::symmetric(8.0, 4.0))
            .with_margin(EdgeInsets::symmetric(4.0, 0.0))
            .with_gap(16.0),
        children: vec![
            LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
                id: WidgetId(4025),
                anchor: PipAnchorCorner::TopRight,
                fps: fixture.fps,
                active: fixture.shell.virtual_camera_enabled,
            }),
            toolbar,
            LayoutNode::StagingCommitBar(StagingCommitBar {
                id: WidgetId(4026),
                pending_count: fixture.staged_diff_count.max(2),
                state,
            }),
        ],
    }
}

/// Builds the Foundations & Tokens showcase card.
pub fn build_foundations(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(1000),
        title: I18nKey::StorybookChapterFoundations,
        compact: true,
        children: vec![
            LayoutNode::TelemetryBadge(TelemetryBadge {
                id: WidgetId(1001),
                label: I18nKey::ShellThemeToggle,
                value_text: format!("L*={:.1}", fixture.live_color.l()),
                active: true,
            }),
            LayoutNode::RoundedMediaThumbnail(RoundedMediaThumbnail {
                id: WidgetId(1003),
                label: I18nKey::AtomThumbnailRole,
                aspect: MediaAspect::Ratio16x9,
                badge: Some(I18nKey::ColorPickerSwatchLive),
                state: forced.unwrap_or(InteractionState::Resting),
            }),
        ],
    })
}

/// Builds a complete real-life composited Studio layout (`NavRail` + Stage + Nested Inspector Card).
pub fn build_pages_sandbox(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    LayoutNode::Box {
        id: WidgetId(4000),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        layout: BoxLayout::default()
            .with_padding(EdgeInsets::all(12.0))
            .with_gap(16.0),
        children: vec![
            LayoutNode::StudioNavRail(StudioNavRail {
                id: WidgetId(4010),
                shell: fixture.shell,
            }),
            build_center_stage(fixture, state),
            build_inspector_panel(fixture, state),
        ],
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_pages_sandbox;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn composited_studio_sandbox_solves_surfaces_and_controls_cleanly()
    -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &p, &d);
        let root = build_pages_sandbox(&fix, None);
        let solved = solve_layout(&root, &d, 1440, 900)?;
        assert!(solved.controls.len() >= 8);
        assert_ne!(solved.surfaces.len(), 0);
        Ok(())
    }
}
