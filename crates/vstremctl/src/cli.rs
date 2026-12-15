//! Complete `clap` CLI definition for `vstremctl`.

use std::path::PathBuf;

use clap::{ArgAction, Parser, Subcommand};

/// `vstremctl` — CLI controller, Solarized TUI telemetry viewer, and MCP server for `vstrem`.
#[derive(Debug, Parser)]
#[command(name = "vstremctl", version, about = "Control and observe vstrem")]
pub struct Cli {
    /// Override the Unix domain socket path (defaults to `$XDG_RUNTIME_DIR/vstrem.sock`).
    #[arg(long, global = true)]
    pub socket: Option<PathBuf>,
    /// Subcommand to execute.
    #[command(subcommand)]
    pub command: RootCommand,
}

/// Top-level `vstremctl` subcommands.
#[derive(Debug, Subcommand)]
pub enum RootCommand {
    /// Manage the active `.vrm` avatar model.
    Avatar {
        /// Avatar action.
        #[command(subcommand)]
        action: AvatarCommand,
    },
    /// Query current `vstrem` state and runtime metrics.
    Status {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Control the stage orbit camera, FOV, framing aspect ratio, and presets.
    Camera {
        /// Camera action.
        #[command(subcommand)]
        action: CameraCommand,
    },
    /// Control VRM facial expressions, winks, and auto-blink.
    Expression {
        /// Expression action.
        #[command(subcommand)]
        action: ExpressionCommand,
    },
    /// Control procedural breathing and 6DoF pose recalibration.
    Motion {
        /// Motion action.
        #[command(subcommand)]
        action: MotionCommand,
    },
    /// Configure directional wind and `SpringBone` gust turbulence.
    Wind {
        /// Enable or disable wind (`true`/`false`).
        #[arg(long, action = ArgAction::Set)]
        on: bool,
        /// Wind azimuth direction in degrees.
        #[arg(long, allow_hyphen_values = true)]
        angle: f32,
        /// Normalized wind force in `[0.0, 1.0]`.
        #[arg(long)]
        force: f32,
        /// Normalized gust turbulence in `[0.0, 1.0]`.
        #[arg(long)]
        gust: f32,
    },
    /// Control CIELAB ambient screen-color sync and timed lighting effects.
    Light {
        /// Lighting action.
        #[command(subcommand)]
        action: LightCommand,
    },
    /// Control bone-attached 3D props.
    Prop {
        /// Prop action.
        #[command(subcommand)]
        action: PropCommand,
    },
    /// Spawn or clear autonomous Stage FX alerts.
    Fx {
        /// Stage FX action.
        #[command(subcommand)]
        action: FxCommand,
    },
    /// Select peripheral rig mode (`auto`, `gamepad`, `kbm`, `none`).
    Rig {
        /// Target rig mode (`auto`, `gamepad`, `kbm`, `none`).
        mode: String,
    },
    /// Dynamically adjust runtime `tracing` / `tui-logger` verbosity.
    Log {
        /// Log action.
        #[command(subcommand)]
        action: LogCommand,
    },
    /// Launch the live Solarized `ratatui` + `tui-logger` telemetry cockpit.
    #[command(visible_alias = "top")]
    Tui,
    /// Run the `rmcp` Model Context Protocol (MCP) server over `stdio`.
    Mcp,
}

/// Avatar subcommands.
#[derive(Debug, Subcommand)]
pub enum AvatarCommand {
    /// Load a `.vrm` file from disk.
    Load {
        /// Path to the `.vrm` file.
        path: String,
    },
}

/// Camera subcommands.
#[derive(Debug, Subcommand)]
pub enum CameraCommand {
    /// Recall camera preset slot (`1..=8`).
    Preset {
        /// Slot index in `1..=8`.
        slot: u8,
    },
    /// Save current camera pose into preset slot (`1..=8`).
    Save {
        /// Slot index in `1..=8`.
        slot: u8,
    },
    /// Orbit camera by yaw/pitch degrees and distance delta in meters.
    Orbit {
        /// Yaw delta in degrees.
        #[arg(long, allow_hyphen_values = true)]
        yaw: f32,
        /// Pitch delta in degrees.
        #[arg(long, allow_hyphen_values = true)]
        pitch: f32,
        /// Distance delta in meters.
        #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
        dist: f32,
    },
    /// Set vertical FOV in degrees (`10..=120`).
    Fov {
        /// Vertical field of view in degrees.
        degrees: f32,
    },
    /// Set framing aspect ratio (`16:9`, `9:16`, `1:1`, `4:3`).
    Aspect {
        /// Aspect ratio token.
        preset: String,
    },
}

/// Facial expression subcommands.
#[derive(Debug, Subcommand)]
pub enum ExpressionCommand {
    /// Set emotion preset (`neutral`, `happy`, `angry`, `sad`, `relaxed`, `surprised`).
    Set {
        /// Preset name.
        preset: String,
        /// Optional normalized weight in `[0.0, 1.0]`.
        #[arg(long)]
        weight: Option<f32>,
    },
    /// Trigger or clear a manual wink (`left`, `right`, `none`).
    Wink {
        /// Wink side (`left`, `right`, `none`).
        side: String,
    },
    /// Enable or disable deterministic auto-blink (`on` or `off`).
    Blink {
        /// State (`on` or `off`).
        state: String,
    },
}

/// Procedural motion subcommands.
#[derive(Debug, Clone, Copy, Subcommand)]
pub enum MotionCommand {
    /// Configure breathing rate (BPM) and chest amplitude (`0..=1`).
    Breathing {
        /// Breaths per minute (`3..=120`).
        #[arg(long)]
        bpm: f32,
        /// Chest expansion amplitude (`0..=1`).
        #[arg(long)]
        amp: f32,
    },
    /// Recalibrate 6DoF avatar pose to neutral identity.
    Recalibrate,
}

/// CIELAB lighting subcommands.
#[derive(Debug, Subcommand)]
pub enum LightCommand {
    /// Toggle CIELAB ambient screen-color synchronization (`on` or `off`).
    Ambient {
        /// State (`on` or `off`).
        state: String,
        /// Optional blend intensity in `[0.0, 1.0]`.
        #[arg(long)]
        intensity: Option<f32>,
    },
    /// Trigger a timed CIELAB lighting effect (`flash` or `neon`).
    Effect {
        /// Effect kind (`flash` or `neon`).
        kind: String,
    },
}

/// Attached 3D prop subcommands.
#[derive(Debug, Subcommand)]
pub enum PropCommand {
    /// Toggle visibility of a bone-attached prop by ID.
    Toggle {
        /// Prop identifier.
        id: String,
        /// Optional explicit visibility (`true` or `false`).
        #[arg(long)]
        visible: Option<bool>,
    },
}

/// Autonomous Stage FX subcommands.
#[derive(Debug, Subcommand)]
pub enum FxCommand {
    /// Spawn a visual Stage FX alert (`confetti`, `hearts`, `sparkles`).
    Spawn {
        /// FX kind (`confetti`, `hearts`, `sparkles`).
        kind: String,
        /// Optional duration in milliseconds.
        #[arg(long)]
        ms: Option<u32>,
    },
    /// Clear all active Stage FX instances.
    Clear,
}

/// Runtime telemetry log subcommands.
#[derive(Debug, Subcommand)]
pub enum LogCommand {
    /// Dynamically change `tracing` / `tui-logger` log level.
    Level {
        /// Level (`trace`, `debug`, `info`, `warn`, `error`).
        level: String,
        /// Optional crate/module target filter.
        #[arg(long)]
        target: Option<String>,
    },
}
