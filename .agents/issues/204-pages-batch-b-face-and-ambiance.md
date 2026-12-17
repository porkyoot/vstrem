# Issue 204 — Phase 2.4 : Pages Lot B — Visage & Ambiance (Écrans 06 à 11 en Sandbox)

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.4
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `garde-fou`

## Goal

Assembler les écrans déclaratifs 06 à 11 en sandbox :
- `screen-06-face-camera-thresholds`
- `screen-07-face-eyes-blink`
- `screen-08-face-transitions-spring`
- `screen-09-ambiance-wind`
- `screen-10-ambiance-cielab-lighting`
- `screen-11-ambiance-mtoon-shader`

## Acceptance Criteria

- [ ] Réutilisation intégrale de `SliderMolecule` (`GhostThresholdComparator`), `CielabRadialColorPicker`, `OrbitalDirectionSphere` et `SpringSpeedCurveEditor`.
- [ ] `mise exec -- task check` et `cargo mutants` 100% verts.
