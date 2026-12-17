//! `vstremctl` CLI controller, live TUI telemetry viewer, and MCP server binary.

use std::process::ExitCode;

use clap::Parser;
use vstrem_ipc::{IpcRequest, IpcResponse, default_socket_path, send_request};
use vstrem_telemetry::{LogLevel, OutputMode, TelemetryConfig, init_global_telemetry};
use vstremctl::cli::{Cli, RootCommand};
use vstremctl::cli_map::to_ipc_command;
use vstremctl::cli_tracking::TrackingCommand;
use vstremctl::format::format_response;
use vstremctl::mcp_server::run_mcp_stdio;
use vstremctl::tui_app::run_tui;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let mode = match &cli.command {
        RootCommand::Tui => OutputMode::TuiOnly,
        _ => OutputMode::ConsoleOnly,
    };
    let config = TelemetryConfig::new(LogLevel::Info, mode);
    if init_global_telemetry(&config).is_err() {
        return ExitCode::FAILURE;
    }

    let socket_path = cli.socket.unwrap_or_else(default_socket_path);
    match run_cli(cli.command, socket_path).await {
        Ok(Some(output)) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("vstremctl error: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn run_cli(
    command: RootCommand,
    socket_path: std::path::PathBuf,
) -> Result<Option<String>, String> {
    match command {
        RootCommand::Tui => {
            run_tui(&socket_path).await?;
            Ok(None)
        }
        RootCommand::Mcp => {
            run_mcp_stdio(socket_path).await?;
            Ok(None)
        }
        other => {
            let as_json = matches!(
                &other,
                RootCommand::Status { json: true }
                    | RootCommand::Tracking {
                        action: TrackingCommand::Status { json: true },
                    }
            );
            let Some(ipc_cmd) = to_ipc_command(other)? else {
                return Ok(None);
            };
            let response = send_request(&socket_path, &IpcRequest::new(ipc_cmd))
                .await
                .map_err(|err| err.to_string())?;
            let is_err = matches!(response, IpcResponse::Error { .. });
            let formatted = format_response(&response, as_json)?;
            if is_err {
                return Err(formatted);
            }
            Ok(Some(formatted))
        }
    }
}
