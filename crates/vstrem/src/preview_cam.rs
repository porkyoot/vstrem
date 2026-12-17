//! Live `V4L2` face-tracking camera preview `PiP` texture and interactive device selector.

use vstrem_adapters::{
    CameraDeviceInfo, PreviewBlitResources, WebcamCapture, list_capture_cameras,
};

/// Width of the live face-tracking camera preview texture in pixels.
const CAM_TEX_WIDTH: u32 = 320;
/// Height of the live face-tracking camera preview texture in pixels.
const CAM_TEX_HEIGHT: u32 = 180;

/// Live camera capture state, GPU `PiP` texture, and interactive camera selector for `--preview-window`.
pub struct FaceCamOverlay {
    devices: Vec<CameraDeviceInfo>,
    selected_idx: Option<usize>,
    capture: Option<WebcamCapture>,
    texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    visible: bool,
    has_frame: bool,
}

impl FaceCamOverlay {
    /// Initializes camera discovery, GPU `PiP` texture, and optionally opens `initial_device`
    /// (or the first discovered `V4L2` camera when `None`).
    #[must_use]
    pub fn new(
        device: &wgpu::Device,
        blit: &PreviewBlitResources,
        initial_device: Option<&str>,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("vstrem_face_cam_tex"),
            size: wgpu::Extent3d {
                width: CAM_TEX_WIDTH,
                height: CAM_TEX_HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = blit.bind_texture(device, &view);

        let mut devices = list_capture_cameras();
        let selected_idx = select_initial_camera(&mut devices, initial_device);
        let mut overlay = Self {
            devices,
            selected_idx,
            capture: None,
            texture,
            bind_group,
            visible: true,
            has_frame: false,
        };
        overlay.open_selected();
        overlay
    }

    /// Cycles through discovered face-tracking cameras (`Off -> Cam 0 -> Cam 1 -> ... -> Off`).
    pub fn cycle_camera(&mut self) -> String {
        if self.devices.is_empty() {
            self.devices = list_capture_cameras();
        }
        self.selected_idx = next_camera_index(self.selected_idx, self.devices.len());
        self.open_selected();
        self.window_title()
    }

    /// Rescans `/sys/class/video4linux` for newly attached or virtual `v4l2loopback` cameras.
    pub fn rescan_cameras(&mut self) -> String {
        let active_path = self
            .selected_idx
            .and_then(|i| self.devices.get(i))
            .map(|d| d.device_path.clone());
        self.devices = list_capture_cameras();
        self.selected_idx = active_path
            .and_then(|p| self.devices.iter().position(|d| d.device_path == p))
            .or_else(|| (!self.devices.is_empty()).then_some(0));
        self.open_selected();
        self.window_title()
    }

    /// Toggles visibility of the camera preview `PiP` overlay.
    pub fn toggle_visible(&mut self) -> String {
        self.visible = !self.visible;
        self.window_title()
    }

    /// Uploads the latest captured `RGBA8` camera frame to the GPU `PiP` texture if available.
    pub fn upload_latest(&mut self, queue: &wgpu::Queue) {
        let Some(frame) = self
            .capture
            .as_ref()
            .and_then(WebcamCapture::take_latest_frame)
        else {
            return;
        };
        if frame.width != CAM_TEX_WIDTH || frame.height != CAM_TEX_HEIGHT {
            return;
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &frame.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(CAM_TEX_WIDTH * 4),
                rows_per_image: Some(CAM_TEX_HEIGHT),
            },
            wgpu::Extent3d {
                width: CAM_TEX_WIDTH,
                height: CAM_TEX_HEIGHT,
                depth_or_array_layers: 1,
            },
        );
        self.has_frame = true;
    }

    /// Returns `true` when the camera preview `PiP` should be drawn onto the preview window.
    #[must_use]
    pub const fn should_draw(&self) -> bool {
        self.visible && self.has_frame && self.selected_idx.is_some()
    }

    /// Returns the `wgpu::BindGroup` for blitting the camera preview `PiP`.
    #[must_use]
    pub const fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    /// Formats the preview window title displaying the selected face-tracking camera and shortcuts.
    #[must_use]
    pub fn window_title(&self) -> String {
        let cam_desc = self
            .selected_idx
            .and_then(|i| self.devices.get(i))
            .map_or_else(
                || "Off".to_owned(),
                |d| {
                    let vis = if self.visible { "" } else { " [Hidden]" };
                    format!("{} ({}){vis}", d.label, d.device_path)
                },
            );
        format!(
            "vstrem — Preview | Face Cam ({}): {cam_desc} [C: Switch, V: Toggle, R: Rescan]",
            self.devices.len()
        )
    }

    fn open_selected(&mut self) {
        self.capture = None;
        self.has_frame = false;
        let Some(dev) = self.selected_idx.and_then(|i| self.devices.get(i)) else {
            return;
        };
        match WebcamCapture::start(&dev.device_path, CAM_TEX_WIDTH, CAM_TEX_HEIGHT) {
            Ok(cap) => {
                tracing::info!(device = %dev.device_path, label = %dev.label, "face_cam_started");
                self.capture = Some(cap);
            }
            Err(err) => {
                tracing::warn!(device = %dev.device_path, error = %err, "face_cam_start_failed");
            }
        }
    }
}

fn select_initial_camera(
    devices: &mut Vec<CameraDeviceInfo>,
    initial_device: Option<&str>,
) -> Option<usize> {
    if let Some(path) = initial_device {
        if let Some(pos) = devices.iter().position(|d| d.device_path == path) {
            return Some(pos);
        }
        devices.push(CameraDeviceInfo {
            device_path: path.to_owned(),
            label: path.to_owned(),
        });
        return Some(devices.len().saturating_sub(1));
    }
    (!devices.is_empty()).then_some(0)
}

const fn next_camera_index(current: Option<usize>, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match current {
        None => Some(0),
        Some(idx) if idx + 1 < count => Some(idx + 1),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use vstrem_adapters::CameraDeviceInfo;

    use super::{next_camera_index, select_initial_camera};

    #[test]
    fn cycles_camera_selection_and_honors_explicit_device_override() {
        assert_eq!(next_camera_index(None, 0), None);
        assert_eq!(next_camera_index(None, 2), Some(0));
        assert_eq!(next_camera_index(Some(0), 2), Some(1));
        assert_eq!(next_camera_index(Some(1), 2), None);

        let mut devs = vec![CameraDeviceInfo {
            device_path: "/dev/video10".to_owned(),
            label: "Phone Camera".to_owned(),
        }];
        assert_eq!(select_initial_camera(&mut devs, None), Some(0));
        assert_eq!(
            select_initial_camera(&mut devs, Some("/dev/video2")),
            Some(1)
        );
        assert_eq!(devs.len(), 2);
    }
}
