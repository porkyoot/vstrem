//! 14-screen route builder and live daemon log injection for `vstrem --studio`.

use vstrem_domain::{AmbianceSubView, AvatarSubView, FaceSubView, PropsFxSubView, StudioRoute};
use vstrem_telemetry::{
    DaemonLogEntry, LogLevel, SnapshotMetrics, TelemetrySnapshot, render_kitty_tui_header,
};
use vstrem_tokens::{M3eDimensions, PaletteTokens};
use vstrem_ui_layout::pages::{
    build_screen_01_live_studio, build_screen_02_avatar_library, build_screen_03_avatar_osc_kalman,
    build_screen_04_avatar_bone_offsets, build_screen_05_avatar_spring_bones,
    build_screen_06_face_camera_thresholds, build_screen_07_face_eyes_blink,
    build_screen_08_face_transitions_spring, build_screen_09_ambiance_wind,
    build_screen_10_ambiance_cielab_lighting, build_screen_11_ambiance_mtoon_shader,
    build_screen_12_props_anchors, build_screen_13_particle_fx_creator,
    build_screen_14_system_telemetry_tui,
};
use vstrem_ui_layout::templates::StudioViewProps;
use vstrem_ui_layout::{LayoutNode, TuiLogEntry, TuiLogFilterLevel};

use crate::actor::HeadlessActor;

/// Loads embedded palettes and M3E dimensions for Studio rendering.
///
/// # Errors
///
/// Returns an error string if embedded token files cannot be parsed.
pub fn load_studio_tokens() -> Result<(PaletteTokens, M3eDimensions), String> {
    let palettes = PaletteTokens::embedded().map_err(|e| e.to_string())?;
    let dims = M3eDimensions::embedded().map_err(|e| e.to_string())?;
    Ok((palettes, dims))
}

/// Builds [`StudioViewProps`] and the active Studio [`LayoutNode`] directly from [`HeadlessActor`].
#[must_use]
pub fn build_actor_studio_tree(actor: &HeadlessActor) -> LayoutNode {
    let (_, metrics) = actor.telemetry();
    let store = actor.store();
    let fps_u32 = vstrem_tokens::f32_to_u32_round_clamped(metrics.fps, u32::from(u16::MAX));
    let osc_pps = if actor.osc_pkt_per_s > 0 {
        actor.osc_pkt_per_s
    } else {
        actor.osc_window_pkts
    };
    let osc_kbps = f32::from(u16::try_from(osc_pps).unwrap_or(u16::MAX)) * 0.512;
    let osc_status = store.live().motion.osc_status;
    let osc_badge = vstrem_ui_layout::templates::format_osc_badge(
        osc_status,
        osc_pps,
        osc_kbps,
        metrics.frame_time_ms * 0.1,
    );
    let osc_recv = matches!(osc_status, vstrem_domain::OscStatus::Receiving { .. });
    let props = StudioViewProps::from_app_state(
        store.live(),
        store.staged(),
        store.shell(),
        store.staged_diff_count(),
    )
    .with_fps(u16::try_from(fps_u32).unwrap_or(u16::MAX))
    .with_frame_time_ms(metrics.frame_time_ms)
    .with_pipewire_mode(actor.pipewire_mode)
    .with_osc_badge(osc_badge, osc_recv);
    build_live_studio_tree(actor, &props)
}

/// Builds the active Studio [`LayoutNode`] and injects live daemon logs on `screen-14`.
fn build_live_studio_tree(actor: &HeadlessActor, props: &StudioViewProps) -> LayoutNode {
    let route = actor.store().shell().route;
    let mut root = build_screen_for_route(route, props);
    if route == StudioRoute::SystemTelemetryTui {
        let (log_ring, metrics) = actor.telemetry();
        let snap = TelemetrySnapshot::from_app_state(
            actor.state(),
            SnapshotMetrics {
                fps: metrics.fps,
                frame_time_ms: metrics.frame_time_ms,
                pipewire_active: metrics.pipewire_active,
                ipc_commands_total: metrics.ipc_commands_total,
            },
        );
        let header = render_kitty_tui_header(&snap, &actor.ring);
        let entries = to_tui_entries(&log_ring.snapshot());
        inject_live_daemon_logs(
            &mut root,
            &TuiLogInjection {
                header_lines: &header,
                entries: &entries,
                filter: actor.tui.filter,
                search: &actor.tui.search,
            },
        );
    }
    root
}

fn to_tui_entries(log_snap: &[DaemonLogEntry]) -> Vec<TuiLogEntry> {
    log_snap
        .iter()
        .rev()
        .take(48)
        .map(|e| TuiLogEntry {
            level: map_tui_level(e.level),
            line: e.display_line(),
            selected: false,
        })
        .collect()
}

