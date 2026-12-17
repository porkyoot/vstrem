//! Comprehensive contract and `proptest` suite for pure OSC/VMC decoding (`osc_vmc.rs`).

use glam::{Quat, Vec3};
use proptest::prelude::*;
use rosc::{OscBundle, OscMessage, OscPacket, OscTime, OscType};
use vstrem_adapters::{decode_vmc_bytes, decode_vmc_message, decode_vmc_packet};
use vstrem_domain::{AppEvent, ArkitBlendshape, CameraPresetSlot, EmotionPreset, VrcftParam};

fn bone_msg(name: &str, pos: [f32; 3], quat: [f32; 4]) -> OscMessage {
    OscMessage {
        addr: "/VMC/Ext/Bone/Pos".to_owned(),
        args: vec![
            OscType::String(name.to_owned()),
            OscType::Float(pos[0]),
            OscType::Float(pos[1]),
            OscType::Float(pos[2]),
            OscType::Float(quat[0]),
            OscType::Float(quat[1]),
            OscType::Float(quat[2]),
            OscType::Float(quat[3]),
        ],
    }
}

#[test]
fn decodes_vmc_bone_head_hips_root_and_rejects_unknown_or_zero_quat() {
    let head = decode_vmc_message(&bone_msg("Head", [0.0, 1.5, 0.0], [0.0, 0.5, 0.0, 0.866]));
    assert!(matches!(head, Some(AppEvent::SetHeadRotation(q)) if q.is_normalized()));

    let hips = decode_vmc_message(&bone_msg("Hips", [1.0, 2.0, 3.0], [0.0, 0.0, 0.0, 1.0]));
    assert_eq!(
        hips,
        Some(AppEvent::SetRootPose {
            position: Vec3::new(1.0, 2.0, 3.0),
            rotation: Quat::IDENTITY,
        })
    );

    let root = decode_vmc_message(&bone_msg("Root", [0.0, 0.5, 0.0], [0.0, 0.0, 0.0, 1.0]));
    assert!(matches!(root, Some(AppEvent::SetRootPose { .. })));

    assert!(decode_vmc_message(&bone_msg("Spine", [0.0; 3], [0.0, 0.0, 0.0, 1.0])).is_none());
    assert!(decode_vmc_message(&bone_msg("Head", [0.0; 3], [0.0, 0.0, 0.0, 0.0])).is_none());
    assert!(
        decode_vmc_message(&bone_msg(
            "Head",
            [f32::NAN, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0]
        ))
        .is_none()
    );
    assert!(
        decode_vmc_message(&bone_msg("Head", [0.0; 3], [f32::INFINITY, 0.0, 0.0, 1.0])).is_none()
    );
}

#[test]
fn decodes_vmc_tracker_pos_and_rejects_missing_args() {
    let tra = OscMessage {
        addr: "/VMC/Ext/Tra/Pos".to_owned(),
        args: vec![
            OscType::String("Tracker1".to_owned()),
            OscType::Float(0.1),
            OscType::Float(0.2),
            OscType::Float(0.3),
            OscType::Float(0.0),
            OscType::Float(0.0),
            OscType::Float(0.0),
            OscType::Float(1.0),
        ],
    };
    assert_eq!(
        decode_vmc_message(&tra),
        Some(AppEvent::SetRootPose {
            position: Vec3::new(0.1, 0.2, 0.3),
            rotation: Quat::IDENTITY,
        })
    );
    let short = OscMessage {
        addr: "/VMC/Ext/Tra/Pos".to_owned(),
        args: vec![OscType::String("Tracker1".to_owned())],
    };
    assert!(decode_vmc_message(&short).is_none());
}

