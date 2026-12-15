//! Pure bidirectional OSC (`rosc`) address/argument codec for `vstrem` [`AppEvent`]s.

use rosc::{OscMessage, OscPacket, OscType};
use vstrem_domain::{
    AppEvent, AutoBlinkMode, CameraPresetSlot, EmotionPreset, FovDegrees, StageFxKind, UnitFloat,
    WinkState,
};
use vstrem_tokens::TelemetryTokens;

use super::error::IpcError;
use super::translate_parsers::{parse_camera_slot, parse_emotion, parse_fx_kind, parse_wink};

/// Decodes a raw UDP OSC datagram into one or more pure [`AppEvent`]s.
///
/// # Errors
///
/// Returns [`IpcError::Osc`] if the packet is malformed or contains unsupported addresses.
pub fn decode_osc_bytes(bytes: &[u8]) -> Result<Vec<AppEvent>, IpcError> {
    let (_, packet) =
        rosc::decoder::decode_udp(bytes).map_err(|err| IpcError::Osc(err.to_string()))?;
    decode_osc_packet(&packet)
}

/// Decodes an [`OscPacket`] (single message or bundle) into [`AppEvent`]s.
///
/// # Errors
///
/// Returns [`IpcError::Osc`] for unknown addresses or invalid arguments.
pub fn decode_osc_packet(packet: &OscPacket) -> Result<Vec<AppEvent>, IpcError> {
    match packet {
        OscPacket::Message(msg) => Ok(vec![decode_osc_message(msg)?]),
        OscPacket::Bundle(bundle) => {
            let mut events = Vec::new();
            for item in &bundle.content {
                events.extend(decode_osc_packet(item)?);
            }
            Ok(events)
        }
    }
}

/// Decodes a single [`OscMessage`] into a pure [`AppEvent`].
///
/// # Errors
///
/// Returns [`IpcError::Osc`] if the address is unknown or arguments fail validation.
pub fn decode_osc_message(msg: &OscMessage) -> Result<AppEvent, IpcError> {
    match msg.addr.as_str() {
        "/vstrem/camera/preset" => decode_camera_preset(msg),
        "/vstrem/camera/fov" => {
            let fov =
                FovDegrees::new(arg_float(msg, 0)?).map_err(|e| IpcError::Osc(e.to_string()))?;
            Ok(AppEvent::CameraSetFov(fov))
        }
        "/vstrem/expression/emotion" => decode_emotion(msg),
        "/vstrem/expression/wink" => {
            let wink = parse_wink(arg_str(msg, 0)?).map_err(|e| IpcError::Osc(e.to_string()))?;
            Ok(AppEvent::SetWink(wink))
        }
        "/vstrem/expression/blink" => {
            let mode = if arg_bool(msg, 0)? {
                AutoBlinkMode::Enabled
            } else {
                AutoBlinkMode::Disabled
            };
            Ok(AppEvent::SetAutoBlink(mode))
        }
        "/vstrem/motion/recalibrate" => Ok(AppEvent::RecalibratePose),
        "/vstrem/fx/spawn" => decode_fx_spawn(msg),
        "/vstrem/fx/clear" => Ok(AppEvent::ClearStageFx),
        other => Err(IpcError::Osc(format!("unsupported OSC address `{other}`"))),
    }
}

fn decode_camera_preset(msg: &OscMessage) -> Result<AppEvent, IpcError> {
    let slot_i32 = arg_int(msg, 0)?;
    let slot_u8 = u8::try_from(slot_i32)
        .map_err(|_| IpcError::Osc(format!("invalid camera slot {slot_i32}")))?;
    let slot = parse_camera_slot(slot_u8).map_err(|e| IpcError::Osc(e.to_string()))?;
    Ok(AppEvent::SelectCameraPreset(slot))
}

fn decode_emotion(msg: &OscMessage) -> Result<AppEvent, IpcError> {
    let preset = parse_emotion(arg_str(msg, 0)?).map_err(|e| IpcError::Osc(e.to_string()))?;
    let weight = UnitFloat::new(arg_float(msg, 1).unwrap_or(1.0))
        .map_err(|e| IpcError::Osc(e.to_string()))?;
    Ok(AppEvent::SetEmotion { preset, weight })
}

fn decode_fx_spawn(msg: &OscMessage) -> Result<AppEvent, IpcError> {
    let kind = parse_fx_kind(arg_str(msg, 0)?).map_err(|e| IpcError::Osc(e.to_string()))?;
    let ttl_i32 = arg_int(msg, 1).unwrap_or(3_000);
    let ttl_ms = u32::try_from(ttl_i32)
        .ok()
        .filter(|&v| v > 0)
        .ok_or_else(|| IpcError::Osc(format!("invalid ttl_ms {ttl_i32}")))?;
    Ok(AppEvent::SpawnStageFx {
        kind,
        tint: TelemetryTokens::solarized_dark().warn,
        ttl_ms,
    })
}

