//! Contract tests for `Recursive` variable typography tokens in `vstrem-tokens`.

use vstrem_tokens::{
    RecursiveAxisProfile, TextStyleSpec, TokenError, TypographyScale, TypographyTokens,
};

const fn sample_profile() -> RecursiveAxisProfile {
    RecursiveAxisProfile {
        mono: 0.0,
        casl: 1.0,
        crsv: 0.5,
        slnt: 0.0,
        weight_regular: 450,
        weight_medium: 550,
        weight_bold: 700,
    }
}

const fn sample_style() -> TextStyleSpec {
    TextStyleSpec {
        size_px: 16.0,
        line_height_px: 24.0,
        tracking_em: 0.01,
    }
}

#[test]
fn text_style_spec_enforces_size_line_height_and_tracking() -> Result<(), TokenError> {
    let style = sample_style();
    style.validate()?;
    TextStyleSpec {
        line_height_px: style.size_px,
        ..style
    }
    .validate()?;
    assert_eq!(
        TextStyleSpec {
            size_px: 0.0,
            ..style
        }
        .validate(),
        Err(TokenError::InvalidDimension("size_px"))
    );
    assert_eq!(
        TextStyleSpec {
            line_height_px: 12.0,
            ..style
        }
        .validate(),
        Err(TokenError::InvalidDimension("line_height_px"))
    );
    assert_eq!(
        TextStyleSpec {
            tracking_em: f32::INFINITY,
            ..style
        }
        .validate(),
        Err(TokenError::InvalidDimension("tracking_em"))
    );
    Ok(())
}

#[test]
fn typography_scale_and_family_reject_invalid_entries() {
    let profile = sample_profile();
    let style = sample_style();

    let bad_scale = TypographyScale {
        headline_medium: TextStyleSpec {
            size_px: 0.0,
            ..style
        },
        title_medium: style,
        body_large: style,
        label_large: style,
        mono_metric: style,
    };
    assert_eq!(
        bad_scale.validate(),
        Err(TokenError::InvalidDimension("size_px"))
    );

    let empty_family = TypographyTokens {
        font_family_primary: String::from("   "),
        ui_casual: profile,
        telemetry_mono: profile,
        scale: TypographyScale {
            headline_medium: style,
            title_medium: style,
            body_large: style,
            label_large: style,
            mono_metric: style,
        },
    };
    assert_eq!(
        empty_family.validate(),
        Err(TokenError::InvalidDimension("font_family_primary"))
    );
}
