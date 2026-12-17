//! Shared `wgpu` adapter/device acquisition and surface configuration helpers.

use crate::error::AdapterError;

/// Acquired `wgpu` adapter, device, and command queue.
pub struct AcquiredGpuDevice {
    /// Selected hardware or software fallback adapter.
    pub adapter: wgpu::Adapter,
    /// Logical GPU device.
    pub device: wgpu::Device,
    /// Primary submission queue.
    pub queue: wgpu::Queue,
}

/// Requests the best available `wgpu::Adapter` (hardware first, then software fallback).
///
/// # Errors
///
/// Returns [`AdapterError::GpuInit`] if neither hardware nor software adapter is available.
pub async fn request_best_adapter(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, AdapterError> {
    let hw = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        })
        .await;
    if let Ok(adapter) = hw {
        return Ok(adapter);
    }
    instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface,
            force_fallback_adapter: true,
            apply_limit_buckets: false,
        })
        .await
        .map_err(|e| AdapterError::GpuInit(format!("no hardware or fallback adapter: {e}")))
}

/// Acquires a `wgpu` adapter, device, and queue asynchronously.
///
/// # Errors
///
/// Returns [`AdapterError::GpuInit`] if adapter or device creation fails.
pub async fn request_adapter_and_device(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
) -> Result<AcquiredGpuDevice, AdapterError> {
    let adapter = request_best_adapter(instance, compatible_surface).await?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .await
        .map_err(|e| AdapterError::GpuInit(format!("request_device: {e}")))?;
    Ok(AcquiredGpuDevice {
        adapter,
        device,
        queue,
    })
}

/// Executes an async `wgpu` initialization future synchronously on a single-threaded runtime.
///
/// # Errors
///
/// Returns [`AdapterError::GpuInit`] if the Tokio runtime cannot be constructed.
pub fn block_on_wgpu<F: std::future::Future>(fut: F) -> Result<F::Output, AdapterError> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| AdapterError::GpuInit(format!("tokio init: {e}")))?;
    Ok(rt.block_on(fut))
}

/// Synchronously acquires a `wgpu` adapter, device, and queue using a local single-threaded runtime.
///
/// # Errors
///
/// Returns [`AdapterError::GpuInit`] if runtime, adapter, or device creation fails.
pub fn acquire_gpu_device_blocking(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
) -> Result<AcquiredGpuDevice, AdapterError> {
    block_on_wgpu(request_adapter_and_device(instance, compatible_surface))?
}

/// Builds a standard `wgpu::SurfaceConfiguration` for `surface` and `adapter`.
#[must_use]
pub fn build_surface_config(
    surface: &wgpu::Surface<'_>,
    adapter: &wgpu::Adapter,
    width: u32,
    height: u32,
) -> wgpu::SurfaceConfiguration {
    let caps = surface.get_capabilities(adapter);
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: caps
            .formats
            .first()
            .copied()
            .unwrap_or(wgpu::TextureFormat::Bgra8UnormSrgb),
        width: width.max(1),
        height: height.max(1),
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: caps
            .alpha_modes
            .first()
            .copied()
            .unwrap_or(wgpu::CompositeAlphaMode::Auto),
        view_formats: Vec::new(),
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::block_on_wgpu;

    #[test]
    fn block_on_wgpu_executes_future_synchronously() -> Result<(), crate::error::AdapterError> {
        let val = block_on_wgpu(async { 42_u32 })?;
        assert_eq!(val, 42);
        Ok(())
    }
}
