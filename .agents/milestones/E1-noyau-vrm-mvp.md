# Milestone E1 — Étape 1 : Le Noyau & Backend Headless Complet (MVP VRM)

- **Status**: `Completed`
- **Phases & Issues**:
  - **Phase 1.1**: [`101-tokens-and-vrm-domain.md`](../issues/101-tokens-and-vrm-domain.md) *(DONE)*
  - **Phase 1.2**: [`102-pure-core-engine.md`](../issues/102-pure-core-engine.md) *(DONE)*
  - **Phase 1.3**: [`103-ipc-cli-tui-mcp.md`](../issues/103-ipc-cli-tui-mcp.md) *(DONE)*
  - **Phase 1.4**: [`104-wgpu-vrm-pipewire-osc.md`](../issues/104-wgpu-vrm-pipewire-osc.md) *(DONE)*
- **Live VRM Quickstart**: [`live-vrm-quickstart.md`](../live-vrm-quickstart.md)

## Objectives

Deliver 100% of the mathematical, domain, simulation, control, observability, and GPU/PipeWire runtime needed to load and animate a real `.vrm` avatar end-to-end before writing any complex GUI:

1. **Tokens SSOT & VRM Domain (1.1)**: Complete `tokens/*.toml` (CIELAB Solarized Dark/Light + M3E Desktop `48dp` / VR `64dp` dimensions) and pure `vstrem-domain` types (VRM skeleton/blendshape/spring descriptors, `AvatarState`, `CameraState`, `DomainEvent`, `Effect`, `I18nKey`, bounded newtypes).
2. **100% Pure Functional Core (1.2)**: Haskell-style `vstrem-core::reduce(state, event) -> (state, SmallVec<[AppEffect; 8]>)` implementing all 7 avatar subsystems (Pose/Respiration/Camera, Expressions/Auto-Blink/Winks, Wind/SpringBones, CIELAB Lighting + screen-color sync, Attached Props, Autonomous Stage FX Alerts, Peripheral Rig).
3. **Headless Control & Solarized TUI (1.3)**: `vstrem-ipc` (OSC `rosc`, Unix socket framing, `rmcp` MCP schemas), `vstremctl` CLI + `vstremctl mcp` stdio server, and interactive Solarized `ratatui` + `tui-logger` cockpit.
4. **Imperative Shell & Visual Verification (1.4)**: VRM 0.x/1.0 glTF loader, `wgpu` VRM renderer (GPU morph targets, LBS skinning, Verlet SpringBones, MToon CIELAB lighting, Stage FX particles), transparent PipeWire `DMA-BUF` / memory-fallback output, OSC/VMC UDP + `gilrs`/`evdev` + CPU screen-color sampler, `vstrem-camd` tracker daemon, and minimal raw `--preview-window`.

## Exit Criteria

- [x] Real `.vrm` model (and synthetic VRM 1.0 GLB in automated headless `wgpu` tests) loads, animates, and renders transparently over PipeWire and in `--preview-window`.
- [x] Avatar is controllable live via `vstremctl` CLI, `vstremctl mcp`, OSC/VMC UDP (`:39539`), `vstrem-camd`, gamepad/keyboard, and TUI cockpit.
- [x] **100% `cargo-mutants` kill rate (0 survivors)** on `vstrem-tokens`, `vstrem-domain`, `vstrem-core`, `vstrem-ipc` pure codecs, TUI pure state reducer, and `vstrem-adapters::input::osc_vmc`.
- [x] `mise exec -- task check` 100% green with zero waivers.
