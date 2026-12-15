# Issue 104 — Phase 1.4 : Imperative Shell (`wgpu` VRM, Transparent PipeWire `DMA-BUF`, OSC/Rig & `--preview-window`)

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.4
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `rust-best-practices`, `rust-review`, `garde-fou`

## Goal

Deliver a working end-to-end VRM engine by implementing the Imperative Shell (`vstrem-adapters`, `vstrem`, `vstrem-camd`): load real `.vrm` models, render them with `wgpu` into a transparent PipeWire `DMA-BUF` stream, ingest live OSC/gamepad/CPU screen-color inputs, and provide a minimal raw `--preview-window` (zero complex menus) to visually verify the live avatar at the end of Stage 1.

## Scope

- **VRM 0.x / 1.0 Loader (`vstrem-adapters::vrm`)**: Pure JSON parser (`parse_ext.rs`, `schema.rs`, `schema_vrm0x.rs`, `bones.rs`) for `VRM` (0.x) and `VRMC_vrm` + `VRMC_springBone` (1.0), glTF 2.0 / GLB mesh/skeleton/morph loader (`loader.rs`), and synthetic valid VRM 1.0 GLB generator (`synth.rs`) for headless E2E tests.
- **`wgpu` VRM Renderer (`vstrem-adapters::renderer`)**: Pure humanoid pose solver (`pose.rs`), Verlet `SpringBone` solver driven by `vstrem-core` wind & gravity (`spring.rs`), morph weight resolver (`morph.rs`), GPU MToon cel-shader with GPU morph targets + LBS skinning + CIELAB->LinearSrgb lighting + premultiplied transparent `Rgba8UnormSrgb` output + instanced `StageFxSystem` particles (`shaders.rs`, `gpu.rs`, `gpu_pipelines.rs`, `gpu_mesh.rs`, `gpu_readback.rs`).
- **PipeWire Video Sink (`vstrem-adapters::pipewire_out`)**: Transparent premultiplied RGBA8 video output with `DMA-BUF` / memory-buffer fallback negotiation.
- **Real-Time Input Adapters (`vstrem-adapters::input`)**: Pure OSC/VMC + VRChat FT v2 + `/vstrem/*` decoder (`osc_vmc.rs`, **100% `cargo-mutants`**), async Tokio UDP listener (`osc_udp.rs`, default port `39539`), `gilrs` gamepad (`gamepad.rs`), anonymized `evdev` keyboard/mouse zones (`evdev_rig.rs`), and rate-limited 2–4 Hz CPU screen-color CIELAB sampler (`screen_color.rs`).
- **Daemon & Preview Window (`crates/vstrem`)**: `--avatar <path.vrm>`, `--preview-window` (minimal raw `winit` blit with click-drag orbit & scroll zoom), `--osc-port`, `--socket`, `--width`, `--height` wired into the full background IPC + OSC + peripheral + PipeWire runtime.
- **Webcam/Mock Tracker Daemon (`crates/vstrem-camd`)**: 6DoF head pose & blendshape VMC UDP bundle emitter (`127.0.0.1:39539`) with clean `--mock` fallback when no V4L2 device is attached.

## Acceptance Criteria

- [x] A real `.vrm` avatar (and synthetic VRM 1.0 GLB in CI) loads, breathes, blinks, reacts to wind/SpringBones, and responds live to `vstremctl`, OSC/VMC, and gamepad inputs.
- [x] Transparent PipeWire `DMA-BUF` / memory-fallback output and `--preview-window` render cleanly in premultiplied `Rgba8UnormSrgb`.
- [x] All I/O, GPU, and OS side effects remain strictly isolated inside `vstrem-adapters` and binary composition roots; zero pure-crate regressions.
- [x] `mise exec -- task check` passes 100% green (`fmt`, `clippy -D warnings`, `garde check` 0 violations across 144 files, `cargo deny`, `cargo nextest`).
- [x] Pure OSC/VMC decoder (`crates/vstrem-adapters/src/input/osc_vmc.rs`) achieves **100% `cargo-mutants` kill rate (0 missed mutants)**.
