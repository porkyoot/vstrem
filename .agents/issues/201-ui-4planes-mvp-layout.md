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
  - Pure `taffy`-backed 3-column Split-Stage layout (`NavRail` left -> Scrollable Contextual Inspector -> Permanent 3D Preview Stage + floating Camera Presets Dock).
  - Exactly **5 consolidated MVP views** in the left `NavRail`:
    1. `Direct & Caméra` (`.vrm` load, aspect-ratio framing, orbit/zoom, camera presets)
    2. `Avatar & Tracking` (VRM models, OSC tracking, SpringBones, gamepad/keyboard rig)
    3. `Visage & Expressions` (emotions, auto-blink, winks, global facial settings)
    4. `Ambiance` (2D Polar Wind Pad + CIELAB dynamic lighting & CPU screen color)
    5. `Système & Logs` (FPS, PipeWire status, VR/Theme/Language toggles, filterable logs)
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
