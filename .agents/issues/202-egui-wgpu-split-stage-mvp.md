# Issue 202 — Phase 2.2 : Thin `egui-wgpu` Split-Stage MVP Painter

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.2
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `wcag-audit-patterns`, `rust-best-practices`, `garde-fou`

## Goal

Wire a thin, stateless `egui-wgpu` painter inside `vstrem` that renders the pure 3-column Split-Stage MVP layout (`vstrem-ui-layout`) styled exclusively by `vstrem-ui-theme` and localized via Fluent (`locales/*.ftl`), composited live over the Stage 1 `wgpu` 3D VRM preview stage.

## Scope

- **Zero-Logic Painter**: `egui-wgpu` receives resolved geometry/widgets from `vstrem-ui-layout`, resolved CIELAB-derived colors/shapes from `vstrem-ui-theme`, and localized strings from Fluent; user interactions emit pure `DomainEvent`s directly into `vstrem-core::step`.
- **5 Consolidated MVP Views & Clean VR Orbiters** (matching `.agents/design-ref/stitch/index.html`):
  1. `Direct & Caméra`: PipeWire `DMA-BUF` toggle, quick expression/FX VR pads, container-query aspect-ratio framing guides (`16:9`, `9:16`, `1:1`, `4:3`), direct click-drag orbit, and Unified Bottom Camera Orbiter (5 presets + aspect ratios + `Persp/Ortho` + `- / FOV / +` + Recenter; zero duplicate `DMA-BUF` PiP or Inspector-echo bottom docks).
  2. `Avatar & Tracking`: `Modèles`, `Suivi & Rig`, and `Physique` sub-tabs (`±` stepper sliders for VR tremor comfort).
  3. `Visage & Expressions`: Emotion & wink preset group, live/threshold blendshape meters, auto-blink cadence & LookAt controls.
  4. `Ambiance`: `Lumière CIELAB` (`Key`/`Fill`/`Rim` + CPU screen-color sync) and `Vent Polaire` (2D Polar Wind Pad with `8dp` VR pointer hysteresis) sub-tabs.
  5. `Système & Logs`: 2×2 runtime metrics, Desktop (`48dp`) / VR Comfort (`64dp` + pointer stabilizer) toggle, Solarized Dark/Light/High-Contrast theme toggle, `fr-FR` / `en-US` language toggle, and full-stage 2D filterable `tracing` log console (with 3D Camera Orbiter automatically hidden).
- **Accessibility Bridge**: Forward `vstrem-ui-layout`'s `accesskit` tree updates and actions to the native Wayland/windowing host.

## Acceptance Criteria

- [ ] Strict 4-plane separation verified: zero `#hex` colors, zero raw business logic, zero hardcoded human strings in the painter.
- [ ] Both Desktop (`48dp`) and VR (`64dp` + pointer stabilizer) modes render cleanly with M3E shape morphing and WCAG 2.2 keyboard navigation.
- [ ] `mise exec -- task check` passes 100% green with zero warnings and zero waivers.