/// Encodes a supported [`AppEvent`] into an [`OscMessage`] for outbound OSC bridges.
#[must_use]
pub fn encode_osc_message(event: &AppEvent) -> Option<OscMessage> {
    match event {
        AppEvent::SelectCameraPreset(slot) => Some(OscMessage {
            addr: "/vstrem/camera/preset".to_owned(),
            args: vec![OscType::Int(slot_to_i32(*slot))],
        }),
        AppEvent::CameraSetFov(fov) => Some(OscMessage {
            addr: "/vstrem/camera/fov".to_owned(),
            args: vec![OscType::Float(fov.get())],
        }),
        AppEvent::SetEmotion { preset, weight } => Some(OscMessage {
            addr: "/vstrem/expression/emotion".to_owned(),
            args: vec![
                OscType::String(emotion_name(*preset).to_owned()),
                OscType::Float(weight.get()),
            ],
        }),
        AppEvent::SetWink(wink) => Some(OscMessage {
            addr: "/vstrem/expression/wink".to_owned(),
            args: vec![OscType::String(wink_name(*wink).to_owned())],
        }),
        AppEvent::SetAutoBlink(mode) => Some(OscMessage {
            addr: "/vstrem/expression/blink".to_owned(),
            args: vec![OscType::Bool(*mode == AutoBlinkMode::Enabled)],
        }),
        AppEvent::RecalibratePose => Some(OscMessage {
            addr: "/vstrem/motion/recalibrate".to_owned(),
            args: Vec::new(),
        }),
        AppEvent::SpawnStageFx { kind, ttl_ms, .. } => Some(OscMessage {
            addr: "/vstrem/fx/spawn".to_owned(),
            args: vec![
                OscType::String(fx_name(*kind).to_owned()),
                OscType::Int(i32::try_from(*ttl_ms).unwrap_or(i32::MAX)),
            ],
        }),
        AppEvent::ClearStageFx => Some(OscMessage {
            addr: "/vstrem/fx/clear".to_owned(),
            args: Vec::new(),
        }),
        _ => None,
    }
}

const fn slot_to_i32(slot: CameraPresetSlot) -> i32 {
    match slot {
        CameraPresetSlot::Slot1 => 1,
        CameraPresetSlot::Slot2 => 2,
        CameraPresetSlot::Slot3 => 3,
        CameraPresetSlot::Slot4 => 4,
        CameraPresetSlot::Slot5 => 5,
        CameraPresetSlot::Slot6 => 6,
        CameraPresetSlot::Slot7 => 7,
        CameraPresetSlot::Slot8 => 8,
    }
}

const fn emotion_name(preset: EmotionPreset) -> &'static str {
    match preset {
        EmotionPreset::Neutral => "neutral",
        EmotionPreset::Happy => "happy",
        EmotionPreset::Angry => "angry",
        EmotionPreset::Sad => "sad",
        EmotionPreset::Relaxed => "relaxed",
        EmotionPreset::Surprised => "surprised",
    }
}

const fn wink_name(wink: WinkState) -> &'static str {
    match wink {
        WinkState::None => "none",
        WinkState::Left => "left",
        WinkState::Right => "right",
    }
}

const fn fx_name(kind: StageFxKind) -> &'static str {
    match kind {
        StageFxKind::Confetti => "confetti",
        StageFxKind::FloatingEmote => "hearts",
        StageFxKind::SpotlightSweep => "spotlight",
        StageFxKind::Sparkles => "sparkles",
        StageFxKind::AnimatedProp => "prop",
    }
}

fn arg_int(msg: &OscMessage, index: usize) -> Result<i32, IpcError> {
    match msg.args.get(index) {
        Some(OscType::Int(v)) => Ok(*v),
        _ => Err(IpcError::Osc(format!("missing int argument at {index}"))),
    }
}

fn arg_float(msg: &OscMessage, index: usize) -> Result<f32, IpcError> {
    match msg.args.get(index) {
        Some(OscType::Float(v)) => Ok(*v),
        _ => Err(IpcError::Osc(format!("missing float argument at {index}"))),
    }
}

fn arg_str(msg: &OscMessage, index: usize) -> Result<&str, IpcError> {
    match msg.args.get(index) {
        Some(OscType::String(s)) => Ok(s.as_str()),
        _ => Err(IpcError::Osc(format!("missing string argument at {index}"))),
    }
}

fn arg_bool(msg: &OscMessage, index: usize) -> Result<bool, IpcError> {
    match msg.args.get(index) {
        Some(OscType::Bool(b)) => Ok(*b),
        _ => Err(IpcError::Osc(format!("missing bool argument at {index}"))),
    }
}

#[cfg(test)]
mod tests {
    use vstrem_domain::{AppEvent, CameraPresetSlot};

    use super::{decode_osc_message, encode_osc_message};
    use crate::error::IpcError;

    #[test]
    fn encodes_and_decodes_camera_preset_message() -> Result<(), IpcError> {
        let ev = AppEvent::SelectCameraPreset(CameraPresetSlot::Slot4);
        let msg = encode_osc_message(&ev).ok_or_else(|| IpcError::Osc("missing".to_owned()))?;
        assert_eq!(decode_osc_message(&msg)?, ev);
        Ok(())
    }
}
