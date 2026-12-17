# Issue 105 — Phase 1.5 : Low-Latency CPU Face Tracking (`vstrem-camd`) & Unified OSC/VMC Pipeline

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.5
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `property-based-testing`, `rust-best-practices`, `rust-review`, `garde-fou`

## Goal

Implement end-to-end, low-latency CPU face tracking in `crates/vstrem-camd` and unify its OSC/VMC pipeline with `vstrem-domain`, `vstrem-core`, `vstrem-ipc`, and `vstrem-adapters`, so webcam tracking and VR tracking (Baballonia / VRCFaceTracking) share the exact same OSC contract.

## Delivered Architecture

1. **Pure Face-Tracking Pipeline (`vstrem-core::tracking` & `vstrem-domain::CalibrationOffset`)**:
   - `crates/vstrem-core/src/tracking/one_euro.rs` & `one_euro_quat.rs`: Pure deterministic 1€ adaptive low-pass filter (`OneEuroParams`, `OneEuroScalar`, `OneEuroVec3`, `OneEuroQuat` with hemisphere-consistent slerp, `NaN`/`Inf`/zero-`dt` state hold).
   - `crates/vstrem-core/src/tracking/pose.rs`: 4x4 facial transform -> right-handed VRM humanoid `Head`/`Neck` 70%/30% split (`Quat::slerp`), horizontal mirroring (`mirror_x`), yaw/pitch/roll clamping, bounded translation.
   - `crates/vstrem-core/src/tracking/blendshapes.rs`: Deadzone/gain curve (`BlendshapeCurve`) mapping all 52 `ArkitBlendshape` variants to `UnitFloat`, plus `extract_eye_gaze` driving `LeftEye`/`RightEye` VRM bones.
   - `crates/vstrem-domain/src/motion.rs` & `crates/vstrem-core/src/motion.rs`: Live `CalibrationOffset` neutral pose calibration (`calibrate(p) * p == Identity`), wired to `vstremctl motion recalibrate` and MCP tool `recalibrate_tracking`.
   - `crates/vstrem-core/src/expression.rs`: `ExpressionState::tracking_timeout_ms` smoothly yields procedural auto-blink on live OSC `EyeBlinkLeft`/`EyeBlinkRight` and resumes seamlessly after timeout.
2. **Unified Pure OSC/VMC Codec (`vstrem-adapters::input::osc_vmc` & `osc_vmc_encode`)**:
   - `encode_vmc_frame(&TrackedFaceFrame) -> Vec<OscPacket>` and `encode_vmc_frame_bytes` emitting `/VMC/Ext/Bone/Pos` (`Head`, `Neck`, `LeftEye`, `RightEye`), `/VMC/Ext/Blend/Val` (52 ARKit shapes), and `/VMC/Ext/Blend/Apply`.
   - `decode_osc_packet(&OscPacket, now_ms: u64) -> SmallVec<[AppEvent; 8]>` supporting VMC, VRCFaceTracking v2 (`/avatar/parameters/FT/v2/*`), and `/vstrem/*`.
3. **Imperative Shell (`crates/vstrem-camd`)**:
   - `clap` CLI (`--device`, `--width`, `--height`, `--fps`, `--osc-target`, `--model-dir`, `--min-cutoff`, `--beta`, `--no-mirror`, `--synthetic`, `--max-frames`).
   - `FrameSource` port with `V4l2FrameSource` (`YUYV`, `YU12`/I420, `MJPG`, `RGB3`) and `SyntheticFrameSource`.
   - `FaceEstimator` port with `OnnxFaceEstimator` (`ort` CPU EP, `intra_threads = 2`, dynamic NCHW/NHWC input inspection, ROI tracking, 468/478-point `MediaPipe` landmark pose & blendshape decoder) and `SyntheticFaceEstimator`.
   - `tracing` observability (`capture_ms`, `infer_ms`, `confidence`, `camd_face_acquired` / `camd_face_lost`, `effective_fps`).

## CLI Commands (Fetch Models & Run Alongside `vstrem`)

```bash
# 1. Download and SHA-256 verify the MediaPipe Face Mesh ONNX model into $XDG_DATA_HOME/vstrem/models/
mise exec -- task fetch-models

# 2. Launch vstrem (with PipeWire output + preview window, listening on UDP 39539)
mise exec -- task run:preview

# 3a. Launch vstrem-camd with a real Linux V4L2 webcam (e.g. /dev/video10)
mise exec -- task camd DEVICE=/dev/video10

# 3b. Or launch vstrem-camd in deterministic headless synthetic mode (no webcam required)
mise exec -- task run:camd:synthetic

# 4. Recalibrate neutral head pose live on incoming OSC streams
mise exec -- task ctl -- motion recalibrate
```

## Verification Summary

- [x] Strict TDD Red-Green-Refactor + `proptest` suites in `crates/vstrem-core/tests/tracking_proptests.rs` and `crates/vstrem-adapters/tests/osc_vmc_roundtrip.rs`.
- [x] **100% `cargo-mutants` kill rate (0 surviving mutants, 0 timeouts)**:
  - `vstrem-domain/src/motion.rs` (`CalibrationOffset`): **13 caught, 0 missed**
  - `vstrem-core/src/tracking/*.rs`: **110 caught, 0 missed**
  - `vstrem-adapters/src/input/osc_vmc*.rs`: **60 caught, 0 missed**
- [x] End-to-end integration test (`crates/vstrem-camd/tests/camd_osc_e2e.rs`) verifying `vstrem-camd --synthetic` -> UDP OSC/VMC -> `vstrem-adapters` -> `vstrem-core`.
- [x] Live hardware test on `/dev/video10` (`Phone Camera`, 1920×1080 `YU12`) with `/usr/lib/libonnxruntime.so`: `capture_ms=6`, `infer_ms=7`, `effective_fps=31.2`.
- [x] `mise exec -- task check` 100% green (`fmt`, `clippy -D warnings`, `garde check` 0 violations across 178 files, `cargo deny check`, `cargo nextest`).
