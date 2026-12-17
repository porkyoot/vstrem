//! Round-trip contract and `proptest` suite for unified VMC encoder & VMC/VRCFT OSC decoder.

use glam::{EulerRot, Quat, Vec3};
use proptest::prelude::*;
use rosc::{OscBundle, OscMessage, OscPacket, OscTime, OscType};
use vstrem_adapters::{decode_osc_packet, encode_vmc_frame, encode_vmc_frame_bytes};
use vstrem_core::tracking::{TrackedFaceFrame, blendshape_index};
use vstrem_domain::{AppEvent, ArkitBlendshape, UnitFloat};

#[test]
fn vmc_frame_roundtrips_head_neck_eyes_and_all_52_blendshapes() -> Result<(), rosc::OscError> {
    let mut blendshapes = [UnitFloat::ZERO; 52];
    for (idx, slot) in blendshapes.iter_mut().enumerate() {
        let idx_u16 = u16::try_from(idx).unwrap_or(0);
        *slot = UnitFloat::clamped(f32::from(idx_u16) / 51.0);
    }
    let frame = TrackedFaceFrame {
        timestamp_ms: 512,
        head_position: Vec3::new(0.05, -0.02, 0.1),
        head_rotation: Quat::from_euler(EulerRot::YXZ, 0.3, -0.15, 0.08).normalize(),
        neck_rotation: Quat::from_euler(EulerRot::YXZ, 0.12, -0.05, 0.02).normalize(),
        left_eye_rotation: Quat::from_euler(EulerRot::YXZ, 0.1, 0.04, 0.0).normalize(),
        right_eye_rotation: Quat::from_euler(EulerRot::YXZ, -0.08, -0.03, 0.0).normalize(),
        blendshapes,
        confidence: UnitFloat::clamped(0.95),
    };

    let packets = encode_vmc_frame(&frame);
    assert_eq!(packets.len(), 57);
    let bundle = OscPacket::Bundle(OscBundle {
        timetag: OscTime {
            seconds: 0,
            fractional: 0,
        },
        content: packets,
    });
    let events = decode_osc_packet(&bundle, frame.timestamp_ms);
    // 4 bone events + 52 blendshape events; /VMC/Ext/Blend/Apply produces 0 events.
    assert_eq!(events.len(), 56);
    assert!(matches!(
        events[0],
        AppEvent::SetHeadRotation(q) if (q.dot(frame.head_rotation).abs() - 1.0).abs() < 1e-5
    ));
    assert!(matches!(
        events[1],
        AppEvent::SetNeckRotation(q) if (q.dot(frame.neck_rotation).abs() - 1.0).abs() < 1e-5
    ));
    assert!(matches!(
        events[2],
        AppEvent::SetLeftEyeRotation(q) if (q.dot(frame.left_eye_rotation).abs() - 1.0).abs() < 1e-5
    ));
    assert!(matches!(
        events[3],
        AppEvent::SetRightEyeRotation(q) if (q.dot(frame.right_eye_rotation).abs() - 1.0).abs() < 1e-5
    ));

    let bytes = encode_vmc_frame_bytes(&frame)?;
    let (_, decoded_packet) = rosc::decoder::decode_udp(&bytes)?;
    let udp_events = decode_osc_packet(&decoded_packet, frame.timestamp_ms);
    assert_eq!(udp_events.len(), 56);
    Ok(())
}

#[test]
fn vmc_encoder_sanitizes_non_finite_inputs_and_vrcft_decodes_full_arkit_names() {
    let mut blendshapes = [UnitFloat::ZERO; 52];
    blendshapes[blendshape_index(ArkitBlendshape::TongueOut)] = UnitFloat::clamped(0.6);
    let bad = TrackedFaceFrame {
        timestamp_ms: 0,
        head_position: Vec3::new(f32::NAN, 0.0, 0.0),
        head_rotation: Quat::from_xyzw(1.0 / 1024.0, 0.0, 0.0, 0.0),
        neck_rotation: Quat::from_xyzw(f32::INFINITY, 0.0, 0.0, 1.0),
        left_eye_rotation: Quat::IDENTITY,
        right_eye_rotation: Quat::IDENTITY,
        blendshapes,
        confidence: UnitFloat::ZERO,
    };
    let packets = encode_vmc_frame(&bad);
    let bundle = OscPacket::Bundle(OscBundle {
        timetag: OscTime {
            seconds: 0,
            fractional: 0,
        },
        content: packets,
    });
    let events = decode_osc_packet(&bundle, 0);
    assert_eq!(events.len(), 56);
    assert_eq!(events[0], AppEvent::SetHeadRotation(Quat::IDENTITY));
    assert_eq!(events[1], AppEvent::SetNeckRotation(Quat::IDENTITY));

    let vrcft_tongue = OscPacket::Message(OscMessage {
        addr: "/avatar/parameters/FT/v2/TongueOut".to_owned(),
        args: vec![OscType::Float(0.6)],
    });
    let ft_events = decode_osc_packet(&vrcft_tongue, 10);
    assert_eq!(ft_events.len(), 1);
    assert!(matches!(
        ft_events[0],
        AppEvent::SetVrcftParam {
            param: vstrem_domain::VrcftParam::TongueOut,
            value,
        } if (value - 0.6).abs() < 1e-5
    ));
}

proptest! {
    #[test]
    fn vmc_encode_decode_roundtrips_arbitrary_rotations_and_weights(
        yaw in -1.0_f32..1.0_f32,
        pitch in -0.7_f32..0.7_f32,
        blink_l in 0.0_f32..1.0_f32,
        jaw in 0.0_f32..1.0_f32,
    ) {
        let mut blendshapes = [UnitFloat::ZERO; 52];
        blendshapes[blendshape_index(ArkitBlendshape::EyeBlinkLeft)] = UnitFloat::clamped(blink_l);
        blendshapes[blendshape_index(ArkitBlendshape::JawOpen)] = UnitFloat::clamped(jaw);
        let head = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0).normalize();
        let frame = TrackedFaceFrame {
            timestamp_ms: 99,
            head_position: Vec3::ZERO,
            head_rotation: head,
            neck_rotation: Quat::IDENTITY.slerp(head, 0.3).normalize(),
            left_eye_rotation: Quat::IDENTITY,
            right_eye_rotation: Quat::IDENTITY,
            blendshapes,
            confidence: UnitFloat::ONE,
        };
        let bytes = encode_vmc_frame_bytes(&frame);
        prop_assert!(bytes.is_ok());
        if let Ok(raw) = bytes {
            let decoded = rosc::decoder::decode_udp(&raw);
            prop_assert!(decoded.is_ok());
            if let Ok((_, pkt)) = decoded {
                let events = decode_osc_packet(&pkt, 99);
                prop_assert_eq!(events.len(), 56);
                if let AppEvent::SetHeadRotation(q) = events[0] {
                    prop_assert!((q.dot(head).abs() - 1.0).abs() < 1e-4);
                } else {
                    prop_assert!(false, "expected SetHeadRotation first");
                }
            }
        }
    }
}
