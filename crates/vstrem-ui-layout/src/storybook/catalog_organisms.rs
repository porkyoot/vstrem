//! Storybook layout builders for Chapter `03 — Organisms`.

use vstrem_domain::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::atoms::IconButton;
use crate::organisms::{
    CielabRadialColorPicker, FloatingToolbar, LivePiPMonitorFrame, OrbitalDirectionSphere,
    SpringSpeedCurveEditor, StudioNavRail,
};
use crate::roles::{IconGlyph, InteractionState, SurfaceRole, WidgetId};
use crate::tree::{LayoutNode, StackDirection, TonalInspectorCard};

pub fn build_organisms_shell(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let st = forced.unwrap_or(InteractionState::Resting);
    let toolbar_items = vec![
        IconButton {
            id: WidgetId(3011),
            label: I18nKey::ShellVirtualCamera,
            icon: IconGlyph::Camera,
            state: st,
        },
        IconButton {
            id: WidgetId(3012),
            label: I18nKey::ShellInspectorCollapse,
            icon: IconGlyph::Chevron,
            state: st,
        },
        IconButton {
            id: WidgetId(3013),
            label: I18nKey::ShellThemeToggle,
            icon: IconGlyph::ThemeMode,
            state: st,
        },
    ];
    LayoutNode::Container {
        id: WidgetId(3000),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::StudioNavRail(StudioNavRail {
                id: WidgetId(3001),
                shell: fixture.shell,
            }),
            LayoutNode::FloatingToolbar(FloatingToolbar {
                id: WidgetId(3010),
                label: I18nKey::ToolbarFloatingRole,
                horizontal: true,
                items: toolbar_items,
            }),
            LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
                id: WidgetId(3020),
                anchor: fixture.shell.pip_anchor_corner,
                fps: fixture.fps,
                active: fixture.shell.virtual_camera_enabled,
            }),
        ],
    }
}

pub fn build_organisms_editors(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let st = forced.unwrap_or(InteractionState::Resting);
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(3100),
        title: I18nKey::InspectorCardRole,
        compact: false,
        children: vec![
            LayoutNode::OrbitalDirectionSphere(OrbitalDirectionSphere {
                id: WidgetId(3101),
                label: I18nKey::OrbitalSphereRole,
                direction: fixture.orbital_direction,
                state: st,
            }),
            LayoutNode::CielabRadialColorPicker(CielabRadialColorPicker {
                id: WidgetId(3102),
                live_color: fixture.live_color,
                staged_color: fixture.staged_color,
                state: st,
            }),
            LayoutNode::SpringSpeedCurveEditor(SpringSpeedCurveEditor {
                id: WidgetId(3103),
                label: I18nKey::SpringCurveGraphRole,
                spring: fixture.spring,
                state: st,
            }),
        ],
    })
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_organisms_editors, build_organisms_shell};
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::tree::LayoutNode;

    #[test]
    fn builds_shell_and_spatial_editor_organisms() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let fix = StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &p, &d);
        assert!(matches!(
            build_organisms_shell(&fix, None),
            LayoutNode::Container { .. }
        ));
        assert!(matches!(
            build_organisms_editors(&fix, None),
            LayoutNode::TonalInspectorCard(_)
        ));
        Ok(())
    }
}
