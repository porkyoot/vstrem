//! WGSL shaders for VRM `MToon` 1.0 cel-shading (with GPU morph targets + LBS skinning),
//! instanced `StageFxSystem` particles, and fullscreen preview window blitting.

/// `MToon` / Toon VRM vertex + fragment shader with GPU morph target application,
/// linear blend skinning, CIELAB-derived ambient/key/rim lighting, and premultiplied alpha.
pub const VRM_MTOON_WGSL: &str = include_str!("wgsl/vrm_mtoon.wgsl");

/// Instanced billboard particle shader for autonomous `StageFxSystem` alerts.
pub const PARTICLE_WGSL: &str = include_str!("wgsl/particle.wgsl");

/// 3D vector gizmo & attached-prop primitive shader (`StagedTarget` overlays + props).
pub const GIZMO_WGSL: &str = include_str!("wgsl/gizmo.wgsl");

/// Fullscreen texture blit shader for presenting the offscreen avatar in `--preview-window`.
#[cfg(test)]
const BLIT_WGSL: &str = include_str!("wgsl/blit.wgsl");

#[cfg(test)]
mod tests {
    use super::{BLIT_WGSL, GIZMO_WGSL, PARTICLE_WGSL, VRM_MTOON_WGSL};
    use crate::error::AdapterError;
    use crate::renderer::gpu_init::request_best_adapter;

    #[test]
    fn shaders_define_expected_entry_points() {
        assert!(VRM_MTOON_WGSL.contains("fn vs_main"));
        assert!(VRM_MTOON_WGSL.contains("fn fs_main"));
        assert!(PARTICLE_WGSL.contains("fn vs_particle"));
        assert!(PARTICLE_WGSL.contains("fn fs_particle"));
        assert!(GIZMO_WGSL.contains("fn vs_gizmo"));
        assert!(GIZMO_WGSL.contains("fn fs_gizmo"));
        assert!(BLIT_WGSL.contains("fn vs_blit"));
        assert!(BLIT_WGSL.contains("fn fs_blit"));
    }

    #[tokio::test]
    async fn wgsl_3d_shaders_compile_headlessly_in_wgpu() -> Result<(), AdapterError> {
        let instance = wgpu::Instance::default();
        let adapter = request_best_adapter(&instance, None).await?;
        let (device, _queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| AdapterError::GpuInit(e.to_string()))?;
        for (label, source) in [
            ("vrm_mtoon", VRM_MTOON_WGSL),
            ("particle", PARTICLE_WGSL),
            ("gizmo", GIZMO_WGSL),
            ("blit", BLIT_WGSL),
        ] {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
            let info = module.get_compilation_info().await;
            assert!(
                !info
                    .messages
                    .iter()
                    .any(|m| m.message_type == wgpu::CompilationMessageType::Error),
                "WGSL error in {label}: {:?}",
                info.messages
            );
        }
        Ok(())
    }
}
