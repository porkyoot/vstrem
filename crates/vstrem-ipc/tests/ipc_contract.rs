//! Contract and boundary tests for `vstrem-ipc` framing and avatar/camera/expression translation.

use vstrem_domain::{
    AppEvent, AppState, AspectRatioPreset, AutoBlinkMode, CameraPresetSlot, EmotionPreset,
    WinkState,
};
use vstrem_ipc::{
    IpcCommand, IpcError, IpcRequest, IpcResponse, MAX_FRAME_BYTES, PROTOCOL_VERSION,
    RuntimeMetrics, TranslatedCommand, decode_request, decode_response, encode_request,
    encode_response, translate_command,
};

#[test]
fn request_and_response_framing_round_trips_and_enforces_limits() -> Result<(), IpcError> {
    let req = IpcRequest::new(IpcCommand::GetStatus);
    let wire = encode_request(&req)?;
    assert_eq!(wire.last(), Some(&b'\n'));
    assert_eq!(decode_request(&wire)?, req);

    let wrong_ver = IpcRequest {
        version: PROTOCOL_VERSION + 1,
        command: IpcCommand::FxClear,
    };
    let bad_wire = encode_request(&wrong_ver)?;
    assert!(matches!(
        decode_request(&bad_wire),
        Err(IpcError::UnsupportedVersion { .. })
    ));

    let oversized = vec![b'a'; MAX_FRAME_BYTES + 1];
    assert!(matches!(
        decode_request(&oversized),
        Err(IpcError::PayloadTooLarge { .. })
    ));
    assert!(matches!(
        decode_response(&oversized),
        Err(IpcError::PayloadTooLarge { .. })
    ));

    let resp = IpcResponse::Status {
        state: Box::new(AppState::default()),
        metrics: RuntimeMetrics {
            fps: 60.0,
            frame_time_ms: 16.6,
            pipewire_active: true,
            ipc_commands_total: 42,
            osc_packets_total: 7,
        },
    };
    let resp_wire = encode_response(&resp)?;
    assert_eq!(decode_response(&resp_wire)?, resp);
    Ok(())
}

#[test]
fn translates_avatar_and_camera_preset_commands() -> Result<(), IpcError> {
    assert_eq!(
        translate_command(IpcCommand::GetStatus)?,
        TranslatedCommand::QueryStatus
    );
    let TranslatedCommand::Events(av) = translate_command(IpcCommand::AvatarLoad {
        path: "avatars/model.vrm".to_owned(),
    })?
    else {
        return Err(IpcError::Codec("expected events".to_owned()));
    };
    assert_eq!(av.len(), 1);
    assert!(
        translate_command(IpcCommand::AvatarLoad {
            path: "bad.obj".to_owned()
        })
        .is_err()
    );

    assert_eq!(
        translate_command(IpcCommand::CameraPreset { slot: 1 })?,
        TranslatedCommand::Events(vec![AppEvent::SelectCameraPreset(CameraPresetSlot::Slot1)])
    );
    assert_eq!(
        translate_command(IpcCommand::CameraSave { slot: 8 })?,
        TranslatedCommand::Events(vec![AppEvent::SaveCameraPreset(CameraPresetSlot::Slot8)])
    );
    assert!(translate_command(IpcCommand::CameraPreset { slot: 0 }).is_err());
    assert!(translate_command(IpcCommand::CameraPreset { slot: 9 }).is_err());
    Ok(())
}

