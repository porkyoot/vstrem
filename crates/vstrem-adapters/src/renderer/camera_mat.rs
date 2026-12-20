//! Pure orbit camera view-projection matrix math for the 3D VRM stage.

use glam::{Mat4, Vec3, Vec4};
use vstrem_domain::{CameraProjection, StageCameraState};

/// Computes the camera `view_proj` matrix and world-space eye position from [`StageCameraState`].
#[must_use]
pub fn compute_camera_matrices(camera: &StageCameraState, viewport_aspect: f32) -> (Mat4, Vec3) {
    let aspect = if viewport_aspect.is_finite() && viewport_aspect > 0.05 {
        viewport_aspect
    } else {
        camera.aspect_ratio.ratio()
    };
    let dist = camera.distance.clamp(0.2, 20.0);
    let pitch = camera.pitch_rad.clamp(-1.45, 1.45);
    let yaw = camera.yaw_rad;

    let offset = Vec3::new(
        dist * pitch.cos() * yaw.sin(),
        dist * pitch.sin(),
        dist * pitch.cos() * yaw.cos(),
    );
    let eye = camera.target + offset;
    let view = look_at_rh(eye, camera.target, Vec3::Y);
    let fov_rad = camera.fov.get().to_radians();
    let proj = match camera.projection {
        CameraProjection::Perspective => perspective_rh(fov_rad, aspect, 0.05, 50.0),
        CameraProjection::Orthographic => {
            let half_h = dist * (fov_rad * 0.5).tan();
            orthographic_rh(half_h * aspect, half_h, 0.05, 50.0)
        }
    };
    (proj * view, eye)
}

fn orthographic_rh(half_w: f32, half_h: f32, z_near: f32, z_far: f32) -> Mat4 {
    let inv_z = 1.0 / (z_far - z_near);
    Mat4::from_cols(
        Vec4::new(1.0 / half_w.max(1e-4), 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0 / half_h.max(1e-4), 0.0, 0.0),
        Vec4::new(0.0, 0.0, -inv_z, 0.0),
        Vec4::new(0.0, 0.0, -z_near * inv_z, 1.0),
    )
}

fn look_at_rh(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    let f = (center - eye).normalize_or_zero();
    let s = f.cross(up).normalize_or_zero();
    let u = s.cross(f);
    Mat4::from_cols(
        Vec4::new(s.x, u.x, -f.x, 0.0),
        Vec4::new(s.y, u.y, -f.y, 0.0),
        Vec4::new(s.z, u.z, -f.z, 0.0),
        Vec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    )
}

fn perspective_rh(fov_y_rad: f32, aspect: f32, z_near: f32, z_far: f32) -> Mat4 {
    let f = 1.0 / (fov_y_rad * 0.5).tan();
    let r = z_far / (z_near - z_far);
    Mat4::from_cols(
        Vec4::new(f / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, r, -1.0),
        Vec4::new(0.0, 0.0, r * z_near, 0.0),
    )
}

#[cfg(test)]
mod tests {
    use vstrem_domain::StageCameraState;

    use super::compute_camera_matrices;

    #[test]
    fn computes_finite_view_projection_looking_at_avatar() {
        let mut cam = StageCameraState::default();
        let (vp, eye) = compute_camera_matrices(&cam, 16.0 / 9.0);
        assert!(vp.is_finite());
        assert!(eye.is_finite());
        assert!(eye.z > 0.0);
        cam.projection = vstrem_domain::CameraProjection::Orthographic;
        let (ortho_vp, ortho_eye) = compute_camera_matrices(&cam, 16.0 / 9.0);
        assert!(ortho_vp.is_finite());
        assert_eq!(ortho_eye, eye);
        assert!((ortho_vp.col(3).w - 1.0).abs() < 1e-5);
    }
}
