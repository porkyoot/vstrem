//! Zero-copy dual-pass `wgpu` (`LiveTarget` + `StagedTarget`) + `PipeWireVideoSink` host.

use std::sync::Arc;

use egui::TextureId;
use egui_wgpu::Renderer as EguiWgpuRenderer;
use vstrem_adapters::ui_painter::ViewportTextures;
use vstrem_adapters::{
    LoadedVrmAsset, OffscreenTargets, PipeWireConfig, PipeWireVideoSink, RenderConfig,
    RenderPassOptions, RenderedFrame, VrmRenderer, active_prop_world_center,
    create_offscreen_targets, readback_offscreen_rgba, resolve_bone_world,
};
use vstrem_domain::{
    AppState, AvatarSubView, FaceSubView, PipeWireTransportMode, PropsFxSubView, ShaderDebugView,
    StudioRoute, TurntableState,
};

pub use crate::studio_config::{StudioConfig, parse_cli_ui_locale};

/// Borrowed inputs for [`StudioDualTargets::render_passes`].
pub struct VrmPassParams<'a> {
    /// Authoritative `live` state (`PipeWire` + `LivePiP` + `screen-01`).
    pub live: &'a AppState,
    /// Sandbox `staged` state (`StageViewportSlot` on staging views).
    pub staged: &'a AppState,
    /// Active 2-level Studio route.
    pub route: StudioRoute,
    /// Newly loaded VRM asset waiting for GPU upload, if any.
    pub new_vrm: Option<LoadedVrmAsset>,
    /// Elapsed frame delta in seconds.
    pub dt_s: f32,
    /// Diagnostic `MToon` view applied exclusively to `StagedTarget` (never `LiveTarget`).
    pub debug_view: ShaderDebugView,
    /// Pedestal turntable presentation state (`screen-02` `StagedTarget` only).
    pub turntable: TurntableState,
    /// Master `PipeWire` virtual camera toggle (`shell.virtual_camera_enabled`).
    pub virtual_camera_enabled: bool,
}

/// Dual offscreen `wgpu` targets (`Live` + `Staged`) registered zero-copy into `egui_wgpu`.
pub struct StudioDualTargets {
    vrm_renderer: VrmRenderer,
    live_target: OffscreenTargets,
    staged_target: OffscreenTargets,
    live_tex_id: TextureId,
    staged_tex_id: TextureId,
    pipewire_sink: PipeWireVideoSink,
    turntable_yaw_rad: f32,
}

impl StudioDualTargets {
    /// Creates `LiveTarget` and `StagedTarget` on a single shared `wgpu::Device` / `Queue`
    /// and registers both texture views zero-copy into `egui_wgpu`.
    #[must_use]
    pub fn new(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        egui_wgpu: &mut EguiWgpuRenderer,
        cfg: StudioConfig,
    ) -> Self {
        let vrm_w = cfg.width.clamp(320, 1280);
        let vrm_h = cfg.height.clamp(180, 720);
        let live_target = create_offscreen_targets(&device, vrm_w, vrm_h);
        let staged_target = create_offscreen_targets(&device, vrm_w, vrm_h);
        let live_tex_id = egui_wgpu.register_native_texture(
            &device,
            &live_target.color_view,
            wgpu::FilterMode::Linear,
        );
        let staged_tex_id = egui_wgpu.register_native_texture(
            &device,
            &staged_target.color_view,
            wgpu::FilterMode::Linear,
        );
        let vrm_renderer = VrmRenderer::from_device(
            device,
            queue,
            RenderConfig {
                width: vrm_w,
                height: vrm_h,
            },
        );
        let pipewire_sink = PipeWireVideoSink::open(PipeWireConfig {
            width: vrm_w,
            height: vrm_h,
            ..PipeWireConfig::default()
        });
        Self {
            vrm_renderer,
            live_target,
            staged_target,
            live_tex_id,
            staged_tex_id,
            pipewire_sink,
            turntable_yaw_rad: 0.0,
        }
    }

    /// Uploads a [`LoadedVrmAsset`] to the shared 3D `VrmRenderer`.
    pub fn load_avatar(&mut self, asset: LoadedVrmAsset) {
        self.vrm_renderer.load_avatar(asset);
    }

    /// Returns `true` when the `PipeWire` video output stream is actively connected.
    #[must_use]
    pub const fn pipewire_active(&self) -> bool {
        self.pipewire_sink.is_active()
    }

    /// Returns the honest negotiated `PipeWire` transport mode.
    #[must_use]
    pub const fn pipewire_transport_mode(&self) -> PipeWireTransportMode {
        self.pipewire_sink.mode()
    }

