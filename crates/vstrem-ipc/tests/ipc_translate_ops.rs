//! Translation tests for motion, wind, lighting, props, Stage FX, rig, and log levels.

use vstrem_domain::{AppEvent, PeripheralMode, ScreenColorSync, StageFxKind};
use vstrem_ipc::{IpcCommand, IpcError, TranslatedCommand, translate_command};

#[test]
fn translates_motion_and_wind_commands() -> Result<(), IpcError> {
    let TranslatedCommand::Events(br) = translate_command(IpcCommand::MotionBreathing {
        bpm: 15.0,
        amplitude: 0.4,
    })?
    else {
        return Err(IpcError::Codec("expected events".to_owned()));
    };
    assert!(matches!(
        br.as_slice(),
        [AppEvent::SetBreathing { rate_hz, .. }] if (*rate_hz - 0.25).abs() < 1e-6
    ));
    assert!(
        translate_command(IpcCommand::MotionBreathing {
            bpm: 2.0,
            amplitude: 0.4,
        })
        .is_err()
    );
    assert!(
        translate_command(IpcCommand::MotionBreathing {
            bpm: 121.0,
            amplitude: 0.4,
        })
        .is_err()
    );
    assert_eq!(
        translate_command(IpcCommand::MotionRecalibrate)?,
        TranslatedCommand::Events(vec![AppEvent::RecalibratePose])
    );
    Ok(())
}

#[test]
fn translates_wind_commands() -> Result<(), IpcError> {
    let TranslatedCommand::Events(wind_ev) = translate_command(IpcCommand::WindSet {
        enabled: true,
        angle_deg: 90.0,
        force: 0.6,
        gust: 0.2,
    })?
    else {
        return Err(IpcError::Codec("expected events".to_owned()));
    };
    assert!(matches!(
        wind_ev.as_slice(),
        [AppEvent::SetWind(w)]
            if w.enabled
                && (w.direction_rad - core::f32::consts::FRAC_PI_2).abs() < 1e-5
                && (w.speed.get() - 0.6).abs() < 1e-5
                && (w.gust_strength.get() - 0.2).abs() < 1e-5
    ));
    assert!(
        translate_command(IpcCommand::WindSet {
            enabled: true,
            angle_deg: 45.0,
            force: 1.5,
            gust: 0.2,
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn translates_lighting_and_prop_commands() -> Result<(), IpcError> {
    let TranslatedCommand::Events(amb_on) = translate_command(IpcCommand::LightAmbient {
        enabled: true,
        intensity: None,
    })?
    else {
        return Err(IpcError::Codec("expected events".to_owned()));
    };
    assert!(matches!(
        amb_on.as_slice(),
        [AppEvent::SetScreenColorSync(ScreenColorSync::Active { blend })]
            if (blend.get() - 0.5).abs() < 1e-6
    ));
    assert_eq!(
        translate_command(IpcCommand::LightAmbient {
            enabled: false,
            intensity: None,
        })?,
        TranslatedCommand::Events(vec![AppEvent::SetScreenColorSync(ScreenColorSync::Off)])
    );
    assert!(
        translate_command(IpcCommand::LightEffect {
            kind: "flash".to_owned()
        })
        .is_ok()
    );
    assert!(
        translate_command(IpcCommand::LightEffect {
            kind: "neon".to_owned()
        })
        .is_ok()
    );
    assert!(
        translate_command(IpcCommand::LightEffect {
            kind: "strobe".to_owned()
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn translates_prop_toggle_commands() -> Result<(), IpcError> {
    assert_eq!(
        translate_command(IpcCommand::PropToggle {
            id: "hat".to_owned(),
            visible: None,
        })?,
        TranslatedCommand::TogglePropAuto {
            id: "hat".to_owned()
        }
    );
    assert_eq!(
        translate_command(IpcCommand::PropToggle {
            id: "hat".to_owned(),
            visible: Some(true),
        })?,
        TranslatedCommand::Events(vec![AppEvent::ToggleProp {
            id: "hat".to_owned(),
            visible: true,
        }])
    );
    assert!(
        translate_command(IpcCommand::PropToggle {
            id: "   ".to_owned(),
            visible: None,
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn translates_fx_commands() -> Result<(), IpcError> {
    for (raw, expected) in [
        ("confetti", StageFxKind::Confetti),
        ("hearts", StageFxKind::FloatingEmote),
        ("sparkles", StageFxKind::Sparkles),
        ("spotlight", StageFxKind::SpotlightSweep),
        ("prop", StageFxKind::AnimatedProp),
    ] {
        let TranslatedCommand::Events(fx) = translate_command(IpcCommand::FxSpawn {
            kind: raw.to_owned(),
            ttl_ms: Some(1500),
        })?
        else {
            return Err(IpcError::Codec("expected events".to_owned()));
        };
        assert!(matches!(
            fx.as_slice(),
            [AppEvent::SpawnStageFx { kind, ttl_ms: 1500, .. }] if *kind == expected
        ));
    }
    assert!(
        translate_command(IpcCommand::FxSpawn {
            kind: "confetti".to_owned(),
            ttl_ms: Some(0),
        })
        .is_err()
    );
    assert_eq!(
        translate_command(IpcCommand::FxClear)?,
        TranslatedCommand::Events(vec![AppEvent::ClearStageFx])
    );
    Ok(())
}

#[test]
fn translates_rig_and_log_commands() -> Result<(), IpcError> {
    for (raw, expected) in [
        ("auto", None),
        ("gamepad", Some(PeripheralMode::Gamepad)),
        ("kbm", Some(PeripheralMode::KeyboardMouse)),
        ("none", Some(PeripheralMode::HandsFree)),
    ] {
        assert_eq!(
            translate_command(IpcCommand::RigMode {
                mode: raw.to_owned()
            })?,
            TranslatedCommand::Events(vec![AppEvent::SetPeripheralMode(expected)])
        );
    }
    assert!(
        translate_command(IpcCommand::RigMode {
            mode: "vr".to_owned()
        })
        .is_err()
    );
    for level in ["trace", "debug", "info", "warn", "error"] {
        assert_eq!(
            translate_command(IpcCommand::LogLevel {
                level: level.to_owned(),
                target: Some("vstrem_core".to_owned()),
            })?,
            TranslatedCommand::SetLogLevel {
                level,
                target: Some("vstrem_core".to_owned()),
            }
        );
    }
    assert!(
        translate_command(IpcCommand::LogLevel {
            level: "verbose".to_owned(),
            target: None,
        })
        .is_err()
    );
    Ok(())
}
