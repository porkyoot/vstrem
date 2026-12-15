//! OSC round-trip and `proptest` malformed-packet fuzzing tests for `vstrem-ipc`.

use proptest::prelude::*;
use rosc::{OscBundle, OscMessage, OscPacket, OscTime, OscType};
use vstrem_domain::{
    AppEvent, AutoBlinkMode, CameraPresetSlot, EmotionPreset, FovDegrees, StageFxKind, UnitFloat,
    WinkState,
};
use vstrem_ipc::{
    IpcCommand, IpcError, IpcRequest, decode_osc_bytes, decode_osc_message, decode_osc_packet,
    decode_request, encode_osc_message, encode_request,
};
use vstrem_tokens::TelemetryTokens;

fn osc_test_events() -> Vec<AppEvent> {
    let tint = TelemetryTokens::solarized_dark().warn;
    let mut events: Vec<AppEvent> = CameraPresetSlot::ALL
        .into_iter()
        .map(AppEvent::SelectCameraPreset)
        .collect();
    events.push(AppEvent::CameraSetFov(FovDegrees::DEFAULT));
    for preset in [
        EmotionPreset::Neutral,
        EmotionPreset::Happy,
        EmotionPreset::Angry,
        EmotionPreset::Sad,
        EmotionPreset::Relaxed,
        EmotionPreset::Surprised,
    ] {
        events.push(AppEvent::SetEmotion {
            preset,
            weight: UnitFloat::ONE,
        });
    }
    for wink in [WinkState::None, WinkState::Left, WinkState::Right] {
        events.push(AppEvent::SetWink(wink));
    }
    events.push(AppEvent::SetAutoBlink(AutoBlinkMode::Enabled));
    events.push(AppEvent::SetAutoBlink(AutoBlinkMode::Disabled));
    events.push(AppEvent::RecalibratePose);
    for kind in [
        StageFxKind::Confetti,
        StageFxKind::FloatingEmote,
        StageFxKind::SpotlightSweep,
        StageFxKind::Sparkles,
        StageFxKind::AnimatedProp,
    ] {
        events.push(AppEvent::SpawnStageFx {
            kind,
            tint,
            ttl_ms: 2000,
        });
    }
    events.push(AppEvent::ClearStageFx);
    events
}

#[test]
fn osc_codec_round_trips_all_supported_events_and_bundles() -> Result<(), IpcError> {
    let events = osc_test_events();
    let mut bundle_items = Vec::new();
    for event in &events {
        let msg = encode_osc_message(event)
            .ok_or_else(|| IpcError::Osc("expected encoded OSC message".to_owned()))?;
        assert_eq!(&decode_osc_message(&msg)?, event);
        bundle_items.push(OscPacket::Message(msg));
    }
    assert!(encode_osc_message(&AppEvent::AvatarLoadFailed).is_none());

    let packet = OscPacket::Bundle(OscBundle {
        timetag: OscTime {
            seconds: 0,
            fractional: 0,
        },
        content: bundle_items,
    });
    let raw = rosc::encoder::encode(&packet).map_err(|e| IpcError::Osc(e.to_string()))?;
    assert_eq!(decode_osc_bytes(&raw)?, events);
    assert_eq!(decode_osc_packet(&packet)?, events);

    let unknown = OscMessage {
        addr: "/unknown/addr".to_owned(),
        args: Vec::new(),
    };
    assert!(decode_osc_message(&unknown).is_err());
    let zero_ttl = OscMessage {
        addr: "/vstrem/fx/spawn".to_owned(),
        args: vec![OscType::String("confetti".to_owned()), OscType::Int(0)],
    };
    assert!(decode_osc_message(&zero_ttl).is_err());
    Ok(())
}

proptest! {
    #[test]
    fn malformed_ipc_and_osc_bytes_never_panic(raw in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = decode_request(&raw);
        let _ = decode_osc_bytes(&raw);
    }

    #[test]
    fn camera_fov_request_round_trips(fov in 10.0_f32..=120.0_f32) {
        let req = IpcRequest::new(IpcCommand::CameraFov { degrees: fov });
        let wire = encode_request(&req);
        prop_assert!(wire.is_ok());
        if let Ok(bytes) = wire {
            let decoded = decode_request(&bytes);
            prop_assert_eq!(decoded.ok(), Some(req));
        }
    }
}
