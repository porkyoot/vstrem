//! Declarative composition for Destination 6 — `System` (`screen-14-system-telemetry-tui`).

use vstrem_domain::{StudioRoute, VramTextureCap};
use vstrem_i18n::{I18nKey, SystemI18nKey};

use crate::templates::{
    self as w, BtnSpec, ShellPageSpec, StageOverlaySlots, StudioViewProps,
    build_shell_layout_with_workspace, exclusive_group, seg_item, tonal_module_card,
};
use crate::{
    organisms::StageOverlayMode,
    organisms_tui::{KittyTuiSeed, build_kitty_tui_terminal},
    roles::{DecoratorButtonVariant, IconGlyph, InteractionState},
    tree::LayoutNode,
};

const fn skey(k: SystemI18nKey) -> I18nKey {
    I18nKey::System(k)
}

fn sys_card(id: u64, children: Vec<LayoutNode>) -> LayoutNode {
    tonal_module_card(id, children)
}

fn card_frame_media(props: &StudioViewProps, _state: InteractionState) -> LayoutNode {
    let fps_idx = match props.system.target_fps_cap {
        60 => 0,
        120 => 2,
        _ => 1,
    };
    let frame_ms = if props.telemetry.frame_time_ms > 0.0 {
        props.telemetry.frame_time_ms
    } else {
        1000.0 / f32::from(props.fps.max(1))
    };
    let vcam_on = props.shell.virtual_camera_enabled;
    let pw_mode = props.telemetry.pipewire_mode;
    let pw_ok = vcam_on && pw_mode.is_active();
    let pw_txt = if vcam_on {
        pw_mode.badge_label().to_owned()
    } else {
        "SUSPENDED".to_owned()
    };
    let dmabuf_ok = vcam_on && pw_mode.is_zero_copy_dmabuf();
    let dmabuf_txt = if dmabuf_ok { "ZERO-COPY" } else { "INACTIVE" }.to_owned();
    let fps_tabs = [
        seg_item(6413, skey(SystemI18nKey::Fps60), IconGlyph::System),
        seg_item(6414, skey(SystemI18nKey::Fps90), IconGlyph::System),
        seg_item(6415, skey(SystemI18nKey::Fps120), IconGlyph::System),
    ];
    sys_card(
        6410,
        vec![
            w::badge(
                6411,
                skey(SystemI18nKey::CpuGpuFrameTime),
                format!("{frame_ms:.2}ms"),
                props.fps >= 60,
            ),
            exclusive_group(6412, &fps_tabs, fps_idx),
            w::badge(6416, skey(SystemI18nKey::HealthPipeWire), pw_txt, pw_ok),
            w::badge(
                6417,
                skey(SystemI18nKey::HealthDmaBuf),
                dmabuf_txt,
                dmabuf_ok,
            ),
        ],
    )
}

fn card_network_osc(props: &StudioViewProps, _state: InteractionState) -> LayoutNode {
    let sys = props.system;
    let ports = w::badge(
        6422,
        skey(SystemI18nKey::PortOscIn),
        format!(
            ":{} / :{} / :{}",
            sys.osc_in_port, sys.osc_out_port, sys.ipc_ws_port
        ),
        true,
    );
    sys_card(
        6420,
        vec![
            w::badge(
                6421,
                skey(SystemI18nKey::OscActiveParams),
                format!(
                    "{} / 52 @ {} Hz",
                    props.telemetry.osc_active_params, sys.target_fps_cap
                ),
                props.tracking.osc_receiving,
            ),
            ports,
        ],
    )
}

fn card_vrm_safeguards(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    let sys = props.system;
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
    sys_card(
        6430,
        vec![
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
    )
}

fn build_tui_terminal(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    LayoutNode::KittyCompatibleTuiLogTerminal(build_kitty_tui_terminal(KittyTuiSeed {
        id: 6440,
        fps: props.fps,
        osc_in_port: props.system.osc_in_port,
        ipc_ws_port: props.system.ipc_ws_port,
        pw_active: props.shell.virtual_camera_enabled,
        pw_mode: props.telemetry.pipewire_mode,
        state,
    }))
}

/// Builds `screen-14-system-telemetry-tui` (`System`, zero 3D viewport).
#[must_use]
pub fn build_screen_14_system_telemetry_tui(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let tui = build_tui_terminal(props, state);
    build_shell_layout_with_workspace(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::SystemTelemetryTui,
            inspector_title: skey(SystemI18nKey::InspectorTitle),
            inspector_children: vec![
                card_frame_media(props, state),
                card_network_osc(props, state),
                card_vrm_safeguards(props, state),
            ],
            stage_overlay: StageOverlayMode::DirectOnAir,
            overlays: StageOverlaySlots::default(),
        },
        Some(tui),
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_screen_14_system_telemetry_tui, card_frame_media};
    use crate::roles::InteractionState;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;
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
        let mut fix = StudioViewProps::default_with_tokens(&p, &d);
        let root = build_screen_14_system_telemetry_tui(&fix, None);
        assert!(!has_stage_viewport(&root));
        let solved = solve_layout(&root, &d, 1440, 900)?;
        assert!(solved.controls.len() >= 4);

        fix.fps = 50;
        fix.system.target_fps_cap = 60;
        if let LayoutNode::Box { children, .. } = card_frame_media(&fix, InteractionState::Resting)
        {
            assert!(
                matches!(&children[0], LayoutNode::TelemetryBadge(b) if b.value_text.starts_with("20.00ms"))
            );
            assert!(matches!(&children[1], LayoutNode::SegmentedGroup(g) if g.selected_index == 0));
        }
        fix.system.target_fps_cap = 120;
        if let LayoutNode::Box { children, .. } = card_frame_media(&fix, InteractionState::Resting)
        {
            assert!(matches!(&children[1], LayoutNode::SegmentedGroup(g) if g.selected_index == 2));
        }
        Ok(())
    }
}
