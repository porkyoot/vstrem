//! Pure OSC/VMC (`rosc`) tracking packet decoder (`OscPacket -> Option<AppEvent>`).
//!
//! Supports VMC protocol (`/VMC/Ext/Bone/Pos`, `/VMC/Ext/Tra/Pos`, `/VMC/Ext/Blend/Val`),
//! `VRChat` Face Tracking v2 (`/avatar/parameters/FT/v2/*`), and native `/vstrem/*` addresses.

use glam::{Quat, Vec3};
use rosc::{OscMessage, OscPacket, OscType};
use vstrem_domain::{AppEvent, ArkitBlendshape, EmotionPreset, UnitFloat};
use vstrem_ipc::decode_osc_message;

/// Default UDP port for VMC / OSC face and bone tracking.
pub const DEFAULT_OSC_PORT: u16 = 39539;

/// Decodes a single [`OscPacket`] into the first recognized [`AppEvent`], if any.
#[must_use]
pub fn decode_vmc_packet(packet: &OscPacket) -> Option<AppEvent> {
    match packet {
        OscPacket::Message(msg) => decode_vmc_message(msg),
        OscPacket::Bundle(bundle) => bundle.content.iter().find_map(decode_vmc_packet),
    }
}

/// Decodes all recognized [`AppEvent`]s from a raw UDP OSC datagram (single message or bundle).
#[must_use]
pub fn decode_vmc_bytes(bytes: &[u8]) -> Vec<AppEvent> {
    let Ok((_, packet)) = rosc::decoder::decode_udp(bytes) else {
        return Vec::new();
    };
    let mut events = Vec::new();
    collect_packet_events(&packet, &mut events);
    events
}

fn collect_packet_events(packet: &OscPacket, out: &mut Vec<AppEvent>) {
    match packet {
        OscPacket::Message(msg) => {
            if let Some(ev) = decode_vmc_message(msg) {
                out.push(ev);
            }
        }
        OscPacket::Bundle(bundle) => {
            for item in &bundle.content {
                collect_packet_events(item, out);
            }
        }
    }
}

/// Pure decoder mapping a single VMC, `VRChat` FT v2, or `/vstrem/*` [`OscMessage`]
/// to an [`AppEvent`].
#[must_use]
pub fn decode_vmc_message(msg: &OscMessage) -> Option<AppEvent> {
    match msg.addr.as_str() {
        "/VMC/Ext/Bone/Pos" => decode_vmc_bone_pos(msg),
        "/VMC/Ext/Tra/Pos" => decode_vmc_tracker_pos(msg),
        "/VMC/Ext/Blend/Val" => decode_vmc_blend_val(msg),
        addr if addr.starts_with("/avatar/parameters/FT/v2/") => decode_ft_v2(addr, msg),
        _ => decode_osc_message(msg).ok(),
    }
}

fn decode_vmc_bone_pos(msg: &OscMessage) -> Option<AppEvent> {
    let bone_name = arg_str(msg, 0)?;
    let (pos, rot) = parse_pose_args(msg)?;
    if bone_name.eq_ignore_ascii_case("Head") {
        Some(AppEvent::SetHeadRotation(rot))
    } else if bone_name.eq_ignore_ascii_case("Hips") || bone_name.eq_ignore_ascii_case("Root") {
        Some(AppEvent::SetRootPose {
            position: pos,
            rotation: rot,
        })
    } else {
        None
    }
}

fn decode_vmc_tracker_pos(msg: &OscMessage) -> Option<AppEvent> {
    let _tracker_name = arg_str(msg, 0)?;
    let (pos, rot) = parse_pose_args(msg)?;
    Some(AppEvent::SetRootPose {
        position: pos,
        rotation: rot,
    })
}

fn decode_vmc_blend_val(msg: &OscMessage) -> Option<AppEvent> {
    let name = arg_str(msg, 0)?;
    let raw = arg_f32(msg, 1)?;
    if !raw.is_finite() {
        return None;
    }
    let weight = UnitFloat::clamped(raw);
    if let Some(preset) = parse_vmc_emotion(name) {
        return Some(AppEvent::SetEmotion { preset, weight });
    }
    let shape = parse_vmc_blendshape(name)?;
    Some(AppEvent::SetBlendshape { shape, weight })
}

fn decode_ft_v2(addr: &str, msg: &OscMessage) -> Option<AppEvent> {
    let param = addr.strip_prefix("/avatar/parameters/FT/v2/")?;
    let raw = arg_f32(msg, 0)?;
    if !raw.is_finite() {
        return None;
    }
    let shape = parse_ft_v2_param(param)?;
    Some(AppEvent::SetBlendshape {
        shape,
        weight: UnitFloat::clamped(raw),
    })
}

