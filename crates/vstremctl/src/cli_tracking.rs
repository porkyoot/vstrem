//! `vstremctl tracking` and `motion` subcommand definitions.

use clap::Subcommand;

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

/// Face-tracking dynamics & diagnostics subcommands (`vstremctl tracking ...`).
#[derive(Debug, Clone, Subcommand)]
pub enum TrackingCommand {
    /// Select biological face-tracking profile (`lifelike`, `raw`, `cinematic`).
    Profile {
        /// Profile name (`lifelike`, `raw`, `cinematic`).
        profile: String,
    },
    /// Enable or disable deterministic physiological micro-saccades (`on` or `off`).
    Saccades {
        /// State (`on` or `off`).
        state: String,
    },
    /// Set palpebral fissure eyelid-follows-gaze coupling strength (`0.0..=1.0`).
    EyelidCoupling {
        /// Coupling strength in `[0.0, 1.0]`.
        weight: f32,
    },
    /// Query active tracking protocol, avatar rig capability tier, and channel status.
    Status {
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}
