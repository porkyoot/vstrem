# Issue 106 — Lifelike VRCFT v2 (Unified Expressions) & Biological Face Tracking

- **ID:** `106`
- **Status:** `Closed`
- **Milestone:** `E1-noyau-vrm-mvp` (`crates/vstrem-domain`, `crates/vstrem-core`, `crates/vstrem-ipc`, `crates/vstrem-adapters`, `crates/vstremctl`)
- **Depends On:** `102-pure-core-engine`, `104-wgpu-vrm-pipewire-osc`, `105-face-tracking-camd-osc`
- **Required Skills:** `.agents/skills/vstrem-4planes/SKILL.md`, `.agents/skills/tdd-mutants-100/SKILL.md`
- **Quality Gates:** `task check` (`cargo fmt`, `clippy -D warnings`, `garde check`, `cargo deny`, `cargo nextest`) + **100% `cargo-mutants`** (0 surviving mutants, 0 timeouts on all pure modules)

## Delivered Architecture

1. **VRCFT v2 Unified Expressions Domain & Pure OSC Decoder**:
   - `crates/vstrem-domain/src/facial.rs` & `vrcft.rs`: `UnifiedFacialState`, `VrcftParam` (all 52 Unified Expressions parameters), `TrackingProtocol`, `FacialRigCapability`, `TrackingProfile`.
   - `crates/vstrem-adapters/src/input/osc_vrcft.rs` & `osc_vmc.rs`: Pure `decode_vrcft_v2_message` & `decode_vrcft_and_vmc_packet` supporting `/avatar/parameters/FT/v2/*`, `/avatar/parameters/v2/*`, and `/VMC/Ext/*`.
   - `crates/vstrem-core/src/facial/vrcft.rs` & `vrcft_map.rs`: Pure ingestion with VRCFT v2 `EyeLidLeft/Right` split range (`[0..0.8]` blink, `(0.8..1.0]` eyeWide), signed split axes (`JawX`, `MouthX`, `EyeLeftX/RightX/Y`, `TongueX/Y`), `MouthClosed` bilabial occlusion, and tongue tracking.
2. **Capability-Aware VRM Morph Resolver & Anti-Clipping Budgets**:
   - `crates/vstrem-core/src/facial/resolver.rs`: `classify_rig_capability` (`UnifiedExpressions`, `PerfectSyncArkit52`, `StandardVrmPresets`) auto-invoked on `AvatarLoaded`, plus `resolve_vrm_presets` synthesizing `aa/ih/ou/ee/oh` with `aa + ih + ou + ee + oh <= 1.0` normalization and per-eye eyelid closure `<= 1.0`.
   - `crates/vstrem-adapters/src/renderer/morph.rs`, `expr_names.rs`, & `gpu_pass.rs`: Wired `resolve_facial_mesh_morph_weights` directly into `wgpu` rendering.
3. **Biological Ocular & Micro-Expression Dynamics**:
   - `crates/vstrem-core/src/facial/envelope.rs`: Pure `asymmetric_envelope` (`15 ms` attack / `55 ms` release in `Lifelike`, `25 ms` / `85 ms` in `Cinematic`, instant in `Raw`) and dual-threshold `snap_unit_weight` (`<= low_snap -> 0.0`, `>= high_snap -> 1.0`, smooth mid-range).
   - `crates/vstrem-core/src/facial/ocular.rs`: Palpebral fissure coupling (eyelid follows vertical gaze), Duchenne smile-to-cheek-squint coupling, deterministic PRNG physiological micro-saccades with immediate live-gaze handover, and vergence-safe eye bone clamping (`clamp_vergence`).
4. **CLI, Unix IPC & MCP Controls**:
   - `vstremctl tracking profile <lifelike|raw|cinematic>`, `vstremctl tracking saccades <on|off>`, `vstremctl tracking eyelid-coupling <0.0..1.0>`, `vstremctl tracking status [--json]`.
   - Mirrored as strongly-typed MCP tools (`tracking_profile`, `tracking_saccades`, `tracking_eyelid_coupling`, `tracking_status`) in `vstrem-ipc` & `vstremctl mcp`.

## Verification Summary

- [x] Unit, analytical, and `proptest` suites in `crates/vstrem-core/tests/facial_proptests.rs`, `facial_analytical.rs`, and `facial_saccade_tests.rs`.
- [x] **100% `cargo-mutants` kill rate (0 surviving mutants, 0 timeouts)**:
  - `vstrem-core/src/facial/*.rs`: **238 caught, 2 unviable, 0 missed**
  - `vstrem-adapters/src/input/osc_vrcft.rs`: **6 caught, 2 unviable, 0 missed**
  - `vstrem-ipc/src/translate_tracking.rs`: **6 caught, 1 unviable, 0 missed**
- [x] `mise exec -- task check` 100% green (`fmt`, `clippy -D warnings`, `garde check` 0 violations across 192 files, `cargo deny check`, `cargo nextest`).
- [x] `.agents/README.md` and this issue file updated to `Closed`.
