//! Pure VMC OSC encoder (`TrackedFaceFrame -> Vec<OscPacket>` / UDP bundle bytes).

use glam::{Quat, Vec3};
use rosc::{OscBundle, OscMessage, OscPacket, OscTime, OscType};
use vstrem_core::tracking::TrackedFaceFrame;
use vstrem_domain::ArkitBlendshape;

/// Encodes a [`TrackedFaceFrame`] into standard VMC [`OscPacket`]s:
/// `/VMC/Ext/Bone/Pos` (`Head`, `Neck`, `LeftEye`, `RightEye`),
/// `/VMC/Ext/Blend/Val` for all 52 `ARKit` blendshapes, and `/VMC/Ext/Blend/Apply`.
#[must_use]
pub fn encode_vmc_frame(frame: &TrackedFaceFrame) -> Vec<OscPacket> {
    let mut packets = Vec::with_capacity(57);
    packets.push(bone_pos_packet(
        "Head",
        frame.head_position,
        frame.head_rotation,
    ));
    packets.push(bone_pos_packet("Neck", Vec3::ZERO, frame.neck_rotation));
    packets.push(bone_pos_packet(
        "LeftEye",
        Vec3::ZERO,
        frame.left_eye_rotation,
    ));
    packets.push(bone_pos_packet(
        "RightEye",
        Vec3::ZERO,
        frame.right_eye_rotation,
    ));
    for shape in ArkitBlendshape::ALL {
        packets.push(blend_val_packet(
            shape.as_arkit_name(),
            frame.blendshape(shape).get(),
        ));
    }
    packets.push(OscPacket::Message(OscMessage {
        addr: "/VMC/Ext/Blend/Apply".to_owned(),
        args: Vec::new(),
    }));
    packets
}

/// Encodes a [`TrackedFaceFrame`] into a single serialized VMC OSC UDP bundle.
///
/// # Errors
///
/// Returns [`rosc::OscError`] if OSC serialization fails.
pub fn encode_vmc_frame_bytes(frame: &TrackedFaceFrame) -> Result<Vec<u8>, rosc::OscError> {
    let bundle = OscPacket::Bundle(OscBundle {
        timetag: OscTime {
            seconds: 0,
            fractional: 0,
        },
        content: encode_vmc_frame(frame),
    });
    rosc::encoder::encode(&bundle)
}

const QUAT_EPS_SQ: f32 = 1.0 / 1_048_576.0;

fn bone_pos_packet(name: &str, position: Vec3, rotation: Quat) -> OscPacket {
    let q = if rotation.is_finite() && rotation.length_squared() > QUAT_EPS_SQ {
        rotation.normalize()
    } else {
        Quat::IDENTITY
    };
    let p = if position.is_finite() {
        position
    } else {
        Vec3::ZERO
    };
    OscPacket::Message(OscMessage {
        addr: "/VMC/Ext/Bone/Pos".to_owned(),
        args: vec![
            OscType::String(name.to_owned()),
            OscType::Float(p.x),
            OscType::Float(p.y),
            OscType::Float(p.z),
            OscType::Float(q.x),
            OscType::Float(q.y),
            OscType::Float(q.z),
            OscType::Float(q.w),
        ],
    })
}

fn blend_val_packet(name: &str, weight: f32) -> OscPacket {
    let clamped = if weight.is_finite() {
        weight.clamp(0.0, 1.0)
    } else {
        0.0
    };
    OscPacket::Message(OscMessage {
        addr: "/VMC/Ext/Blend/Val".to_owned(),
        args: vec![OscType::String(name.to_owned()), OscType::Float(clamped)],
    })
}

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};
    use rosc::OscPacket;
    use vstrem_core::tracking::{TrackedFaceFrame, blendshape_index};
    use vstrem_domain::{ArkitBlendshape, UnitFloat};

    use super::{encode_vmc_frame, encode_vmc_frame_bytes};

    #[test]
    fn encodes_all_4_bones_52_blendshapes_and_blend_apply() -> Result<(), rosc::OscError> {
        let mut blendshapes = [UnitFloat::ZERO; 52];
        blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] = UnitFloat::clamped(0.75);
        let frame = TrackedFaceFrame {
            timestamp_ms: 100,
            head_position: Vec3::new(0.1, 0.2, 0.3),
            head_rotation: Quat::from_rotation_y(0.3).normalize(),
            neck_rotation: Quat::from_rotation_y(0.1).normalize(),
            left_eye_rotation: Quat::from_rotation_x(0.05).normalize(),
            right_eye_rotation: Quat::from_rotation_x(0.05).normalize(),
            blendshapes,
            confidence: UnitFloat::ONE,
        };
        let packets = encode_vmc_frame(&frame);
        assert_eq!(packets.len(), 57);
        assert!(matches!(
            packets.last(),
            Some(OscPacket::Message(msg)) if msg.addr == "/VMC/Ext/Blend/Apply"
        ));
        let bytes = encode_vmc_frame_bytes(&frame)?;
        assert!(bytes.len() > 64);
        Ok(())
    }
}
