# Issue 201 — Phase 2.1 : Pure 4-Plane MVP UI (`taffy` Split-Stage, `accesskit`, CIELAB Theme & Fluent i18n)

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.1
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `property-based-testing`

## Goal

Implement the 100% pure UI planes (`Fond`, `Mise en page`, `Forme`) for the **5 consolidated MVP views** defined in [`.agents/architecture.md`](../architecture.md), supporting both Desktop (`48dp`) and VR (`64dp` + pointer stabilizer) ergonomics with zero GPU/windowing coupling.

## Scope

- **Plane 1 — Fond (`locales/fr-FR.ftl`, `locales/en-US.ftl`)**:
  - Populate 100% key-symmetric Fluent dictionaries (`GF062`) covering all 5 MVP views, floating Camera Presets Dock, VR/Desktop density controls, and `accesskit` accessible labels/descriptions.
- **Plane 2 — Mise en page (`crates/vstrem-ui-layout`)**:
  - Pure `taffy`-backed 3-column Split-Stage layout matching `.agents/design-ref/stitch/index.html` (`104dp`/`112dp` zero-clipping left `NavRail` -> collapsible Contextual Inspector with `SubTabBar` -> Stage Workspace with **Clean VR Orbiters**: 1 Top Pipeline Status Pill + 1 Unified Bottom Camera Orbiter hidden on 2D `Système` logs; zero duplicate `DMA-BUF` PiP or Inspector-echo bottom docks).
  - **5 consolidated MVP views** in the left `NavRail` (plus `VR 64dp` quick-toggle footer):
    1. `Direct & Caméra` (PipeWire `DMA-BUF` toggle, quick emotion/FX pads, Stop FX/Recenter, aspect-ratio framing, Unified Camera Presets/FOV Orbiter)
    2. `Avatar & Tracking` (`Modèles`, `Suivi & Rig`, `Physique` sub-tabs)
    3. `Visage & Expressions` (emotions, left/right winks, threshold bars, deterministic auto-blink & LookAt)
    4. `Ambiance` (`Lumière CIELAB` & `Vent Polaire` 2D sub-tabs, deduplicated)
    5. `Système & Logs` (2×2 telemetry, VR/Theme/Language/Reduced-Motion toggles, full-stage 2D filterable log console)
  - Desktop (`48dp`) & VR (`64dp`) density token modes + pure VR pointer stabilizer (deadzone & smoothing filter) with zero raw pixel literals and zero colors.
  - Pure `accesskit::TreeUpdate` builder enforcing WCAG 2.2 AA/AAA roles, focus order, keyboard shortcuts, and live regions.
- **Plane 3 — Forme (`crates/vstrem-ui-theme`)**:
  - Pure CIELAB `L*a*b*` -> linear sRGB / `wgpu` color conversion from `vstrem-tokens`.
  - Solarized Dark, Solarized Light, and High-Contrast themes + M3E shape morphing (`16px` squircle at rest -> `9999px` pill active).
  - Automated WCAG 2.2 contrast ratio proofs (`>= 4.5:1` text, `>= 3.0:1` UI/focus).

## Acceptance Criteria

- [ ] Zero human prose in `.rs`; 100% key symmetry across `locales/fr-FR.ftl` and `locales/en-US.ftl` (`GF062`).
- [ ] Zero colors or raw pixel numbers in `vstrem-ui-layout`; zero `#hex` literals in Rust.
- [ ] `proptest` verifies `accesskit` tree acyclicity, valid focus targets, pointer stabilizer stability, and WCAG contrast invariants.
- [ ] `mise exec -- task check` green and **100% `cargo-mutants` kill rate (0 survivors)** on `vstrem-ui-layout` and `vstrem-ui-theme`.
