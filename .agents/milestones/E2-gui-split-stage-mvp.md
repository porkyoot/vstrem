# Milestone E2 — Étape 2 : Interface Graphique MVP Split-Stage & VR (4 Plans)

- **Status**: `PLANNED`
- **Phases & Issues**:
  - **Phase 2.1**: [`201-ui-4planes-mvp-layout.md`](../issues/201-ui-4planes-mvp-layout.md)
  - **Phase 2.2**: [`202-egui-wgpu-split-stage-mvp.md`](../issues/202-egui-wgpu-split-stage-mvp.md)

## Objectives

Deliver the ergonomic Split-Stage graphical studio on top of the completed Stage 1 engine with strict 4-plane separation (`Fond` Fluent i18n / `Mise en page` `taffy` + `accesskit` / `Forme` `vstrem-tokens` + `vstrem-ui-theme` / `Peintre` `egui-wgpu`), distilling the Stitch reference into **5 consolidated MVP views** for Desktop (`48dp`) and VR (`64dp` + pointer stabilizer):

1. **Direct & Caméra**: `.vrm` loading, aspect-ratio framing guides, click-drag orbit/zoom, floating glassmorphic Camera Presets Dock.
2. **Avatar & Tracking**: VRM model selection, OSC tracking status, SpringBone physics toggles/tuning, gamepad/keyboard rig controls.
3. **Visage & Expressions**: Emotion presets & blendshapes, deterministic auto-blink, left/right winks, global facial settings.
4. **Ambiance**: Deduplicated 2D Polar Wind Pad + CIELAB dynamic lighting & CPU screen-color sync.
5. **Système & Logs**: Live FPS & PipeWire `DMA-BUF` status, VR (`64dp`)/Desktop (`48dp`) toggle, Theme & Fluent Locale switch, filterable live logs.

## Exit Criteria

- Zero human prose in `.rs` (`locales/fr-FR.ftl` & `locales/en-US.ftl` 100% key-symmetric, `GF062`).
- Zero colors or raw pixel literals in `vstrem-ui-layout`; zero `#hex` in Rust; automated WCAG 2.2 AA/AAA contrast proofs in `vstrem-ui-theme`.
- **100% `cargo-mutants` kill rate (0 survivors)** on `vstrem-ui-layout` and `vstrem-ui-theme`.
- Thin `egui-wgpu` painter contains zero business logic and passes `mise exec -- task check`.
