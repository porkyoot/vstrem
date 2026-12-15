# Issue 202 — Phase 2.2 : Thin `egui-wgpu` Split-Stage MVP Painter

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.2
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `wcag-audit-patterns`, `rust-best-practices`, `garde-fou`

## Goal

Wire a thin, stateless `egui-wgpu` painter inside `vstrem` that renders the pure 3-column Split-Stage MVP layout (`vstrem-ui-layout`) styled exclusively by `vstrem-ui-theme` and localized via Fluent (`locales/*.ftl`), composited live over the Stage 1 `wgpu` 3D VRM preview stage.

## Scope

- **Zero-Logic Painter**: `egui-wgpu` receives resolved geometry/widgets from `vstrem-ui-layout`, resolved CIELAB-derived colors/shapes from `vstrem-ui-theme`, and localized strings from Fluent; user interactions emit pure `DomainEvent`s directly into `vstrem-core::step`.
- **5 Consolidated MVP Views**:
  1. `Direct & Caméra`: VRM file picker, aspect-ratio framing overlay guides, direct click-drag orbit & scroll/slider zoom on the 3D stage, floating glassmorphic Camera Presets Dock.
  2. `Avatar & Tracking`: VRM model selector, OSC listening status/port controls, SpringBone physics toggles & stiffness/damping sliders, gamepad/keyboard rig status.
  3. `Visage & Expressions`: Emotion preset grid, blendshape sliders, auto-blink interval/toggle, left/right wink triggers.
  4. `Ambiance`: Interactive 2D Polar Wind Pad + CIELAB dynamic lighting & CPU screen-color sync controls.
  5. `Système & Logs`: Live FPS & PipeWire `DMA-BUF` status pill, Desktop (`48dp`) / VR (`64dp` + pointer stabilizer) mode toggle, Solarized Dark/Light/High-Contrast theme toggle, `fr-FR` / `en-US` language toggle, and embedded filterable `tracing` log viewer.
- **Accessibility Bridge**: Forward `vstrem-ui-layout`'s `accesskit` tree updates and actions to the native Wayland/windowing host.

## Acceptance Criteria

- [ ] Strict 4-plane separation verified: zero `#hex` colors, zero raw business logic, zero hardcoded human strings in the painter.
- [ ] Both Desktop (`48dp`) and VR (`64dp` + pointer stabilizer) modes render cleanly with M3E shape morphing and WCAG 2.2 keyboard navigation.
- [ ] `mise exec -- task check` passes 100% green with zero warnings and zero waivers.
