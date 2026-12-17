# Issue 200 — Phase 2.0 : Design Constitution, CIELAB/M3E SSOT & Safe-Stream Staging Core

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.0
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `property-based-testing`, `garde-fou`

## Goal

Establish the constitutional design & architecture alignment for Stage 2 (`DESIGN.md` > `SITE.md` > `tokens/*.toml` > Stitch reference), align the `tokens/` + `vstrem-tokens` Single Source of Truth with Solarized CIELAB tonal elevation and M3 Expressive dimensions/typography/springs, and implement the generic **Safe-Stream Staging** (`BroadcastStore<Config>`) + 2-level navigation (6 destinations / 14 views) and missing pure domain primitives in `vstrem-domain` and `vstrem-core`.

## Scope

1. **Governance & Anti-Overfit Stitch Law (`.agents/`)**:
   - Inscribe the strict truth hierarchy (`DESIGN.md` > `SITE.md` > `tokens/*.toml` > Stitch HTML) and the **Principle of Parsimony (Occam's Razor)** into `.agents/architecture.md` and `.agents/skills/vstrem-4planes/SKILL.md`.
   - Restructure Stage 2 (`E2`) roadmap and issues into `200`, `201`, `202`, `203`.
2. **SSOT Alignment (`tokens/` + `crates/vstrem-tokens`)**:
   - `tokens/palette.cielab.toml`: complete Solarized Dark & Light CIELAB tonal surface hierarchy (no drop shadows: `surface`, `surface_dim`, `surface_alpha_checker_a`/`b`, `surface_container_lowest`..`highest`), M3 semantic triad (`primary` Cyan, `secondary` Green, `tertiary` Magenta + containers), diagnostics (`warning`, `orange_alert`, `error`, `violet_aux`), and 3D gizmo axes (`gizmo_x` Red, `gizmo_y` Green, `gizmo_z` Blue).
   - `tokens/m3e.dimensions.toml`: `8px` grid (`friend_tight = 8`, `friend_group = 16`, `section_gap = 24`, `split_chip_gap = 3`), VR hit targets (`vr_min_hit_target = 56`, `floating_toolbar_height = 64`, `nav_rail_width = 88`, `inspector_width_compact = 320`, `inspector_width_standard = 430`), radii (`0`, `6`, `14`, `18`, `20`, `24`, `9999`), single variable font `Recursive` (`ui_casual`, `telemetry_mono`, 5 scales), and expressive springs (`spatial_spring_fast`, `spatial_spring_default`, `effects_spring_critically_damped`).
   - Automated WCAG 2.2 AA contrast validation on both Solarized Dark and Light themes.
3. **Unified 2-Level Navigation & Pure Domain (`crates/vstrem-domain`)**:
   - `NavDestination` (`Live`, `Avatar`, `Face`, `Ambiance`, `PropsFx`, `System`) + typed sub-views covering all 14 logical screens without duplication.
   - Global persistent shell state (`RailShellState`: `virtual_camera_enabled`, `inspector_collapsed`, `theme_mode`, `pip_anchor_corner`).
   - Factorized pure domain types from `SITE.md`: `SphericalDirection { azimuth_rad, elevation_rad }`, `ThresholdComparator` (`GreaterOrEqual` / `LessOrEqual`) + `GhostThreshold`, `SpringBoneGroup`, `SymmetricBoneOffset`, `MToonShaderParams`, and `ParticleFxPreset` (3-module synthesizer config).
4. **Generic Safe-Stream Staging (`crates/vstrem-core`)**:
   - Generic `BroadcastStore<Config>` separating `live: Config` (on-air PipeWire `DMA-BUF` + Live PiP) from `staged: Config` (sandbox edits).
   - Direct mutations in `Live` view update `live` and sync `staged`; sandbox edits in all other views mutate only `staged`.
   - Pure `staged_diff_count(&self) -> usize` (drives `StagingCommitBar` visibility) and atomic transitions `StagingAction::DiscardDraft` / `StagingAction::CommitToLive` emitting deterministic `AppEffect`s.

## Acceptance Criteria

- [x] `mise exec -- task check` (`fmt`, `lint`, `audit`, `test`) 100% green with zero waivers.
- [x] `cargo mutants --package vstrem-tokens --package vstrem-domain --package vstrem-core` achieves **100% kill rate (0 surviving mutants)**.
- [x] Zero `#hex` literals in Rust, zero human prose in `.rs`, zero `unwrap`/`expect`/`panic`/`todo`.
