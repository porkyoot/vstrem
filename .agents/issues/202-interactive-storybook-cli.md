# Issue 202 — Phase 2.2 : Storybook CLI Interactif (`vstrem storybook`) & X-Ray VR 56px

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.2
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `garde-fou`

## Goal

Fournir un binaire/sous-commande `vstrem storybook` (et `task storybook`) permettant d'inspecter, manipuler et auditer visuellement chaque Atome, Molécule et Organisme issu de l'Issue 201 sur des fixtures déterministes, avec mode **X-Ray VR 56px** (visualisation des boîtes `taffy`, halos `VrFocused`, états `Pressed`, et bascule instantanée Solarized Dark/Light et `fr-FR`/`en-US`).

## Acceptance Criteria

- [ ] `vstrem storybook` / `task storybook` lance la galerie interactive complète des primitives.
- [ ] Mode X-Ray VR affichant les bounding boxes `taffy` et vérifiant visuellement le minimum `56px`/`64px`.
- [ ] `mise exec -- task check` vert.