fn parse_pose_args(msg: &OscMessage) -> Option<(Vec3, Quat)> {
    let px = arg_f32(msg, 1)?;
    let py = arg_f32(msg, 2)?;
    let pz = arg_f32(msg, 3)?;
    let qx = arg_f32(msg, 4)?;
    let qy = arg_f32(msg, 5)?;
    let qz = arg_f32(msg, 6)?;
    let qw = arg_f32(msg, 7)?;
    let pos = Vec3::new(px, py, pz);
    let q = Quat::from_xyzw(qx, qy, qz, qw);
    if !pos.is_finite() || !q.is_finite() || q.length_squared() <= 1e-6 {
        return None;
    }
    Some((pos, q.normalize()))
}

fn parse_vmc_emotion(name: &str) -> Option<EmotionPreset> {
    match name.to_ascii_lowercase().as_str() {
        "happy" | "joy" => Some(EmotionPreset::Happy),
        "angry" => Some(EmotionPreset::Angry),
        "sad" | "sorrow" => Some(EmotionPreset::Sad),
        "relaxed" | "fun" => Some(EmotionPreset::Relaxed),
        "surprised" => Some(EmotionPreset::Surprised),
        "neutral" => Some(EmotionPreset::Neutral),
        _ => None,
    }
}

fn parse_vmc_blendshape(name: &str) -> Option<ArkitBlendshape> {
    match name.to_ascii_lowercase().as_str() {
        "blinkleft" | "blink_l" | "eyeblinkleft" => Some(ArkitBlendshape::EyeBlinkLeft),
        "blinkright" | "blink_r" | "eyeblinkright" => Some(ArkitBlendshape::EyeBlinkRight),
        "aa" | "a" | "jawopen" => Some(ArkitBlendshape::JawOpen),
        "ih" | "i" | "mouthsmileleft" => Some(ArkitBlendshape::MouthSmileLeft),
        "ou" | "u" | "mouthfunnel" => Some(ArkitBlendshape::MouthFunnel),
        "ee" | "e" | "mouthstretchleft" => Some(ArkitBlendshape::MouthStretchLeft),
        "oh" | "o" | "mouthpucker" => Some(ArkitBlendshape::MouthPucker),
        other => ArkitBlendshape::ALL
            .into_iter()
            .find(|shape| format!("{shape:?}").to_ascii_lowercase() == other),
    }
}

const FT_V2_PARAMS: &[(&str, ArkitBlendshape)] = &[
    ("EyeClosedLeft", ArkitBlendshape::EyeBlinkLeft),
    ("EyeClosedRight", ArkitBlendshape::EyeBlinkRight),
    ("EyeWideLeft", ArkitBlendshape::EyeWideLeft),
    ("EyeWideRight", ArkitBlendshape::EyeWideRight),
    ("JawOpen", ArkitBlendshape::JawOpen),
    ("MouthSmileLeft", ArkitBlendshape::MouthSmileLeft),
    ("MouthSmileRight", ArkitBlendshape::MouthSmileRight),
    ("MouthFrownLeft", ArkitBlendshape::MouthFrownLeft),
    ("MouthFrownRight", ArkitBlendshape::MouthFrownRight),
    ("BrowInnerUp", ArkitBlendshape::BrowInnerUp),
    ("CheekPuff", ArkitBlendshape::CheekPuff),
];

fn parse_ft_v2_param(param: &str) -> Option<ArkitBlendshape> {
    FT_V2_PARAMS
        .iter()
        .find_map(|&(name, shape)| (name == param).then_some(shape))
}

fn arg_str(msg: &OscMessage, index: usize) -> Option<&str> {
    match msg.args.get(index) {
        Some(OscType::String(s)) => Some(s.as_str()),
        _ => None,
    }
}

fn arg_f32(msg: &OscMessage, index: usize) -> Option<f32> {
    match msg.args.get(index) {
        Some(OscType::Float(v)) => Some(*v),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use rosc::{OscMessage, OscType};
    use vstrem_domain::{AppEvent, ArkitBlendshape};

    use super::decode_vmc_message;

    #[test]
    fn decodes_basic_ft_v2_jaw_open() {
        let msg = OscMessage {
            addr: "/avatar/parameters/FT/v2/JawOpen".to_owned(),
            args: vec![OscType::Float(0.5)],
        };
        assert!(matches!(
            decode_vmc_message(&msg),
            Some(AppEvent::SetBlendshape {
                shape: ArkitBlendshape::JawOpen,
                ..
            })
        ));
    }
}
