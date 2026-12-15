# Issue 104 — Phase 1.4 : Imperative Shell (`wgpu` VRM, Transparent PipeWire `DMA-BUF`, OSC/Rig & `--preview-window`)

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.4
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `rust-best-practices`, `rust-review`, `garde-fou`

## Goal

Deliver a working end-to-end VRM engine by implementing the Imperative Shell (`vstrem-adapters`, `vstrem`, `vstrem-camd`): load real `.vrm` models, render them with `wgpu` into a transparent PipeWire `DMA-BUF` stream, ingest live OSC/gamepad/CPU screen-color inputs, and provide a minimal raw `--preview-window` (zero complex menus) to visually verify the live avatar at the end of Stage 1.

## Scope

- **VRM 0.x / 1.0 Loader (`vstrem-adapters`)**: Parse `.vrm` glTF files safely into `vstrem-domain` skeleton, blendshape, SpringBone, and material descriptors without panicking on malformed assets.
- **`wgpu` VRM Renderer (`vstrem-adapters`)**: Lightweight GPU pipeline driving linear bone skinning, morph-target blendshapes, MToon/PBR shading fed by CIELAB lighting, attached props, and Stage FX particles onto an alpha-transparent render target.
- **PipeWire `DMA-BUF` Output (`vstrem-adapters` & `bin: vstrem-camd`)**: Export transparent GPU frames via `DMA-BUF` into a PipeWire virtual camera stream consumable by OBS Studio and Wayland apps.
- **Minimal Raw `--preview-window` (`bin: vstrem`)**: Ultra-thin native window blitting the raw `wgpu` avatar texture with basic orbit/zoom verification and zero complex GUI chrome — proving the VRM pipeline visually before Stage 2.
- **Input & Telemetry Adapters (`vstrem-adapters`)**: Non-blocking OSC UDP listener (`rosc`), Unix IPC server, `gilrs` gamepad & `evdev` keyboard/mouse rig reader, and lightweight CPU dominant screen-color sampler feeding CIELAB `DomainEvent`s.

## Acceptance Criteria

- [ ] A real `.vrm` avatar loads, breathes, blinks, reacts to wind/SpringBones, and responds live to `vstremctl`, OSC, and gamepad inputs.
- [ ] Transparent PipeWire `DMA-BUF` output and `--preview-window` render cleanly at stable frame pacing.
- [ ] All I/O, GPU, and OS side effects remain strictly isolated inside `vstrem-adapters` and binary composition roots.
- [ ] `mise exec -- task check` passes 100% green with zero waivers.
