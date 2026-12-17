//! Main `vstrem` 3D VRM `VTuber` engine daemon with `PipeWire` output and `--preview-window`.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use clap::{Parser, Subcommand};
use tokio::sync::{mpsc, watch};
use vstrem::actor::HeadlessActor;
use vstrem::preview::{PreviewConfig, run_preview_window};
use vstrem::runtime::{RuntimeConfig, create_shared_actor, run_runtime_loop};
use vstrem::storybook_cli::{StorybookArgs, run_storybook_check_all, run_storybook_snapshots};
use vstrem::storybook_export::run_storybook_export;
use vstrem::storybook_window::run_storybook_window;
use vstrem::studio_window::{StudioConfig, run_studio_window};
use vstrem_domain::AppEvent;
use vstrem_ipc::{DEFAULT_OSC_PORT, default_socket_path};
use vstrem_telemetry::{LogLevel, OutputMode, TelemetryConfig, init_global_telemetry};

#[derive(Debug, Subcommand)]
enum VstremCommand {
    /// Interactive Atomic Design Storybook, X-Ray `56px` verifier, and PNG snapshot exporter.
    Storybook(StorybookArgs),
}

#[derive(Debug, Parser)]
#[command(name = "vstrem", version, about = "vstrem 3D VRM VTuber runtime")]
struct VstremArgs {
    /// Optional subcommand (e.g. `storybook`).
    #[command(subcommand)]
    command: Option<VstremCommand>,
    /// Path to a `.vrm` avatar file to load immediately at startup.
    #[arg(long)]
    avatar: Option<PathBuf>,
    /// Open a minimal raw `winit` preview window displaying the live `wgpu` VRM framebuffer.
    #[arg(long, default_value_t = false)]
    preview_window: bool,
    /// Open the full 14-screen M3E Studio GUI with Safe-Stream Staging and `VrmRenderer`.
    #[arg(long, default_value_t = false)]
    studio: bool,
    /// Override the Unix IPC socket path.
    #[arg(long)]
    socket: Option<PathBuf>,
    /// IP address to bind for incoming OSC/VMC UDP packets.
    #[arg(long, default_value = "127.0.0.1")]
    osc_bind: std::net::IpAddr,
    /// UDP port for incoming OSC/VMC tracking packets.
    #[arg(long, default_value_t = DEFAULT_OSC_PORT)]
    osc_port: u16,
    /// Output frame width in pixels.
    #[arg(long, default_value_t = 1280)]
    width: u32,
    /// Output frame height in pixels.
    #[arg(long, default_value_t = 720)]
    height: u32,
    /// Optional `V4L2` camera device path (e.g. `/dev/video10`) for face-tracking preview.
    #[arg(long)]
    camera: Option<String>,
}

fn run_storybook(args: &StorybookArgs) -> ExitCode {
    if args.check_all {
        match run_storybook_check_all(args) {
            Ok(summary) => {
                println!("{summary}");
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                eprintln!("storybook verify FAILED: {err}");
                return ExitCode::FAILURE;
            }
        }
    }
    if args.export.export_png.is_some() {
        match run_storybook_export(args) {
            Ok(files) => {
                println!("storybook export OK: wrote {} PNGs", files.len());
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                eprintln!("storybook export FAILED: {err}");
                return ExitCode::FAILURE;
            }
        }
    }
    if let Some(dir) = &args.snapshot_dir {
        match run_storybook_snapshots(args, dir) {
            Ok(files) => {
                println!(
                    "storybook snapshots OK: wrote {} PNGs to {}",
                    files.len(),
                    dir.display()
                );
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                eprintln!("storybook snapshots FAILED: {err}");
                return ExitCode::FAILURE;
            }
        }
    }
    if let Err(err) = run_storybook_window(args) {
        eprintln!("storybook window FAILED: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args = VstremArgs::parse();
    if let Some(VstremCommand::Storybook(sb_args)) = &args.command {
        return run_storybook(sb_args);
    }
    let config = TelemetryConfig::new(LogLevel::Info, OutputMode::ConsoleOnly);
    let Ok(reload_handle) = init_global_telemetry(&config) else {
        return ExitCode::FAILURE;
    };

    let runtime_cfg = RuntimeConfig {
        socket_path: args.socket.unwrap_or_else(default_socket_path),
        avatar_path: args.avatar,
        osc_bind: args.osc_bind,
        osc_port: args.osc_port,
        width: args.width,
        height: args.height,
        external_preview: args.preview_window || args.studio,
    };
    let actor = create_shared_actor(Some(reload_handle));
    if args.studio {
        let cfg = StudioConfig {
            width: runtime_cfg.width,
            height: runtime_cfg.height,
        };
        run_with_window(runtime_cfg, actor, move |a, tx| {
            run_studio_window(cfg, a, tx)
        })
    } else if args.preview_window {
        let cfg = PreviewConfig {
            width: runtime_cfg.width,
            height: runtime_cfg.height,
            camera_device: args.camera,
        };
        run_with_window(runtime_cfg, actor, move |a, tx| {
            run_preview_window(cfg, a, tx)
        })
    } else {
        run_headless_daemon(runtime_cfg, actor)
    }
}

fn run_with_window(
    runtime_cfg: RuntimeConfig,
    actor: Arc<Mutex<HeadlessActor>>,
    launch: impl FnOnce(Arc<Mutex<HeadlessActor>>, mpsc::Sender<AppEvent>) -> Result<(), String>,
) -> ExitCode {
    let (ext_tx, ext_rx) = mpsc::channel::<AppEvent>(64);
    let (shut_tx, shut_rx) = watch::channel(false);
    let bg_actor = Arc::clone(&actor);
    std::thread::spawn(move || {
        if let Ok(rt) = tokio::runtime::Runtime::new()
            && let Err(err) = rt.block_on(run_runtime_loop(runtime_cfg, bg_actor, ext_rx, shut_rx))
        {
            tracing::error!(error = %err, "background_runtime_failed");
        }
    });
    let res = launch(actor, ext_tx);
    if let Err(err) = shut_tx.send(true) {
        tracing::debug!(error = %err, "shutdown_channel_closed");
    }
    if let Err(err) = res {
        tracing::error!(error = %err, "window_run_failed");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run_headless_daemon(runtime_cfg: RuntimeConfig, actor: Arc<Mutex<HeadlessActor>>) -> ExitCode {
    let (_ext_tx, ext_rx) = mpsc::channel::<AppEvent>(64);
    let (shut_tx, shut_rx) = watch::channel(false);
    let Ok(rt) = tokio::runtime::Runtime::new() else {
        return ExitCode::FAILURE;
    };
    let run_res = rt.block_on(async move {
        tokio::spawn(async move {
            if tokio::signal::ctrl_c().await.is_ok()
                && let Err(err) = shut_tx.send(true)
            {
                tracing::debug!(error = %err, "shutdown_channel_closed");
            }
        });
        run_runtime_loop(runtime_cfg, actor, ext_rx, shut_rx).await
    });
    if let Err(err) = run_res {
        tracing::error!(error = %err, "vstrem_runtime_failed");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
