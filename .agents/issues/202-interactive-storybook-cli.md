# Issue 202 — Phase 2.2 : Storybook CLI Interactif (`vstrem storybook`) & X-Ray VR 56px

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.2
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `garde-fou`

## Goal

Fournir un binaire/sous-commande `vstrem storybook` (et `task storybook`) permettant d'inspecter, manipuler et auditer visuellement chaque Atome, Molécule et Organisme issu de l'Issue 201 sur des fixtures déterministes, avec mode **X-Ray VR 56px** (visualisation des boîtes `taffy`, halos `VrFocused`, états `Pressed`, et bascule instantanée Solarized Dark/Light et `fr-FR`/`en-US`).

## Acceptance Criteria

- [x] `vstrem storybook` / `task storybook` lance la galerie interactive complète des primitives.
- [x] Mode X-Ray VR affichant les bounding boxes `taffy` et vérifiant visuellement le minimum `56px`/`64px`.
- [x] `mise exec -- task storybook:verify`, `task storybook:snapshots`, `cargo mutants` (0 survivant sur `vstrem-ui-layout::storybook`) et `mise exec -- task check` verts.