#[test]
fn decodes_vmc_blend_emotions_visemes_and_arkit_shapes() {
    let emotions = [
        ("happy", EmotionPreset::Happy),
        ("Joy", EmotionPreset::Happy),
        ("angry", EmotionPreset::Angry),
        ("sad", EmotionPreset::Sad),
        ("Sorrow", EmotionPreset::Sad),
        ("relaxed", EmotionPreset::Relaxed),
        ("Fun", EmotionPreset::Relaxed),
        ("surprised", EmotionPreset::Surprised),
        ("neutral", EmotionPreset::Neutral),
    ];
    for (name, expected) in emotions {
        let msg = OscMessage {
            addr: "/VMC/Ext/Blend/Val".to_owned(),
            args: vec![OscType::String(name.to_owned()), OscType::Float(0.8)],
        };
        assert!(matches!(
            decode_vmc_message(&msg),
            Some(AppEvent::SetEmotion { preset, weight }) if preset == expected && (weight.get() - 0.8).abs() < 1e-5
        ));
    }

    let shapes = [
        ("blinkLeft", ArkitBlendshape::EyeBlinkLeft),
        ("Blink_L", ArkitBlendshape::EyeBlinkLeft),
        ("blinkRight", ArkitBlendshape::EyeBlinkRight),
        ("Blink_R", ArkitBlendshape::EyeBlinkRight),
        ("aa", ArkitBlendshape::JawOpen),
        ("ih", ArkitBlendshape::MouthSmileLeft),
        ("ou", ArkitBlendshape::MouthFunnel),
        ("ee", ArkitBlendshape::MouthStretchLeft),
        ("oh", ArkitBlendshape::MouthPucker),
        ("CheekPuff", ArkitBlendshape::CheekPuff),
    ];
    for (name, expected) in shapes {
        let msg = OscMessage {
            addr: "/VMC/Ext/Blend/Val".to_owned(),
            args: vec![OscType::String(name.to_owned()), OscType::Float(0.6)],
        };
        assert!(matches!(
            decode_vmc_message(&msg),
            Some(AppEvent::SetBlendshape { shape, weight }) if shape == expected && (weight.get() - 0.6).abs() < 1e-5
        ));
    }

    let nan_msg = OscMessage {
        addr: "/VMC/Ext/Blend/Val".to_owned(),
        args: vec![OscType::String("aa".to_owned()), OscType::Float(f32::NAN)],
    };
    assert!(decode_vmc_message(&nan_msg).is_none());
}

#[test]
fn decodes_vrchat_ft_v2_params() {
    let ft_cases = [
        ("EyeLidLeft", VrcftParam::EyeLidLeft),
        ("EyeClosedLeft", VrcftParam::EyeClosedLeft),
        ("EyeClosedRight", VrcftParam::EyeClosedRight),
        ("EyeWideLeft", VrcftParam::EyeWideLeft),
        ("EyeWideRight", VrcftParam::EyeWideRight),
        ("JawOpen", VrcftParam::JawOpen),
        ("JawX", VrcftParam::JawX),
        ("MouthClosed", VrcftParam::MouthClosed),
        ("MouthSmileLeft", VrcftParam::MouthSmileLeft),
        ("MouthSmileRight", VrcftParam::MouthSmileRight),
        ("MouthFrownLeft", VrcftParam::MouthFrownLeft),
        ("MouthFrownRight", VrcftParam::MouthFrownRight),
        ("BrowInnerUp", VrcftParam::BrowInnerUpLeft),
        ("CheekPuff", VrcftParam::CheekPuffLeft),
        ("TongueRoll", VrcftParam::TongueRoll),
    ];
    for (param, expected) in ft_cases {
        let msg = OscMessage {
            addr: format!("/avatar/parameters/FT/v2/{param}"),
            args: vec![OscType::Float(0.45)],
        };
        assert!(matches!(
            decode_vmc_message(&msg),
            Some(AppEvent::SetVrcftParam { param, value }) if param == expected && (value - 0.45).abs() < 1e-5
        ));
    }
    let unknown_ft = OscMessage {
        addr: "/avatar/parameters/FT/v2/NonExistent".to_owned(),
        args: vec![OscType::Float(0.5)],
    };
    assert!(decode_vmc_message(&unknown_ft).is_none());
    let nan_ft = OscMessage {
        addr: "/avatar/parameters/FT/v2/JawOpen".to_owned(),
        args: vec![OscType::Float(f32::NAN)],
    };
    assert!(decode_vmc_message(&nan_ft).is_none());
}

#[test]
fn decodes_vstrem_delegation_and_bundles() -> Result<(), Box<dyn std::error::Error>> {
    let vstrem_msg = OscMessage {
        addr: "/vstrem/camera/preset".to_owned(),
        args: vec![OscType::Int(3)],
    };
    assert_eq!(
        decode_vmc_packet(&OscPacket::Message(vstrem_msg.clone())),
        Some(AppEvent::SelectCameraPreset(CameraPresetSlot::Slot3))
    );

    let bundle = OscPacket::Bundle(OscBundle {
        timetag: OscTime {
            seconds: 0,
            fractional: 0,
        },
        content: vec![
            OscPacket::Message(OscMessage {
                addr: "/unknown/addr".to_owned(),
                args: Vec::new(),
            }),
            OscPacket::Message(vstrem_msg),
        ],
    });
    assert_eq!(
        decode_vmc_packet(&bundle),
        Some(AppEvent::SelectCameraPreset(CameraPresetSlot::Slot3))
    );
    let encoded = rosc::encoder::encode(&bundle)?;
    assert_eq!(decode_vmc_bytes(&encoded).len(), 1);
    assert_eq!(decode_vmc_bytes(b"not-osc").len(), 0);
    Ok(())
}

proptest! {
    #[test]
    fn decode_vmc_bytes_never_panics_on_arbitrary_udp_payloads(bytes in proptest::collection::vec(any::<u8>(), 0..256)) {
        let events = decode_vmc_bytes(&bytes);
        prop_assert!(events.len() <= 256);
    }
}
