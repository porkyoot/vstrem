//! 4 resolution-independent `WGSL` SDF shaders and uniform descriptors (`bytemuck`).

use bytemuck::{Pod, Zeroable};

/// Identifies which of the 4 `WGSL` SDF primitives a quad renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum SdfShaderKind {
    /// Alpha transparency checkerboard (`checker_a` / `checker_b`).
    AlphaCheckerboard = 0,
    /// Perceptual CIELAB radial color picker (`L*` ring + `a*b*` disc).
    CielabRadialPicker = 1,
    /// Shaded 3D orbital XY direction sphere with equatorial grid & pin.
    OrbitalDirectionSphere = 2,
    /// M3 spring & speed acceleration curve editor (`Base03` grid + Cyan curve).
    SpringSpeedCurve = 3,
}

/// GPU uniform buffer shared across all 4 `WGSL` SDF fragment shaders.
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct SdfUniforms {
    /// Primary linear RGBA color (e.g. `checker_a`, `Base03`, or `primary` Cyan).
    pub color_a: [f32; 4],
    /// Secondary linear RGBA color (e.g. `checker_b`, `surface_container`, or `tertiary` Magenta).
    pub color_b: [f32; 4],
    /// Accent linear RGBA color (e.g. Cyan curve / focus pin).
    pub accent: [f32; 4],
    /// Generic shader parameters (`[p0, p1, p2, kind_as_f32]`).
    pub params: [f32; 4],
}

/// Canonical `WGSL` vertex + fragment shader implementing the 4 crisp SDF primitives.
pub const SDF_WGSL_SOURCE: &str = include_str!("wgsl/sdf_primitives.wgsl");

#[cfg(test)]
mod tests {
    use super::{SDF_WGSL_SOURCE, SdfShaderKind, SdfUniforms};
    use crate::error::AdapterError;
    use crate::request_best_adapter;

    #[test]
    fn wgsl_source_contains_all_four_sdf_entrypoints() {
        assert!(SDF_WGSL_SOURCE.contains("sdf_checker"));
        assert!(SDF_WGSL_SOURCE.contains("sdf_cielab_picker"));
        assert!(SDF_WGSL_SOURCE.contains("sdf_orbital_sphere"));
        assert!(SDF_WGSL_SOURCE.contains("sdf_spring_curve"));
        assert_eq!(std::mem::size_of::<SdfUniforms>(), 64);
        assert_eq!(SdfShaderKind::SpringSpeedCurve as u32, 3);
    }

    #[tokio::test]
    async fn wgsl_sdf_shader_compiles_headlessly_in_wgpu() -> Result<(), AdapterError> {
        let instance = wgpu::Instance::default();
        let adapter = request_best_adapter(&instance, None).await?;
        let (device, _queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| AdapterError::GpuInit(e.to_string()))?;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sdf_primitives"),
            source: wgpu::ShaderSource::Wgsl(SDF_WGSL_SOURCE.into()),
        });
        let info = module.get_compilation_info().await;
        assert!(
            !info
                .messages
                .iter()
                .any(|m| m.message_type == wgpu::CompilationMessageType::Error),
            "WGSL error in sdf_primitives: {:?}",
            info.messages
        );
        Ok(())
    }
}