    /// Resolves the active 3D interactive gizmo world origin for `route` (`screen-04`, `07`, `12`).
    #[must_use]
    pub fn active_gizmo_origin(&self, route: StudioRoute, staged: &AppState) -> Option<glam::Vec3> {
        let (asset, world) = self.vrm_renderer.staged_pose_snapshot();
        match route {
            StudioRoute::Avatar(AvatarSubView::BoneOffsets) => Some(resolve_bone_world(
                staged.tracking_tuning.selected_bone,
                asset,
                world,
            )),
            StudioRoute::Face(FaceSubView::EyesBlink) => Some(staged.tracking_tuning.gaze_target),
            StudioRoute::PropsFx(PropsFxSubView::PropsAnchors) => {
                Some(active_prop_world_center(staged, asset, world))
            }
            _ => None,
        }
    }

    /// Renders `LiveTarget` (always) and `StagedTarget` (only on staging routes), returning
    /// zero-copy `egui::TextureId`s. Triggers CPU readback only when `PipeWire` is active.
    pub fn render_passes(&mut self, params: VrmPassParams<'_>) -> ViewportTextures {
        if let Some(asset) = params.new_vrm {
            self.vrm_renderer.load_avatar(asset);
        }
        self.pipewire_sink
            .set_enabled(params.virtual_camera_enabled);
        self.vrm_renderer
            .render_to_target(&self.live_target, params.live, params.dt_s);
        if params.virtual_camera_enabled && self.pipewire_sink.is_active() {
            self.submit_live_to_pipewire();
        }
        let main_id = if should_render_staged_pass(params.route) {
            let is_library = params.route == StudioRoute::Avatar(AvatarSubView::Library);
            if is_library && params.dt_s.is_finite() && params.dt_s > 0.0 {
                let vel = params.turntable.angular_velocity_rad_s();
                self.turntable_yaw_rad = vel
                    .mul_add(params.dt_s, self.turntable_yaw_rad)
                    .rem_euclid(std::f32::consts::TAU);
            }
            let staged_opts = RenderPassOptions {
                debug_view: params.debug_view,
                turntable_yaw_rad: if is_library {
                    self.turntable_yaw_rad
                } else {
                    0.0
                },
                use_staged_springs: true,
                gizmo_route: Some(params.route),
            };
            self.vrm_renderer.render_to_target_with_options(
                &self.staged_target,
                params.staged,
                params.dt_s,
                staged_opts,
            );
            self.staged_tex_id
        } else {
            self.live_tex_id
        };
        ViewportTextures {
            main: Some(main_id),
            live_pip: Some(self.live_tex_id),
        }
    }

    /// Reads back the transparent `LiveTarget` RGBA8 buffer on demand (for E2E verification).
    /// # Errors
    /// Returns an error string if GPU staging buffer mapping fails.
    pub fn readback_live(&self) -> Result<RenderedFrame, String> {
        readback_offscreen_rgba(
            self.vrm_renderer.device(),
            self.vrm_renderer.queue(),
            &self.live_target,
        )
        .map_err(|e| e.to_string())
    }

    /// Reads back the transparent `StagedTarget` RGBA8 buffer on demand (for E2E verification).
    /// # Errors
    /// Returns an error string if GPU staging buffer mapping fails.
    pub fn readback_staged(&self) -> Result<RenderedFrame, String> {
        readback_offscreen_rgba(
            self.vrm_renderer.device(),
            self.vrm_renderer.queue(),
            &self.staged_target,
        )
        .map_err(|e| e.to_string())
    }

    fn submit_live_to_pipewire(&mut self) {
        match self.readback_live() {
            Ok(frame) => {
                if let Err(err) =
                    self.pipewire_sink
                        .submit_rgba_frame(frame.width, frame.height, &frame.rgba)
                {
                    tracing::warn!(error = %err, "studio_pipewire_submit_failed");
                }
            }
            Err(err) => tracing::warn!(error = %err, "studio_pipewire_readback_failed"),
        }
    }
}

/// Returns `true` when `StagedTarget` must be rendered (`Avatar`, `Face`, `Ambiance`, `PropsFx`).
#[must_use]
fn should_render_staged_pass(route: StudioRoute) -> bool {
    !route.is_direct_live() && route != StudioRoute::SystemTelemetryTui
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{NavDestination, StudioRoute};

    use super::should_render_staged_pass;

    #[test]
    fn staged_pass_skips_live_and_system_tui_routes() {
        assert!(!should_render_staged_pass(StudioRoute::LiveStudio));
        assert!(!should_render_staged_pass(StudioRoute::SystemTelemetryTui));
        for dest in [
            NavDestination::Avatar,
            NavDestination::Face,
            NavDestination::Ambiance,
            NavDestination::PropsFx,
        ] {
            assert!(should_render_staged_pass(StudioRoute::default_for(dest)));
        }
    }
}
