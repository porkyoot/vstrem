# Milestone E1 — Étape 1 : Le Noyau & Backend Headless Complet (MVP VRM)

- **Status**: `OPEN`
- **Phases & Issues**:
  - **Phase 1.1**: [`101-tokens-and-vrm-domain.md`](../issues/101-tokens-and-vrm-domain.md) *(DONE)*
  - **Phase 1.2**: [`102-pure-core-engine.md`](../issues/102-pure-core-engine.md) *(DONE)*
  - **Phase 1.3**: [`103-ipc-cli-tui-mcp.md`](../issues/103-ipc-cli-tui-mcp.md)
  - **Phase 1.4**: [`104-wgpu-vrm-pipewire-osc.md`](../issues/104-wgpu-vrm-pipewire-osc.md)

## Objectives

Deliver 100% of the mathematical, domain, simulation, control, observability, and GPU/PipeWire runtime needed to load and animate a real `.vrm` avatar end-to-end before writing any complex GUI:

1. **Tokens SSOT & VRM Domain (1.1)**: Complete `tokens/*.toml` (CIELAB Solarized Dark/Light + M3E Desktop `48dp` / VR `64dp` dimensions) and pure `vstrem-domain` types (VRM skeleton/blendshape/spring descriptors, `AvatarState`, `CameraState`, `DomainEvent`, `Effect`, `I18nKey`, bounded newtypes).
2. **100% Pure Functional Core (1.2)**: Haskell-style `vstrem-core::step(state, event) -> (state, SmallVec<[Effect; 8]>)` implementing all 7 avatar subsystems (Pose/Respiration/Camera, Expressions/Auto-Blink/Winks, Wind/SpringBones, CIELAB Lighting + screen-color sync, Attached Props, Autonomous Stage FX Alerts, Peripheral Rig).
3. **Headless Control & Solarized TUI (1.3)**: `vstrem-ipc` (OSC `rosc`, Unix socket framing, `rmcp` MCP schemas), `vstremctl` CLI + `vstremctl mcp` stdio server, and interactive Solarized `ratatui` + `tui-logger` cockpit.
4. **Imperative Shell & Visual Verification (1.4)**: VRM 0.x/1.0 glTF loader, `wgpu` VRM renderer, transparent PipeWire `DMA-BUF` virtual camera output (`vstrem-camd` / adapter), OSC UDP + `gilrs`/`evdev` + CPU screen-color sampler, and a minimal raw `--preview-window` (zero complex menus) to visually verify the live avatar at the end of Stage 1.

## Exit Criteria

- Real `.vrm` model loads, animates, and renders transparently over PipeWire `DMA-BUF` and in `--preview-window`.
- Avatar is controllable live via `vstremctl` CLI, `vstremctl mcp`, OSC UDP, gamepad/keyboard, and TUI cockpit.
- **100% `cargo-mutants` kill rate (0 survivors)** on `vstrem-tokens`, `vstrem-domain`, `vstrem-core`, `vstrem-ipc` pure codecs, and TUI pure state reducer.
- `mise exec -- task check` 100% green with zero waivers.
