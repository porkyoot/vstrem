//! Contract tests for `vstrem-tokens` CIELAB `L*a*b*` and `TelemetryTokens`.

use proptest::prelude::*;
use vstrem_tokens::{LabColor, Srgb8, TelemetryTokens, TokenError};

#[test]
fn lab_color_rejects_out_of_range_and_non_finite_values() {
    assert_eq!(
        LabColor::new(-0.1, 0.0, 0.0),
        Err(TokenError::LightnessOutOfRange(-0.1))
    );
    assert_eq!(
        LabColor::new(100.1, 0.0, 0.0),
        Err(TokenError::LightnessOutOfRange(100.1))
    );
    assert!(matches!(
        LabColor::new(f32::NAN, 0.0, 0.0),
        Err(TokenError::NonFiniteChannel)
    ));
    assert!(matches!(
        LabColor::new(50.0, f32::INFINITY, 0.0),
        Err(TokenError::NonFiniteChannel)
    ));
    assert!(matches!(
        LabColor::new(50.0, 0.0, f32::NEG_INFINITY),
        Err(TokenError::NonFiniteChannel)
    ));
}

#[test]
fn lab_extremes_convert_to_black_and_white_srgb() -> Result<(), TokenError> {
    let black = LabColor::new(0.0, 0.0, 0.0)?.to_srgb8();
    let white = LabColor::new(100.0, 0.0, 0.0)?.to_srgb8();
    assert_eq!(black, Srgb8::new(0, 0, 0));
    assert_eq!(white, Srgb8::new(255, 255, 255));
    Ok(())
}

#[test]
fn solarized_telemetry_tokens_are_distinct_between_dark_and_light() {
    let dark = TelemetryTokens::solarized_dark();
    let light = TelemetryTokens::solarized_light();

    assert!(dark.background.l() < light.background.l());
    assert!(dark.foreground.l() > light.foreground.l());
    assert_ne!(dark.error.to_srgb8(), dark.info.to_srgb8());
    assert_ne!(dark.warn.to_srgb8(), dark.debug.to_srgb8());
    assert_ne!(dark.trace.to_srgb8(), dark.error.to_srgb8());
}

proptest! {
    #[test]
    fn valid_lab_always_converts_deterministically(
        l in 0.0_f32..=100.0_f32,
        a in -128.0_f32..=127.0_f32,
        b in -128.0_f32..=127.0_f32,
    ) {
        let color = LabColor::new(l, a, b);
        prop_assert!(color.is_ok());
        if let Ok(lab) = color {
            prop_assert_eq!(lab.to_srgb8(), lab.to_srgb8());
        }
    }
}
