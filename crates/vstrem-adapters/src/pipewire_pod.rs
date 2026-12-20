//! `PipeWire` SPA `EnumFormat` pod builder for `RGBA` video frames.

use pipewire::spa;
use spa::param::video::VideoFormat;
use spa::pod::{Property, Value};
use vstrem_domain::PipeWireTransportMode;

/// Detected `PipeWire` runtime and `DMA-BUF` file-descriptor export probe result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PipeWireProbe {
    /// Whether a local `PipeWire` daemon socket is reachable.
    pub runtime_available: bool,
    /// Whether a real GPU `SPA_DATA_DmaBuf` file descriptor was negotiated (never faked via env).
    pub dmabuf_fd_exported: bool,
}

/// Pure transport negotiation policy between `DMA-BUF`, CPU shared-memory `RGBA8`, and `Disconnected`.
#[must_use]
pub const fn negotiate_transport_mode(
    probe: PipeWireProbe,
    prefer_dma_buf: bool,
) -> PipeWireTransportMode {
    if !probe.runtime_available {
        return PipeWireTransportMode::Disconnected;
    }
    if prefer_dma_buf && probe.dmabuf_fd_exported {
        PipeWireTransportMode::DmaBuf
    } else {
        PipeWireTransportMode::CpuShmRgba
    }
}

pub fn probe_pipewire_runtime() -> bool {
    std::env::var_os("XDG_RUNTIME_DIR")
        .is_some_and(|dir| std::path::Path::new(&dir).join("pipewire-0").exists())
}

/// Parameters required by the background `PipeWire` video producer thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeWireStreamParams {
    pub node_name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

pub fn build_rgba_format_pod(params: &PipeWireStreamParams) -> Result<Vec<u8>, String> {
    let properties = vec![
        Property::new(
            spa::sys::SPA_FORMAT_mediaType,
            Value::Id(spa::utils::Id(spa::sys::SPA_MEDIA_TYPE_video)),
        ),
        Property::new(
            spa::sys::SPA_FORMAT_mediaSubtype,
            Value::Id(spa::utils::Id(spa::sys::SPA_MEDIA_SUBTYPE_raw)),
        ),
        Property::new(
            spa::sys::SPA_FORMAT_VIDEO_format,
            Value::Id(spa::utils::Id(VideoFormat::RGBA.as_raw())),
        ),
        Property::new(
            spa::sys::SPA_FORMAT_VIDEO_size,
            Value::Rectangle(spa::utils::Rectangle {
                width: params.width.max(1),
                height: params.height.max(1),
            }),
        ),
        Property::new(
            spa::sys::SPA_FORMAT_VIDEO_framerate,
            Value::Fraction(spa::utils::Fraction {
                num: params.fps.max(1),
                denom: 1,
            }),
        ),
    ];
    let obj = Value::Object(spa::pod::Object {
        type_: spa::sys::SPA_TYPE_OBJECT_Format,
        id: spa::sys::SPA_PARAM_EnumFormat,
        properties,
    });
    let (cursor, _) =
        spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &obj)
            .map_err(|_| "pod serialize failed".to_owned())?;
    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use super::{PipeWireStreamParams, build_rgba_format_pod};

    #[test]
    fn serializes_valid_spa_rgba_video_format_pod() -> Result<(), String> {
        let pod = build_rgba_format_pod(&PipeWireStreamParams {
            node_name: "vstrem-test".to_owned(),
            width: 640,
            height: 480,
            fps: 60,
        })?;
        assert_ne!(pod, Vec::<u8>::new());
        Ok(())
    }
}
