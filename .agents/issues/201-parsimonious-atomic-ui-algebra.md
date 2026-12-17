# Issue 201 — Phase 2.1 : Parsimonious Atomic UI Algebra (`vstrem-ui-layout`, `vstrem-ui-theme`, Fluent i18n)

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.1
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `property-based-testing`

## Goal

Build the 100% pure UI planes (`Fond`, `Mise en page`, `Forme`) strictly obeying the **Principle of Parsimony (Occam's Razor)** and the **Anti-Overfit Stitch Law**: a minimal, finite algebraic set of parametric Quarks, Atoms, Molecules, and Organisms that declaratively compose all 6 destinations / 14 screens defined in `SITE.md` without ad-hoc geometry or per-screen rendering logic.

## Scope

- **Plane 1 — Fond (`locales/fr-FR.ftl`, `locales/en-US.ftl`)**:
  - 100% key-symmetric Fluent dictionaries (`GF062`) covering all 6 destinations, 14 views, Safe-Stream Staging Commit Bar, Live PiP badge, and `accesskit` accessible names/descriptions.
- **Plane 2 — Mise en page (`crates/vstrem-ui-layout`)**:
  - Pure declarative algebraic UI tree (`taffy` + `accesskit` WCAG 2.2 AA/AAA) assembled from parametric Atoms (`DecoratorButton`, `IconButton`, `Switch`, `ThickSlider`, `ComparatorButton`, `MediaThumbnail`, `TelemetryBadge`), Molecules (`VrStepperSlider`, `NotchedIconSlider`, `GhostThresholdSlider`, `ConnectedButtonGroup`, `SegmentedChip`, `ExpressionDetectEditTile`, `StagingCommitBar`), and Organisms (`StudioNavRail`, `FloatingToolbar`, `SupportingInspector`, `CropViewport`, `LivePipMonitor`, `OrbitalDirectionSphere`, `CielabRadialPicker`, `SpringCurveEditor`, `ParticleSynthesizer`, `KittyTuiTerminal`).
  - Zero colors, zero raw pixel literals, `56px` VR minimum hit target enforced via `vstrem-tokens`.
- **Plane 3 — Forme (`crates/vstrem-ui-theme`)**:
  - Pure CIELAB `L*a*b*` -> linear sRGB / `wgpu` resolver for Solarized Dark and Solarized Light, tonal surface layering (zero drop shadows), M3E shape morphing (`9999px` pill -> `14px` squircle), and `Recursive` variable font axis mapping (`ui_casual` vs `telemetry_mono`).

## Acceptance Criteria

- [ ] Every screen in `SITE.md` (14 views) is a pure declarative composition over the finite Atomic catalog.
- [ ] Zero human prose in `.rs`; 100% key symmetry across `locales/fr-FR.ftl` and `locales/en-US.ftl`.
- [ ] `mise exec -- task check` green and **100% `cargo-mutants` kill rate (0 survivors)** on `vstrem-ui-layout` and `vstrem-ui-theme`.
