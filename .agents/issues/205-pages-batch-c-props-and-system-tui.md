# Issue 205 — Phase 2.5 : Pages Lot C — Props & FX + Système TUI Kitty (Écrans 12 à 14)

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.5
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `garde-fou`

## Goal

Assembler les écrans 12 à 14 en sandbox :
- `screen-12-props-anchors`
- `screen-13-particle-fx-creator`
- `screen-14-system-telemetry-tui` (Zéro viewport 3D, Terminal Kitty TUI plein écran en parité 1:1 avec `--tui` sur `Base03` + `Recursive Mono`)

## Acceptance Criteria

- [x] Parité ANSI/Unicode 1:1 entre `vstrem --tui` et l'organisme Terminal Kitty de `screen-14`.
- [x] `mise exec -- task check` et `cargo mutants` 100% verts.
