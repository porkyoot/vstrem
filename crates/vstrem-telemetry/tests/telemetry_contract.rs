//! Contract tests for `vstrem-telemetry` pipeline, dynamic reload, and token palette.

use ratatui::style::Color;
use vstrem_telemetry::{
    FilterSpec, LogLevel, OutputMode, TargetDirective, TelemetryConfig, TelemetryError,
    TelemetryPalette, build_subscriber,
};
use vstrem_tokens::TelemetryTokens;

#[test]
fn filter_spec_builds_deterministic_directives() -> Result<(), TelemetryError> {
    let spec = FilterSpec::new(LogLevel::Info)
        .with_target(TargetDirective::new("vstrem_core", LogLevel::Trace)?)
        .with_target(TargetDirective::new("vstrem_adapters", LogLevel::Warn)?);

    assert_eq!(
        spec.to_directive_string(),
        "info,vstrem_adapters=warn,vstrem_core=trace"
    );
    let _filter = spec.build_env_filter()?;
    Ok(())
}

#[test]
fn target_directive_rejects_empty_or_whitespace_target() {
    assert!(matches!(
        TargetDirective::new("", LogLevel::Debug),
        Err(TelemetryError::InvalidTarget(_))
    ));
    assert!(matches!(
        TargetDirective::new("vstrem core", LogLevel::Debug),
        Err(TelemetryError::InvalidTarget(_))
    ));
}

#[test]
fn telemetry_palette_derives_all_colors_from_vstrem_tokens() {
    let tokens = TelemetryTokens::solarized_dark();
    let palette = TelemetryPalette::from_tokens(&tokens);

    let expected_err = tokens.error.to_srgb8();
    let expected_warn = tokens.warn.to_srgb8();
    let expected_info = tokens.info.to_srgb8();
    let expected_debug = tokens.debug.to_srgb8();
    let expected_trace = tokens.trace.to_srgb8();

    assert_eq!(
        palette.error_style().fg,
        Some(Color::Rgb(expected_err.r, expected_err.g, expected_err.b))
    );
    assert_eq!(
        palette.warn_style().fg,
        Some(Color::Rgb(
            expected_warn.r,
            expected_warn.g,
            expected_warn.b
        ))
    );
    assert_eq!(
        palette.info_style().fg,
        Some(Color::Rgb(
            expected_info.r,
            expected_info.g,
            expected_info.b
        ))
    );
    assert_eq!(
        palette.debug_style().fg,
        Some(Color::Rgb(
            expected_debug.r,
            expected_debug.g,
            expected_debug.b
        ))
    );
    assert_eq!(
        palette.trace_style().fg,
        Some(Color::Rgb(
            expected_trace.r,
            expected_trace.g,
            expected_trace.b
        ))
    );
}

#[test]
fn reload_handle_updates_level_dynamically_at_runtime() -> Result<(), TelemetryError> {
    let config = TelemetryConfig::new(LogLevel::Error, OutputMode::ConsoleOnly);
    let (dispatch, handle) = build_subscriber(&config)?;

    tracing::dispatcher::with_default(&dispatch, || {
        assert!(!tracing::enabled!(target: "vstrem_core", tracing::Level::DEBUG));
        assert!(tracing::enabled!(target: "vstrem_core", tracing::Level::ERROR));
    });

    handle.set_target_level("vstrem_core", LogLevel::Trace)?;

    tracing::dispatcher::with_default(&dispatch, || {
        assert!(tracing::enabled!(target: "vstrem_core", tracing::Level::TRACE));
        assert!(tracing::enabled!(target: "vstrem_core", tracing::Level::DEBUG));
        assert!(!tracing::enabled!(target: "other_crate", tracing::Level::INFO));
    });

    handle.set_default_level(LogLevel::Warn)?;

    tracing::dispatcher::with_default(&dispatch, || {
        assert!(tracing::enabled!(target: "other_crate", tracing::Level::WARN));
        assert!(!tracing::enabled!(target: "other_crate", tracing::Level::INFO));
    });

    Ok(())
}

#[test]
fn tui_pipeline_wires_daemon_log_ring_without_hardcoded_colors() -> Result<(), TelemetryError> {
    let config =
        TelemetryConfig::new(LogLevel::Info, OutputMode::ConsoleAndTui).with_ansi_console(false);
    let (dispatch, handle) = build_subscriber(&config)?;
    let palette = TelemetryPalette::from_tokens(&TelemetryTokens::solarized_dark());
    assert!(palette.surface_style().bg.is_some());

    handle.set_default_level(LogLevel::Debug)?;
    tracing::dispatcher::with_default(&dispatch, || {
        assert!(tracing::enabled!(target: "vstrem_telemetry", tracing::Level::DEBUG));
        tracing::debug!(target: "vstrem_telemetry", "ring_debug_event");
    });
    assert_eq!(handle.log_ring().since(0).0.len(), 1);
    Ok(())
}
