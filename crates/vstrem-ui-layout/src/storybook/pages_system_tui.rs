//! Declarative composition for Destination 6 — `System` (`screen-14-system-telemetry-tui`).

use vstrem_domain::{StudioRoute, VramTextureCap};
use vstrem_i18n::{I18nKey, SystemI18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_batch_b_helpers::{exclusive_group, seg_item};
use super::pages_shell::{ShellPageSpec, build_shell_layout_with_workspace};
use super::pages_widgets::{self as w, BtnSpec};
use crate::{
    organisms::StageOverlayMode,
    organisms_tui::{KittyTuiSeed, build_kitty_tui_terminal},
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState, WidgetId},
    tree::{LayoutNode, TonalInspectorCard},
};

const fn skey(k: SystemI18nKey) -> I18nKey {
    I18nKey::System(k)
}

fn card_frame_media(fixture: &StoryFixtureState, _state: InteractionState) -> LayoutNode {
    let fps_idx = match fixture.system.target_fps_cap {
        60 => 0,
        120 => 2,
        _ => 1,
    };
    let frame_ms = 1000.0 / f32::from(fixture.fps.max(1));
    let pw_ok = fixture.shell.virtual_camera_enabled;
    let pw_txt = if pw_ok { "OK" } else { "IDLE" }.to_owned();
    let health = w::inspector_row(
        6416,
        8.0,
        vec![
            w::badge(6417, skey(SystemI18nKey::HealthPipeWire), pw_txt, pw_ok),
            w::badge(
                6418,
                skey(SystemI18nKey::HealthDmaBuf),
                "AB24".to_owned(),
                pw_ok,
            ),
            w::badge(
                6419,
                skey(SystemI18nKey::HealthIpcLatency),
                "0.4ms".to_owned(),
                true,
            ),
        ],
    );
    let fps_tabs = [
        seg_item(6413, skey(SystemI18nKey::Fps60), IconGlyph::System),
        seg_item(6414, skey(SystemI18nKey::Fps90), IconGlyph::System),
        seg_item(6415, skey(SystemI18nKey::Fps120), IconGlyph::System),
    ];
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(6410),
        title: skey(SystemI18nKey::CardFrameMedia),
        compact: true,
        children: vec![
            w::badge(
                6411,
                skey(SystemI18nKey::CpuGpuFrameTime),
                format!("{frame_ms:.2}ms ▂▃▄▅▃▂"),
                fixture.fps >= 60,
            ),
            exclusive_group(6412, &fps_tabs, fps_idx),
            health,
        ],
    })
}

fn card_network_osc(fixture: &StoryFixtureState, _state: InteractionState) -> LayoutNode {
    let sys = fixture.system;
    let ports = w::inspector_row(
        6422,
        8.0,
        vec![
            w::badge(
                6423,
                skey(SystemI18nKey::PortOscIn),
                format!(":{}", sys.osc_in_port),
                true,
            ),
            w::badge(
                6424,
                skey(SystemI18nKey::PortOscOut),
                format!(":{}", sys.osc_out_port),
                true,
            ),
            w::badge(
                6425,
                skey(SystemI18nKey::PortIpcWs),
                format!(":{}", sys.ipc_ws_port),
                true,
            ),
        ],
    );
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(6420),
        title: skey(SystemI18nKey::CardNetworkOsc),
        compact: true,
        children: vec![
            w::badge(
                6421,
                skey(SystemI18nKey::OscActiveParams),
                format!("68 / 256 @ {} Hz", sys.target_fps_cap),
                true,
            ),
            ports,
        ],
    })
}

