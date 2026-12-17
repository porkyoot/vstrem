# Issue 203 — Phase 2.3 : Coque Globale & Pages Lot A (Écrans 01 à 05 en Sandbox)

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.3
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `garde-fou`

## Goal

Assembler la coque globale persistante (`StudioNavRail`, `CollapsibleSupportingInspector`, `StagingCommitBar`, `LivePiPMonitorFrame`) et les 5 premiers écrans déclaratifs en sandbox sur `BroadcastStore<AppState>` :
- `screen-01-live-studio`
- `screen-02-avatar-library`
- `screen-03-avatar-osc-kalman`
- `screen-04-avatar-bone-offsets`
- `screen-05-avatar-spring-bones`

## Acceptance Criteria

- [x] Composition 100% déclarative via les primitives de `vstrem-ui-layout` (zéro géométrie ad-hoc).
- [x] `mise exec -- task check` et `cargo mutants` sur les nouveaux modules purs à 100%.
