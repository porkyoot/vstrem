//! Pure OSC/VMC (`rosc`) tracking packet decoder (`OscPacket -> Option<AppEvent>`).
//!
//! Supports VMC protocol (`/VMC/Ext/Bone/Pos`, `/VMC/Ext/Tra/Pos`, `/VMC/Ext/Blend/Val`),
//! `VRChat` Face Tracking v2 (`/avatar/parameters/FT/v2/*`), and native `/vstrem/*` addresses.

use glam::{Quat, Vec3};
use rosc::{OscMessage, OscPacket, OscType};
use smallvec::SmallVec;
use vstrem_domain::{AppEvent, ArkitBlendshape, EmotionPreset, UnitFloat};
use vstrem_ipc::decode_osc_message;

use super::osc_vrcft::decode_vrcft_v2_message;

/// Default UDP port for VMC / OSC face and bone tracking.
pub const DEFAULT_OSC_PORT: u16 = 39539;

/// Decodes a single [`OscPacket`] (message or nested bundle) into all recognized [`AppEvent`]s.
///
/// Accepts an explicit monotonic timestamp `now_ms` to preserve pure functional-core determinism.
#[must_use]
pub fn decode_osc_packet(packet: &OscPacket, _now_ms: u64) -> SmallVec<[AppEvent; 8]> {
    let mut events = SmallVec::new();
    collect_packet_smallvec(packet, &mut events);
    events
}

/// Alias for [`decode_osc_packet`] emphasizing unified `VRCFaceTracking` v2 + VMC decoding.
#[must_use]
pub fn decode_vrcft_and_vmc_packet(packet: &OscPacket, now_ms: u64) -> SmallVec<[AppEvent; 8]> {
    decode_osc_packet(packet, now_ms)
}

fn collect_packet_smallvec(packet: &OscPacket, out: &mut SmallVec<[AppEvent; 8]>) {
    match packet {
        OscPacket::Message(msg) => {
            if let Some(ev) = decode_vmc_message(msg) {
                out.push(ev);
            }
        }
        OscPacket::Bundle(bundle) => {
            for item in &bundle.content {
                collect_packet_smallvec(item, out);
            }
        }
    }
}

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
    decode_osc_packet(&packet, 0).into_vec()
}

/// Pure decoder mapping a single VMC, `VRChat` FT v2, or `/vstrem/*` [`OscMessage`]
/// to an [`AppEvent`] (`/VMC/Ext/Blend/Apply` is a no-op frame terminator returning `None`).
#[must_use]
pub fn decode_vmc_message(msg: &OscMessage) -> Option<AppEvent> {
    match msg.addr.as_str() {
        "/VMC/Ext/Bone/Pos" => decode_vmc_bone_pos(msg),
        "/VMC/Ext/Tra/Pos" => decode_vmc_tracker_pos(msg),
        "/VMC/Ext/Blend/Val" => decode_vmc_blend_val(msg),
        addr if addr.starts_with("/avatar/parameters/FT/v2/")
            || addr.starts_with("/avatar/parameters/v2/") =>
        {
            decode_vrcft_v2_message(addr, msg)
        }
        _ => decode_osc_message(msg).ok(),
    }
}

fn decode_vmc_bone_pos(msg: &OscMessage) -> Option<AppEvent> {
    let bone_name = arg_str(msg, 0)?;
    let (pos, rot) = parse_pose_args(msg)?;
    match bone_name.to_ascii_lowercase().as_str() {
        "head" => Some(AppEvent::SetHeadRotation(rot)),
        "neck" => Some(AppEvent::SetNeckRotation(rot)),
        "lefteye" => Some(AppEvent::SetLeftEyeRotation(rot)),
        "righteye" => Some(AppEvent::SetRightEyeRotation(rot)),
        "hips" | "root" => Some(AppEvent::SetRootPose {
            position: pos,
            rotation: rot,
        }),
        _ => None,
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
    use vstrem_domain::{AppEvent, VrcftParam};

    use super::decode_vmc_message;

    #[test]
    fn decodes_basic_ft_v2_jaw_open() {
        let msg = OscMessage {
            addr: "/avatar/parameters/FT/v2/JawOpen".to_owned(),
            args: vec![OscType::Float(0.5)],
        };
        assert_eq!(
            decode_vmc_message(&msg),
            Some(AppEvent::SetVrcftParam {
                param: VrcftParam::JawOpen,
                value: 0.5,
            })
        );
    }
}
