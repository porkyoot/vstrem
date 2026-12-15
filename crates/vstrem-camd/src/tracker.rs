//! Pure 6DoF face pose & blendshape tracker model and VMC OSC bundle encoder.

use glam::{Quat, Vec3};
use rosc::{OscBundle, OscMessage, OscPacket, OscTime, OscType};

/// Extracted 6DoF head pose and facial blendshape weights from a webcam frame or mock source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacePoseSample {
    /// Head translation in meters.
    pub head_position: Vec3,
    /// Head orientation quaternion.
    pub head_rotation: Quat,
    /// Left eye blink weight in `[0.0, 1.0]`.
    pub blink_left: f32,
    /// Right eye blink weight in `[0.0, 1.0]`.
    pub blink_right: f32,
    /// Mouth open (`aa` / `JawOpen`) weight in `[0.0, 1.0]`.
    pub mouth_open: f32,
}

/// Generates a deterministic smooth 6DoF head & facial tracking sample for mock/CI mode.
#[must_use]
pub fn synthesize_mock_pose(elapsed_s: f32) -> FacePoseSample {
    let t = if elapsed_s.is_finite() {
        elapsed_s
    } else {
        0.0
    };
    let yaw = (t * 0.8).sin() * 0.25;
    let pitch = (t * 0.5).cos() * 0.12;
    let roll = (t * 0.35).sin() * 0.06;
    let head_rotation =
        (Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll))
            .normalize();
    let blink_cycle = (t % 3.5) - 3.35;
    let blink = if blink_cycle > 0.0 {
        (blink_cycle / 0.15 * std::f32::consts::PI)
            .sin()
            .clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mouth_open = f32::mul_add((t * 2.2).sin(), 0.5, 0.5).clamp(0.0, 1.0) * 0.45;
    FacePoseSample {
        head_position: Vec3::new(0.0, 1.5, 0.0),
        head_rotation,
        blink_left: blink,
        blink_right: blink,
        mouth_open,
    }
}

/// Encodes a [`FacePoseSample`] into a standard VMC OSC UDP bundle (`/VMC/Ext/Bone/Pos` +
/// `/VMC/Ext/Blend/Val`).
///
/// # Errors
///
/// Returns [`rosc::OscError`] if packet encoding fails.
pub fn encode_vmc_bundle(sample: &FacePoseSample) -> Result<Vec<u8>, rosc::OscError> {
    let q = sample.head_rotation.normalize();
    let p = sample.head_position;
    let bundle = OscPacket::Bundle(OscBundle {
        timetag: OscTime {
            seconds: 0,
            fractional: 0,
        },
        content: vec![
            OscPacket::Message(OscMessage {
                addr: "/VMC/Ext/Bone/Pos".to_owned(),
                args: vec![
                    OscType::String("Head".to_owned()),
                    OscType::Float(p.x),
                    OscType::Float(p.y),
                    OscType::Float(p.z),
                    OscType::Float(q.x),
                    OscType::Float(q.y),
                    OscType::Float(q.z),
                    OscType::Float(q.w),
                ],
            }),
            blend_val_packet("blinkLeft", sample.blink_left),
            blend_val_packet("blinkRight", sample.blink_right),
            blend_val_packet("aa", sample.mouth_open),
        ],
    });
    rosc::encoder::encode(&bundle)
}

fn blend_val_packet(name: &str, weight: f32) -> OscPacket {
    OscPacket::Message(OscMessage {
        addr: "/VMC/Ext/Blend/Val".to_owned(),
        args: vec![
            OscType::String(name.to_owned()),
            OscType::Float(weight.clamp(0.0, 1.0)),
        ],
    })
}

#[cfg(test)]
mod tests {
    use vstrem_adapters::decode_vmc_bytes;
    use vstrem_domain::{AppEvent, ArkitBlendshape};

    use super::{encode_vmc_bundle, synthesize_mock_pose};

    #[test]
    fn encodes_mock_pose_to_valid_vmc_bundle_decoded_by_adapters() -> Result<(), rosc::OscError> {
        let sample = synthesize_mock_pose(1.25);
        assert!(sample.head_rotation.is_normalized());
        let bytes = encode_vmc_bundle(&sample)?;
        let events = decode_vmc_bytes(&bytes);
        assert_eq!(events.len(), 4);
        assert!(matches!(events[0], AppEvent::SetHeadRotation(_)));
        assert!(matches!(
            events[1],
            AppEvent::SetBlendshape {
                shape: ArkitBlendshape::EyeBlinkLeft,
                ..
            }
        ));
        assert!(matches!(
            events[3],
            AppEvent::SetBlendshape {
                shape: ArkitBlendshape::JawOpen,
                ..
            }
        ));
        Ok(())
    }
}
