//! `egui` texture bridge and `StudioCamdFeed` state for `screen-06` live camera debug frames.

use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use vstrem_adapters::ui_painter::{CamdDebugOverlay, CamdDebugView};
use vstrem_domain::{FaceCameraSource, FaceSubView, StudioRoute};
use vstrem_ipc::{CamdDebugFrame, default_camd_debug_socket_path};

use crate::actor::HeadlessActor;
use crate::camd_debug_socket::CamdDebugClient;

/// Manages live or injected `CamdDebugFrame` state and its `egui::TextureHandle` for `StudioFrameDriver`.
pub struct StudioCamdFeed {
    client: Option<CamdDebugClient>,
    socket_hint: String,
    current: Option<CamdDebugFrame>,
    uploaded_seq: Option<u64>,
    texture: Option<TextureHandle>,
    injected_mode: bool,
}

impl StudioCamdFeed {
    /// Creates a live feed connected on demand to the default `$XDG_RUNTIME_DIR/vstrem-camd-debug.sock`.
    #[must_use]
    pub fn new_live() -> Self {
        let path = default_camd_debug_socket_path();
        let socket_hint = path.display().to_string();
        Self {
            client: Some(CamdDebugClient::spawn(path)),
            socket_hint,
            current: None,
            uploaded_seq: None,
            texture: None,
            injected_mode: false,
        }
    }

    /// Creates a headless feed without spawning background socket threads (for deterministic E2E tests).
    #[must_use]
    pub fn new_headless() -> Self {
        let path = default_camd_debug_socket_path();
        Self {
            client: None,
            socket_hint: path.display().to_string(),
            current: None,
            uploaded_seq: None,
            texture: None,
            injected_mode: false,
        }
    }

    /// Injects a deterministic [`CamdDebugFrame`] (used by headless visual E2E tests).
    pub fn inject_frame(&mut self, frame: Option<CamdDebugFrame>) {
        self.injected_mode = frame.is_some();
        self.current = frame;
        self.uploaded_seq = None;
    }

    /// Returns [`CamdDebugOverlay`] synced to `actor`'s active route and `FaceCameraSource`.
    pub fn sync_for_actor(
        &mut self,
        egui_ctx: &Context,
        actor: &HeadlessActor,
    ) -> Option<CamdDebugOverlay<'_>> {
        let store = actor.store();
        let on_screen_06 = store.shell().route == StudioRoute::Face(FaceSubView::CameraThresholds);
        let cam_src = store.staged().tracking_tuning.camera_source;
        self.sync_and_overlay(
            egui_ctx,
            on_screen_06 && cam_src == FaceCameraSource::Webcam,
        )
    }

    fn sync_and_overlay(
        &mut self,
        egui_ctx: &Context,
        wants_webcam: bool,
    ) -> Option<CamdDebugOverlay<'_>> {
        if let Some(client) = self.client.as_ref() {
            client.set_active(wants_webcam && !self.injected_mode);
            if wants_webcam
                && !self.injected_mode
                && let Some(next) = client.take_latest()
            {
                self.current = Some(next);
            }
        }
        if !wants_webcam {
            return None;
        }
        let Some(frame) = self.current.as_ref() else {
            return Some(CamdDebugOverlay::Waiting {
                socket_path: &self.socket_hint,
            });
        };
        if self.uploaded_seq != Some(frame.meta.seq) || self.texture.is_none() {
            let img = rgb8_to_color_image(
                frame.meta.thumb_w,
                frame.meta.thumb_h,
                &frame.rgb_thumb,
                frame.meta.mirror_x,
            );
            match self.texture.as_mut() {
                Some(handle) => handle.set(img, TextureOptions::LINEAR),
                None => {
                    self.texture =
                        Some(egui_ctx.load_texture("camd_debug_rgb", img, TextureOptions::LINEAR));
                }
            }
            self.uploaded_seq = Some(frame.meta.seq);
        }
        let Some(tex) = self.texture.as_ref() else {
            return Some(CamdDebugOverlay::Waiting {
                socket_path: &self.socket_hint,
            });
        };
        Some(CamdDebugOverlay::Live(CamdDebugView {
            texture: tex.id(),
            meta: &frame.meta,
            landmarks_norm: &frame.landmarks_norm,
        }))
    }
}

fn rgb8_to_color_image(w: u32, h: u32, rgb: &[u8], mirror_x: bool) -> ColorImage {
    let width = usize::try_from(w.max(1)).unwrap_or(1);
    let height = usize::try_from(h.max(1)).unwrap_or(1);
    let mut pixels = vec![0_u8; width.saturating_mul(height).saturating_mul(3)];
    if rgb.len() >= pixels.len() {
        for y in 0..height {
            for x in 0..width {
                let src_x = if mirror_x { width - 1 - x } else { x };
                let src = (y * width + src_x) * 3;
                let dst = (y * width + x) * 3;
                pixels[dst..dst + 3].copy_from_slice(&rgb[src..src + 3]);
            }
        }
    }
    ColorImage::from_rgb([width, height], &pixels)
}

#[cfg(test)]
mod tests {
    use super::rgb8_to_color_image;

    #[test]
    fn converts_and_mirrors_rgb8_into_color_image() {
        let rgb = vec![10, 20, 30, 200, 150, 100];
        let mirrored = rgb8_to_color_image(2, 1, &rgb, true);
        assert_eq!(mirrored.resolution(), [2, 1]);
        assert_eq!(mirrored.pixels()[0].r(), 200);
        assert_eq!(mirrored.pixels()[1].r(), 10);
    }
}
