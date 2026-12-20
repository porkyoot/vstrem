# Issue 205b1 — Phase 2.5-B1 : Parité M3 Expressive des Fondations, Quarks & Atomes

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.5-B1
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `garde-fou`

## Goal

Corriger les écarts relevés dans `m3-parity-audit.md` et l'inspection visuelle sur les chapitres `00 — Foundations` et `01 — Atoms` du Storybook, sans toucher aux pages applicatives :
1. **Tokens Tonaux Solarized & Conformité WCAG (`vstrem-tokens` + `foundations.rs`)** : `on_tertiary = #fdf6e3` (`Base3`) pour `>= 4.5:1`, exposition de toute l'échelle tonale et des conteneurs d'accent dans `00 — Foundations`, et règle sémantique Cyan (`primary`/`primary_container`) pour les états sélectionnés/actifs.
2. **Quarks** : vraie distinction `Recursive Casual` vs `Recursive Mono` (`fonts.rs`), icônes SVG locales souveraines complètes dans `assets/icons/rounded/` + planche `atoms/material-icons` sans troncature ni styles hors-charte, portage fidèle des 35 formes M3 Expressive (`RoundedPolygon` / triangulation concave sans pincement + courbes lisses).
3. **Parité M3 Expressive des Atomes** : largeur intrinsèque `hug-content`, `VR Focus Halo` concentrique non rogné, matrices complètes pour `M3ExpressiveDecoratorButton`, `M3IconButton` & `ComparatorOperatorButton`, `UnambiguousSwitch`, `ThickScrollSliderTrack`, `RoundedMediaThumbnail`, `StatusTelemetryBadge`, `NavRailItemAtom` & `FilterChipAtom`.

## Acceptance Criteria

- [x] `on_tertiary` (`#fdf6e3` / `Base3`) validé `>= 4.5:1` dans `vstrem-tokens` (`WCAG_AA_TEXT_MIN`), échelle tonale complète dans `00 — Foundations`, états actifs/sélectionnés en `primary` / `primary_container`.
- [x] `Recursive Casual` vs `Recursive Mono` visuellement distincts dans les PNG (`fonts.rs`), SVG `rounded` complets dans `assets/icons/rounded/`, planche `atoms/material-icons` propre (`line_height >= 1.35`, zéro troncature).
- [x] 35 formes M3 Expressive sans pincement ni facettes (`shape_crop` / `m3_shapes`).
- [x] Tous les atomes alignés sur `m3-parity-audit.md`, `DESIGN.md` et `.agents/design-ref/m3-expressive/screenshots/` avec `hug-content`.
- [x] Inspection visuelle PNG (`Dark`/`Light`, `fr-FR`/`en-US`), `task storybook:verify`, `task check`, et `cargo mutants` (0 survivant sur crates purs modifiés).
- [x] `.agents/README.md` mis à jour et issue clôturée `DONE`.