#[test]
fn translates_camera_orbit_fov_and_aspect_commands() -> Result<(), IpcError> {
    let TranslatedCommand::Events(orbit_only) = translate_command(IpcCommand::CameraOrbit {
        yaw_deg: 90.0,
        pitch_deg: -45.0,
        dist_delta_m: 0.0,
    })?
    else {
        return Err(IpcError::Codec("expected events".to_owned()));
    };
    assert_eq!(orbit_only.len(), 1);

    let TranslatedCommand::Events(orbit_zoom) = translate_command(IpcCommand::CameraOrbit {
        yaw_deg: 0.0,
        pitch_deg: 0.0,
        dist_delta_m: 0.5,
    })?
    else {
        return Err(IpcError::Codec("expected events".to_owned()));
    };
    assert_eq!(orbit_zoom.len(), 2);
    assert!(
        translate_command(IpcCommand::CameraOrbit {
            yaw_deg: f32::NAN,
            pitch_deg: 0.0,
            dist_delta_m: 0.0,
        })
        .is_err()
    );

    assert!(translate_command(IpcCommand::CameraFov { degrees: 45.0 }).is_ok());
    assert!(translate_command(IpcCommand::CameraFov { degrees: 5.0 }).is_err());
    Ok(())
}

#[test]
fn translates_aspect_ratio_and_roundtrips_blendshape_array() -> Result<(), IpcError> {
    for (raw, expected) in [
        ("21:9", AspectRatioPreset::Ultrawide21x9),
        ("16:9", AspectRatioPreset::Widescreen16x9),
        ("9:16", AspectRatioPreset::Vertical9x16),
        ("1:1", AspectRatioPreset::Square1x1),
        ("4:3", AspectRatioPreset::Classic4x3),
    ] {
        assert_eq!(
            translate_command(IpcCommand::CameraAspect {
                preset: raw.to_owned()
            })?,
            TranslatedCommand::Events(vec![AppEvent::SetAspectRatio(expected)])
        );
    }
    assert!(
        translate_command(IpcCommand::CameraAspect {
            preset: "16:10".to_owned()
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn translates_expression_commands() -> Result<(), IpcError> {
    for (raw, expected) in [
        ("neutral", EmotionPreset::Neutral),
        ("happy", EmotionPreset::Happy),
        ("angry", EmotionPreset::Angry),
        ("sad", EmotionPreset::Sad),
        ("relaxed", EmotionPreset::Relaxed),
        ("surprised", EmotionPreset::Surprised),
    ] {
        let TranslatedCommand::Events(ev) = translate_command(IpcCommand::ExpressionSet {
            preset: raw.to_owned(),
            weight: None,
        })?
        else {
            return Err(IpcError::Codec("expected events".to_owned()));
        };
        assert!(
            matches!(ev.as_slice(), [AppEvent::SetEmotion { preset, .. }] if *preset == expected)
        );
    }
    assert!(
        translate_command(IpcCommand::ExpressionSet {
            preset: "unknown".to_owned(),
            weight: Some(0.5),
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn translates_wink_and_blink_commands() -> Result<(), IpcError> {
    assert_eq!(
        translate_command(IpcCommand::ExpressionWink {
            side: "left".to_owned()
        })?,
        TranslatedCommand::Events(vec![AppEvent::SetWink(WinkState::Left)])
    );
    assert_eq!(
        translate_command(IpcCommand::ExpressionWink {
            side: "right".to_owned()
        })?,
        TranslatedCommand::Events(vec![AppEvent::SetWink(WinkState::Right)])
    );
    assert_eq!(
        translate_command(IpcCommand::ExpressionWink {
            side: "none".to_owned()
        })?,
        TranslatedCommand::Events(vec![AppEvent::SetWink(WinkState::None)])
    );
    assert!(
        translate_command(IpcCommand::ExpressionWink {
            side: "both".to_owned()
        })
        .is_err()
    );
    assert_eq!(
        translate_command(IpcCommand::ExpressionBlink { enabled: true })?,
        TranslatedCommand::Events(vec![AppEvent::SetAutoBlink(AutoBlinkMode::Enabled)])
    );
    assert_eq!(
        translate_command(IpcCommand::ExpressionBlink { enabled: false })?,
        TranslatedCommand::Events(vec![AppEvent::SetAutoBlink(AutoBlinkMode::Disabled)])
    );
    Ok(())
}