fn card_vrm_safeguards(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    let sys = fixture.system;
    let vram_idx = match sys.vram_cap {
        VramTextureCap::Native => 0,
        VramTextureCap::Cap2K => 1,
        VramTextureCap::Cap4K => 2,
    };
    let vram_tabs = [
        seg_item(6432, skey(SystemI18nKey::VramNative), IconGlyph::Avatar),
        seg_item(6433, skey(SystemI18nKey::Vram2K), IconGlyph::Avatar),
        seg_item(6434, skey(SystemI18nKey::Vram4K), IconGlyph::Avatar),
    ];
    LayoutNode::TonalInspectorCard(TonalInspectorCard {
        id: WidgetId(6430),
        title: skey(SystemI18nKey::CardVrmSafeguards),
        compact: true,
        children: vec![
            exclusive_group(6431, &vram_tabs, vram_idx),
            w::switch_atom(
                6435,
                skey(SystemI18nKey::SafeguardAutoNormalizeTPose),
                sys.auto_normalize_tpose,
                state,
            ),
            w::switch_atom(
                6436,
                skey(SystemI18nKey::SafeguardStrictVrm1License),
                sys.strict_vrm1_license,
                state,
            ),
            w::dec_btn(
                BtnSpec {
                    id: 6437,
                    label: skey(SystemI18nKey::ActionPurgeShaderCache),
                    icon: IconGlyph::System,
                    variant: DecoratorButtonVariant::Outlined,
                },
                state,
            ),
        ],
    })
}

fn build_tui_terminal(fixture: &StoryFixtureState, state: InteractionState) -> LayoutNode {
    LayoutNode::KittyCompatibleTuiLogTerminal(build_kitty_tui_terminal(KittyTuiSeed {
        id: 6440,
        fps: fixture.fps,
        osc_in_port: fixture.system.osc_in_port,
        ipc_ws_port: fixture.system.ipc_ws_port,
        pw_active: fixture.shell.virtual_camera_enabled,
        state,
    }))
}

/// Builds `screen-14-system-telemetry-tui` (`System`, zero 3D viewport).
#[must_use]
pub fn build_screen_14_system_telemetry_tui(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let tui = build_tui_terminal(fixture, state);
    build_shell_layout_with_workspace(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::SystemTelemetryTui,
            inspector_title: skey(SystemI18nKey::InspectorTitle),
            inspector_children: vec![
                card_frame_media(fixture, state),
                card_network_osc(fixture, state),
                card_vrm_safeguards(fixture, state),
            ],
            top_tabs: None,
            stage_overlay: StageOverlayMode::DirectOnAir,
            stage_pods: vec![],
            stage_bottom: None,
        },
        Some(tui),
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_screen_14_system_telemetry_tui, card_frame_media};
    use crate::roles::InteractionState;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::storybook::xray::audit_layout;
    use crate::taffy_solve::solve_layout;
    use crate::tree::LayoutNode;

    fn has_stage_viewport(node: &LayoutNode) -> bool {
        match node {
            LayoutNode::StageViewportSlot(_) => true,
            LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
                children.iter().any(has_stage_viewport)
            }
            LayoutNode::TonalInspectorCard(c) => c.children.iter().any(has_stage_viewport),
            _ => false,
        }
    }

    #[test]
    fn screen_14_has_zero_3d_viewport_and_passes_xray() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let mut fix = StoryFixtureState::from_preset(StoryPreset::WarningOverload, &p, &d);
        let root = build_screen_14_system_telemetry_tui(&fix, None);
        assert!(!has_stage_viewport(&root));
        let solved = solve_layout(&root, &d, 1440, 900)?;
        assert!(audit_layout(&solved, &d).is_clean());

        fix.fps = 50;
        fix.system.target_fps_cap = 60;
        if let LayoutNode::TonalInspectorCard(c) = card_frame_media(&fix, InteractionState::Resting)
        {
            assert!(
                matches!(&c.children[0], LayoutNode::TelemetryBadge(b) if b.value_text.starts_with("20.00ms"))
            );
            assert!(
                matches!(&c.children[1], LayoutNode::SegmentedGroup(g) if g.selected_index == 0)
            );
        }
        fix.system.target_fps_cap = 120;
        if let LayoutNode::TonalInspectorCard(c) = card_frame_media(&fix, InteractionState::Resting)
        {
            assert!(
                matches!(&c.children[1], LayoutNode::SegmentedGroup(g) if g.selected_index == 2)
            );
        }
        Ok(())
    }
}
