//! Main `vstrem` 3D VRM `VTuber` engine daemon and M3E control panel binary.

use std::process::ExitCode;
use vstrem_telemetry::{LogLevel, OutputMode, TelemetryConfig, init_global_telemetry};

fn main() -> ExitCode {
    let config = TelemetryConfig::new(LogLevel::Info, OutputMode::ConsoleOnly);
    if init_global_telemetry(&config).is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
