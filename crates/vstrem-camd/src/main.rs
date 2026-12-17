//! `vstrem-camd` headless webcam -> ONNX CPU -> UDP OSC/VMC (`127.0.0.1:39539`) daemon binary.

use std::process::ExitCode;

use clap::Parser;
use vstrem_camd::{CamdArgs, run_camd};
use vstrem_telemetry::{LogLevel, OutputMode, TelemetryConfig, init_global_telemetry};

#[tokio::main]
async fn main() -> ExitCode {
    let args = CamdArgs::parse();
    let config = TelemetryConfig::new(LogLevel::Info, OutputMode::ConsoleOnly);
    if init_global_telemetry(&config).is_err() {
        return ExitCode::FAILURE;
    }
    match run_camd(&args).await {
        Ok(_) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(error = %err, "vstrem_camd_failed");
            ExitCode::FAILURE
        }
    }
}