const fn map_tui_level(level: LogLevel) -> TuiLogFilterLevel {
    match level {
        LogLevel::Trace => TuiLogFilterLevel::Trace,
        LogLevel::Debug => TuiLogFilterLevel::Debug,
        LogLevel::Info => TuiLogFilterLevel::Info,
        LogLevel::Warn => TuiLogFilterLevel::Warn,
        LogLevel::Error => TuiLogFilterLevel::Error,
    }
}

struct TuiLogInjection<'a> {
    header_lines: &'a [String],
    entries: &'a [TuiLogEntry],
    filter: TuiLogFilterLevel,
    search: &'a str,
}

fn inject_live_daemon_logs(node: &mut LayoutNode, data: &TuiLogInjection<'_>) {
    match node {
        LayoutNode::KittyCompatibleTuiLogTerminal(term) => {
            term.header_lines = data.header_lines.to_vec();
            term.entries = data.entries.to_vec();
            term.filter_level = data.filter;
            data.search.clone_into(&mut term.search_query);
        }
        LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
            for child in children {
                inject_live_daemon_logs(child, data);
            }
        }
        LayoutNode::TonalInspectorCard(card) => {
            for child in &mut card.children {
                inject_live_daemon_logs(child, data);
            }
        }
        _ => {}
    }
}

fn build_screen_for_route(route: StudioRoute, props: &StudioViewProps) -> LayoutNode {
    match route {
        StudioRoute::LiveStudio => build_screen_01_live_studio(props, None),
        StudioRoute::Avatar(sub) => build_avatar_route(sub, props),
        StudioRoute::Face(sub) => build_face_route(sub, props),
        StudioRoute::Ambiance(sub) => build_ambiance_route(sub, props),
        StudioRoute::PropsFx(PropsFxSubView::PropsAnchors) => {
            build_screen_12_props_anchors(props, None)
        }
        StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator) => {
            build_screen_13_particle_fx_creator(props, None)
        }
        StudioRoute::SystemTelemetryTui => build_screen_14_system_telemetry_tui(props, None),
    }
}

fn build_avatar_route(sub: AvatarSubView, props: &StudioViewProps) -> LayoutNode {
    match sub {
        AvatarSubView::Library => build_screen_02_avatar_library(props, None),
        AvatarSubView::OscKalman => build_screen_03_avatar_osc_kalman(props, None),
        AvatarSubView::BoneOffsets => build_screen_04_avatar_bone_offsets(props, None),
        AvatarSubView::SpringBones => build_screen_05_avatar_spring_bones(props, None),
    }
}

fn build_face_route(sub: FaceSubView, props: &StudioViewProps) -> LayoutNode {
    match sub {
        FaceSubView::CameraThresholds => build_screen_06_face_camera_thresholds(props, None),
        FaceSubView::EyesBlink => build_screen_07_face_eyes_blink(props, None),
        FaceSubView::TransitionsSpring => build_screen_08_face_transitions_spring(props, None),
    }
}

fn build_ambiance_route(sub: AmbianceSubView, props: &StudioViewProps) -> LayoutNode {
    match sub {
        AmbianceSubView::Wind => build_screen_09_ambiance_wind(props, None),
        AmbianceSubView::CielabLighting => build_screen_10_ambiance_cielab_lighting(props, None),
        AmbianceSubView::MToonShader => build_screen_11_ambiance_mtoon_shader(props, None),
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::StudioRoute;
    use vstrem_telemetry::LogLevel;
    use vstrem_ui_layout::LayoutNode;
    use vstrem_ui_layout::templates::StudioViewProps;

    use super::{build_live_studio_tree, load_studio_tokens};
    use crate::actor::HeadlessActor;

    fn find_terminal(
        node: &LayoutNode,
    ) -> Option<&vstrem_ui_layout::KittyCompatibleTuiLogTerminal> {
        match node {
            LayoutNode::KittyCompatibleTuiLogTerminal(term) => Some(term),
            LayoutNode::Container { children, .. } | LayoutNode::Box { children, .. } => {
                children.iter().find_map(find_terminal)
            }
            LayoutNode::TonalInspectorCard(card) => card.children.iter().find_map(find_terminal),
            _ => None,
        }
    }

    #[test]
    fn injects_real_daemon_logs_into_screen_14() -> Result<(), String> {
        let (palettes, dims) = load_studio_tokens()?;
        let mut actor = HeadlessActor::new(None);
        actor.store_mut().navigate(StudioRoute::SystemTelemetryTui);
        actor
            .telemetry()
            .0
            .push(LogLevel::Info, "vstrem", "live_daemon_marker");
        let props = StudioViewProps::default_with_tokens(&palettes, &dims);
        let root = build_live_studio_tree(&actor, &props);
        let term = find_terminal(&root).ok_or_else(|| "missing terminal".to_owned())?;
        assert!(
            term.entries
                .iter()
                .any(|e| e.line.contains("live_daemon_marker"))
        );
        Ok(())
    }
}
