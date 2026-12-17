# Issue 202 — Phase 2.2 : `wgpu` SDF Painter, Dual-Viewport & Safe-Stream Live PiP

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.2
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `wcag-audit-patterns`, `rust-best-practices`, `garde-fou`

## Goal

Implement the thin, stateless GPU UI painter over `wgpu` consuming `vstrem-ui-layout`, `vstrem-ui-theme`, and Fluent `Fond` with single-pass rounded SDF `WGSL` shaders, rendering both the **Staged Sandbox Viewport** and the uninterrupted **Draggable Live Stream PiP Monitor** (`DMA-BUF` on-air texture).

## Scope

- **Zero-Logic Painter**: Consumes resolved geometry from `vstrem-ui-layout`, CIELAB-derived colors/shapes from `vstrem-ui-theme`, and localized strings from Fluent; emits pure `AppEvent` / `StagingAction` messages to `vstrem-core`.
- **Custom SDF `WGSL` Widgets**: Single-pass crisp 120Hz VR shaders for the Alpha Transparency Checkerboard, CIELAB Perceptual Radial Picker (`L*` ring + `a*b*` plane), Spring/Speed Curve Graph, and Ghost-Threshold Slider.
- **Dual-Viewport Compositing**:
  - `Live` view: direct on-air Free-Ratio VRM Crop Viewport (`21:9`..`9:16` notched slider + 4 floating HUD pods).
  - Staged views (`Avatar`, `Face`, `Ambiance`, `Props & FX`, `System`): sandbox preview + bottom-center `StagingCommitBar` + bottom-right draggable `LiveStreamPipMonitor` showing the live `DMA-BUF` stream.
- **Accessibility Bridge**: Forward `accesskit` tree updates and actions to the native Wayland host.

## Acceptance Criteria

- [ ] Strict 4-plane separation: zero `#hex` colors, zero business logic, zero hardcoded prose in the painter.
- [ ] Smooth `Recursive` variable font rendering (`MONO=0.0, CASL=1.0` UI vs `MONO=1.0, CASL=0.5` telemetry) and M3E spring shape morphing.
- [ ] `mise exec -- task check` passes 100% green with zero warnings and zero waivers.
