# Issue 205b2 — Phase 2.5-B2 : Composition des molécules M3 Expressive

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.5-B2
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `garde-fou`, `wcag-audit-patterns`

## Goal

Remplacer les molécules Storybook creuses par des compositions d’atomes M3 Expressive validés en 2.5-B1, sans libellé peint dans les pistes, avec mesures adaptées au texte, coutures cohérentes et signaux accessibles.

## Scope

1. Composer les quatre variantes de `SliderMolecule` avec piste active, poignée découpée, steppers, valeurs et crans SVG ; préserver l’interaction molette en premier.
2. Rendre les coins indépendants (NW/NE/SE/SW), les coutures connectées et les trois styles de `CustomSegmentedChip` conformément au chapitre 02.
3. Aligner `LabeledSwitchRow`, les quatre états orthogonaux des tuiles d’expression et la barre de staging content-hug sur les tokens et Fluent.
4. Exposer les états composites dans le Storybook, garder les modules courts et mettre à jour cette issue ainsi que le tableau de bord.

## Acceptance Criteria

- [x] Aucune piste ne contient de label textuel ; les quatre variantes ont leur géométrie et valeur propres, et répondent à la molette.
- [x] Groupes et chips ont des rayons asymétriques indépendants, une couture stable et des icônes métier conservées.
- [x] Switches à label externe, grille de tuiles 2×2 orthogonale et barre de staging sans troncature en `fr-FR`/`en-US`.
- [x] `i18n_parity.rs` (PASS), snapshots `02 — Molecules` Dark/Light + FR/EN inspectés visuellement, `task storybook:verify` (400/400 PASS), `task fmt` (PASS), `cargo clippy --workspace --all-targets --all-features -- -D warnings` (PASS), `task audit` (PASS), `task test` (PASS), `garde check` (0 violation sur tous les fichiers `205b2` ; violations pré-existantes hors périmètre `205b2` restant à traiter séparément), et `cargo mutants` sur `taffy_specs_molecules.rs` + `catalog_molecules_staging.rs` (57 testés, 52 tués, 5 non viables, 0 survivant).
- [x] `.agents/README.md` et cette issue reflètent les résultats vérifiés ; aucun résultat non exécuté n’est déclaré réussi.
