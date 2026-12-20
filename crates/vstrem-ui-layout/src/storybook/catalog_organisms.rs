//! Storybook layout builders for Chapter `03 — Organisms`.

use vstrem_i18n::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::atoms::IconButton;
use crate::organisms::{
    CielabRadialColorPicker, FloatingToolbar, LivePiPMonitorFrame, OrbitalDirectionSphere,
    SpringSpeedCurveEditor, StudioNavRail,
};
use crate::organisms_tui::{KittyCompatibleTuiLogTerminal, TuiLogEntry, TuiLogFilterLevel};
use crate::roles::{IconGlyph, InteractionState, SurfaceRole, WidgetId};
use crate::tree::{LayoutNode, StackDirection, TonalInspectorCard};

const TOOLBAR_SPECS: [(I18nKey, IconGlyph); 3] = [
    (I18nKey::ShellVirtualCamera, IconGlyph::Camera),
    (I18nKey::ShellInspectorCollapse, IconGlyph::Chevron),
    (I18nKey::ShellThemeToggle, IconGlyph::ThemeMode),
];

fn build_toolbar_items(st: InteractionState, base_id: u64) -> Vec<IconButton> {
    TOOLBAR_SPECS
        .iter()
        .enumerate()
        .map(|(idx, &(label, icon))| IconButton {
            id: WidgetId(base_id + u64::try_from(idx).unwrap_or(0)),
            label,
            icon,
            state: st,
        })
        .collect()
}

fn build_sample_tui(st: InteractionState) -> KittyCompatibleTuiLogTerminal {
    KittyCompatibleTuiLogTerminal {
        id: WidgetId(3040),
        label: I18nKey::ViewSystemLogs,
        search_query: String::new(),
        filter_level: TuiLogFilterLevel::All,
        header_lines: vec![
            "╭─── vstrem telemetry (Kitty TUI) ────────────────────────────────────╮".to_owned(),
            "│ VRM: avatar.vrm | FPS: 120.0 (8.33ms) ▁▂▃▃▄▃▂▁ | OSC: :9000        │".to_owned(),
            "│ PipeWire: active | Cam: Bust (16:9) | Expr: neutral | FX: 2        │".to_owned(),
            "╰────────────────────────────────────────────────────────────────────╯".to_owned(),
        ],
        entries: vec![
            TuiLogEntry {
                level: TuiLogFilterLevel::Info,
                line: "03:43:17.102 INFO  [vstrem_core] broadcast store live/staged ready"
                    .to_owned(),
                selected: false,
            },
            TuiLogEntry {
                level: TuiLogFilterLevel::Debug,
                line: "03:43:17.110 DEBUG [vstrem_adapters] pipewire dma-buf AB24 quantum=64"
                    .to_owned(),
                selected: true,
            },
            TuiLogEntry {
                level: TuiLogFilterLevel::Warn,
                line: "03:43:17.118 WARN  [vstrem_ipc] osc jitter 1.8ms on 127.0.0.1:9000"
                    .to_owned(),
                selected: false,
            },
            TuiLogEntry {
                level: TuiLogFilterLevel::Error,
                line: "03:43:17.125 ERROR [vstrem_vrm] optional spring collider skipped".to_owned(),
                selected: false,
            },
        ],
        state: st,
    }
}

pub fn build_organisms_shell(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let st = forced.unwrap_or(InteractionState::Resting);
    let controls_col = LayoutNode::Container {
        id: WidgetId(3005),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::FloatingToolbar(FloatingToolbar {
                id: WidgetId(3010),
                label: I18nKey::ToolbarFloatingRole,
                horizontal: true,
                items: build_toolbar_items(st, 3011),
            }),
            LayoutNode::FloatingToolbar(FloatingToolbar {
                id: WidgetId(3015),
                label: I18nKey::ToolbarFloatingRole,
                horizontal: false,
                items: build_toolbar_items(st, 3016),
            }),
            LayoutNode::LivePiPMonitorFrame(LivePiPMonitorFrame {
                id: WidgetId(3020),
                anchor: fixture.shell.pip_anchor_corner,
                fps: fixture.fps,
                active: fixture.shell.virtual_camera_enabled,
            }),
        ],
    };
    LayoutNode::Container {
        id: WidgetId(3000),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children: vec![
            LayoutNode::StudioNavRail(StudioNavRail {
                id: WidgetId(3001),
                shell: fixture.shell,
            }),
            controls_col,
            LayoutNode::KittyCompatibleTuiLogTerminal(build_sample_tui(st)),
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
        let shell = build_organisms_shell(&fix, None);
        let LayoutNode::Container { children, .. } = shell else {
            return Err(vstrem_tokens::TokenError::NonFiniteChannel);
        };
        assert_eq!(children.len(), 3);
        let LayoutNode::Container {
            children: col_items,
            ..
        } = &children[1]
        else {
            return Err(vstrem_tokens::TokenError::NonFiniteChannel);
        };
        assert!(matches!(
            &col_items[0],
            LayoutNode::FloatingToolbar(tb) if tb.horizontal && tb.items.len() == 3 && tb.items[1].id.0 == 3012
        ));
        assert!(matches!(
            &col_items[1],
            LayoutNode::FloatingToolbar(tb) if !tb.horizontal && tb.items.len() == 3 && tb.items[2].id.0 == 3018
        ));
        assert!(matches!(
            build_organisms_editors(&fix, None),
            LayoutNode::TonalInspectorCard(_)
        ));
        Ok(())
    }
}
