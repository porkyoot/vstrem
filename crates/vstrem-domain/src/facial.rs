//! Canonical `VRCFaceTracking` v2 (`Unified Expressions`) & biological ocular dynamics domain types.

use serde::{Deserialize, Serialize};

use super::primitives::{SignedUnitFloat, UnitFloat};
pub use super::vrcft::VrcftParam;

/// Active external face-tracking protocol detected by the OSC receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TrackingProtocol {
    /// No external face tracking stream active.
    #[default]
    None,
    /// Virtual Motion Capture (`/VMC/Ext/*`) protocol.
    Vmc,
    /// `VRChat` Face Tracking v2 (`/avatar/parameters/FT/v2/*` or `/avatar/parameters/v2/*`).
    VrcftV2,
}

/// Detected facial morph capability tier of the loaded `.vrm` avatar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum FacialRigCapability {
    /// Standard VRM 0.x/1.0 presets (`aa`, `ih`, `ou`, `ee`, `oh`, `blinkLeft`, `blinkRight`).
    #[default]
    StandardVrmPresets,
    /// Full 52 `ARKit` / Perfect Sync blendshape rig.
    PerfectSyncArkit52,
    /// Full `VRCFaceTracking` Unified Expressions rig (including tongue & split cheek/lip shapes).
    UnifiedExpressions,
}

/// Biological facial filtering & ocular dynamics preset profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TrackingProfile {
    /// Balanced asymmetric attack/release envelopes, eyelid-gaze coupling, and micro-saccades.
    #[default]
    Lifelike,
    /// Direct unfiltered 1:1 passthrough with coupling and procedural saccades disabled.
    Raw,
    /// Smoother cinematic envelopes and gentler ocular damping for dramatic shots.
    Cinematic,
}

/// Canonical pure Unified Expressions & biological ocular state held in [`crate::AppState`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UnifiedFacialState {
    /// Active detected external face-tracking protocol.
    pub protocol: TrackingProtocol,
    /// Capability tier of the loaded VRM avatar's facial rig.
    pub capability: FacialRigCapability,
    /// Active biological filtering & coupling preset profile.
    pub profile: TrackingProfile,
    /// Whether deterministic procedural micro-saccades are enabled when gaze is untracked.
    pub saccades_enabled: bool,
    /// Palpebral fissure eyelid-follows-gaze coupling strength in `[0.0, 1.0]`.
    pub eyelid_coupling: UnitFloat,
    /// Total VRCFT/VMC facial tracking packets ingested.
    pub packet_count: u64,
    /// Signed left eye horizontal gaze `[-1, 1]`.
    pub eye_left_x: SignedUnitFloat,
    /// Signed right eye horizontal gaze `[-1, 1]`.
    pub eye_right_x: SignedUnitFloat,
    /// Signed left eye vertical gaze `[-1, 1]`.
    pub eye_left_y: SignedUnitFloat,
    /// Signed right eye vertical gaze `[-1, 1]`.
    pub eye_right_y: SignedUnitFloat,
    /// Pupil dilation `[0, 1]`.
    pub eye_dilation: UnitFloat,
    /// Milliseconds elapsed since the last live eye-gaze packet.
    pub gaze_silence_ms: u32,
    /// Active procedural micro-saccade horizontal angular offset in radians.
    pub saccade_offset_x: f32,
    /// Active procedural micro-saccade vertical angular offset in radians.
    pub saccade_offset_y: f32,
    /// Countdown timer in milliseconds until the next procedural micro-saccade dart.
    pub saccade_timer_ms: u32,
    /// Tongue extension `[0, 1]`.
    pub tongue_out: UnitFloat,
    /// Signed tongue horizontal offset `[-1, 1]`.
    pub tongue_x: SignedUnitFloat,
    /// Signed tongue vertical offset `[-1, 1]`.
    pub tongue_y: SignedUnitFloat,
    /// Tongue roll `[0, 1]`.
    pub tongue_roll: UnitFloat,
    /// Tongue upward curl `[0, 1]`.
    pub tongue_curl_up: UnitFloat,
    /// Bilabial lip seal occlusion `[0, 1]`.
    pub mouth_closed: UnitFloat,
    /// Left cheek suck `[0, 1]`.
    pub cheek_suck_left: UnitFloat,
    /// Right cheek suck `[0, 1]`.
    pub cheek_suck_right: UnitFloat,
    /// Upper lip suck `[0, 1]`.
    pub lip_suck_upper: UnitFloat,
    /// Lower lip suck `[0, 1]`.
    pub lip_suck_lower: UnitFloat,
    /// Asymmetric-envelope filtered left blink `[0, 1]`.
    pub env_blink_left: UnitFloat,
    /// Asymmetric-envelope filtered right blink `[0, 1]`.
    pub env_blink_right: UnitFloat,
    /// Asymmetric-envelope filtered bilabial lip seal `[0, 1]`.
    pub env_mouth_closed: UnitFloat,
}

impl Default for UnifiedFacialState {
    fn default() -> Self {
        Self {
            protocol: TrackingProtocol::None,
            capability: FacialRigCapability::StandardVrmPresets,
            profile: TrackingProfile::Lifelike,
            saccades_enabled: true,
            eyelid_coupling: UnitFloat::clamped(0.30),
            packet_count: 0,
            eye_left_x: SignedUnitFloat::ZERO,
            eye_right_x: SignedUnitFloat::ZERO,
            eye_left_y: SignedUnitFloat::ZERO,
            eye_right_y: SignedUnitFloat::ZERO,
            eye_dilation: UnitFloat::clamped(0.5),
            gaze_silence_ms: 2_000,
            saccade_offset_x: 0.0,
            saccade_offset_y: 0.0,
            saccade_timer_ms: 800,
            tongue_out: UnitFloat::ZERO,
            tongue_x: SignedUnitFloat::ZERO,
            tongue_y: SignedUnitFloat::ZERO,
            tongue_roll: UnitFloat::ZERO,
            tongue_curl_up: UnitFloat::ZERO,
            mouth_closed: UnitFloat::ZERO,
            cheek_suck_left: UnitFloat::ZERO,
            cheek_suck_right: UnitFloat::ZERO,
            lip_suck_upper: UnitFloat::ZERO,
            lip_suck_lower: UnitFloat::ZERO,
            env_blink_left: UnitFloat::ZERO,
            env_blink_right: UnitFloat::ZERO,
            env_mouth_closed: UnitFloat::ZERO,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FacialRigCapability, TrackingProfile, TrackingProtocol, UnifiedFacialState};

    #[test]
    fn default_unified_facial_state_uses_lifelike_profile_and_saccades_enabled() {
        let state = UnifiedFacialState::default();
        assert_eq!(state.protocol, TrackingProtocol::None);
        assert_eq!(state.capability, FacialRigCapability::StandardVrmPresets);
        assert_eq!(state.profile, TrackingProfile::Lifelike);
        assert!(state.saccades_enabled);
        assert!((state.eyelid_coupling.get() - 0.30).abs() < 1e-6);
    }
}
