# Issue 205d3 — Phase 2.5-D3: Storybook Live Dynamic Interactions & M3E Springs

- **Milestone**: E2 — Interface Graphique Solarized M3E & Safe-Stream Staging
- **Status**: `DONE`
- **Owner**: Phase 2.5-D3
- **References**:
  - `.agents/adr/0001-observed-vs-derived-functional-core.md`
  - `.agents/adr/0005-atomic-design-strict-layout-and-wcag.md`
  - `.agents/adr/0006-realtime-loop-isolation-and-log-hygiene.md`
  - `.agents/adr/0007-algebraic-testing-and-honest-mutants.md`
  - `.agents/design-ref/DESIGN.md`
  - `.agents/design-ref/SITE.md`

## Scope & Technical Specifications

1. **Pure 1D M3E Spring Physics (`Spring1D` in `vstrem-domain`, re-exported by `vstrem-core::spring`)**:
   - Deterministic fixed-substep damped harmonic oscillator driven by `vstrem_tokens::SpringSpec` (`spatial_spring_fast`).
   - Provides `new`, `set_target`, `step(dt_s)`, `is_settled`, and `value` with zero `NaN`/`Inf` and convergence guarantees.

2. **Pure Playground State & Reducer (`StorybookPlaygroundState` & `reduce_storybook` in `vstrem-ui-layout::storybook`)**:
   - `InteractionMode::LiveInteractive` (default for `task storybook`) vs `InteractionMode::ForcedState(InteractionState)`.
   - Per-`WidgetId` `Spring1D` maps for press corner morphing (`corner_pill -> 14px`) and `UnambiguousSwitch` thumb animation (`16px -> 24px` + slide).
   - Preserves 100% stateless determinism for `--check-all` and `--export-png`.

3. **Full Catalog Live Interactions (`01 — Atoms`, `02 — Molecules`, `03 — Organisms`)**:
   - **Atoms**: `DecoratorButton` / `IconButton` hover (`VrFocused` halo) + press-hold spring morph + click log; `UnambiguousSwitch` spring toggle; `ThickScrollSliderTrack` drag + scroll-wheel; `ComparatorButton` `≥`/`≤` toggle; `RoundedMediaThumbnail` / `MaterialChip` / `AnchoredBadge` selection & badge counter.
   - **Molecules**: `VrStepperHorizontal` / `VrStepperVertical` drag + scroll + `[-]`/`[+]` (`±5%`); `DiscreteNotchedIcon` click/drag/scroll; `GhostThresholdComparator` toggleable live sine wave + Magenta cursor drag + `[-]`/`[+]` + `≥`/`≤` trigger highlight; `SegmentedGroup` active segment switch; `ExpressionDetectEditTile` edit target selection + live wave trigger; `StagingCommitBar` `Discard`/`Commit` + `"Simulate +1 edit"` trigger.
   - **Organisms**: `OrbitalDirectionSphere` (`Full` & `Mini 80x80`) 2D drag + scroll elevation; `CielabRadialColorPicker` (`Full` & `Compact 80x80`) `L*` ring drag/scroll + `a*b*` disc drag; `SpringSpeedCurveEditor` 2 Magenta handles drag recomputing `vstrem-core::spring_response`; `StudioNavRail` & `KittyCompatibleTuiLogTerminal` navigation, theme toggle, level filter chips, and regex search input.

4. **Event-Driven `winit` Loop (`ControlFlow::Wait`) & Telemetry Status Bar**:
   - `ControlFlow::Wait` at rest (0% CPU/GPU); continuous `request_redraw()` only while springs are unsettled or live wave is active.
   - Compact `Recursive Mono` telemetry status bar displaying `Last Event`, active spring count, theme, locale, and quick toggles (`Interactive/Forced`, `Live Wave`, `X-Ray`, `Dark/Light`, `FR/EN`).

## Verification Criteria

- [x] Unit tests & multi-tick `proptest` on `Spring1D` and `reduce_storybook`.
- [x] `cargo mutants` reports 0 surviving mutants on touched pure crates (`spring1d.rs`, `resolver.rs`, `playground_state.rs`, `playground_clicks.rs`, `playground_project.rs`, `playground_reduce.rs`).
- [x] `mise exec -- task storybook:verify` and headless PNG snapshot export remain deterministic and 100% green.
- [x] `mise exec -- task check` (`fmt`, `lint`, `audit`, `test`, `storybook:verify`) passes cleanly.
- [x] Storybook shortcuts and live interactions documented in `.agents/README.md`.
