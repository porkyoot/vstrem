# Issue 201 — Phase 2.1 : Primitives de Design Atomique & Peintre SDF `WGSL`

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.1
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `rust-best-practices`, `wcag-audit-patterns`, `garde-fou`

## Goal

Implémenter l'algèbre parsimonique de composants réutilisables à travers les 4 plans (`Fond`, `Mise en page`, `Forme`, `Peintre SDF`) sans coder aucune des 14 pages applicatives :

1. **Plan 1 — Fond (`locales/fr-FR.ftl`, `locales/en-US.ftl` & `vstrem-domain::i18n`)** :
   - Extension de `I18nKey` et complétion symétrique de `fr-FR.ftl` / `en-US.ftl` pour les contrôles atomiques, rôles ARIA et libellés du Design System (zéro multi-mots `ALL CAPS`, zéro `ON/OFF` dans les switches).
   - Test de parité stricte `fr-FR <-> en-US <-> I18nKey`.
2. **Plan 2 — Mise en page & Accessibilité (`crates/vstrem-ui-layout` avec `taffy` + `accesskit`)** :
   - Atomes (`height >= 56px`) : `DecoratorButton` (4 variantes M3), `IconButton`, `UnambiguousSwitch`, `ComparatorButton` (`≥`/`≤`), `RoundedMediaThumbnail`, `TelemetryBadge`.
   - `SliderMolecule` paramétrique unique : `VrStepperHorizontal` (`±`), `VrStepperVertical` (`±`), `DiscreteNotchedIcon` (3 à 6 crans icônes), `GhostThresholdComparator` (`ComparatorButton` + barre fantôme Cyan live + curseur seuil Magenta `±`), marqués *scroll-wheel first*.
   - `SegmentedGroupMolecule` paramétrique unique : `ExclusiveConnectedButtonGroup` (extrémités pill, joints internes `6px`) et `CustomSegmentedChip` (`Hairline`, `Dot`, `SplitCut`).
   - Molécules/Organismes autonomes : `ExpressionDetectEditTile`, `StagingCommitBar`, `StudioNavRail` (`88px`), `FloatingToolbar` (`64px`), `TonalInspectorCard` (`24px`), `LivePiPMonitorFrame` (`20px`), `OrbitalDirectionSphere`, `CielabRadialColorPicker`, `SpringSpeedCurveEditor`.
   - Descripteur `accesskit` par nœud + `proptest` sur `taffy` prouvant `>= 56x56` (`64px` pour `FloatingToolbar`) sans chevauchement.
3. **Plan 3 — Forme (`crates/vstrem-ui-theme`)** :
   - Résolveur pur projetant `vstrem-tokens` sur chaque état (`Resting`, `Hovered`, `VrFocused` halo Cyan `2px`, `Pressed` morphing `9999px -> 14px` via ressort, `Selected`, `Disabled`), hiérarchie tonale Dark/Light et axes `Recursive` (`ui_casual` vs `telemetry_mono`).
4. **Peintre Primitif & Shaders SDF `WGSL` (`crates/vstrem-adapters/src/ui_painter/`)** :
   - Intégration `egui` + `egui-wgpu` + `egui-winit` alignée sur `wgpu` (`cargo deny check` vert).
   - Peintre générique du `StyledTree` avec police variable `Recursive` et 4 shaders SDF `WGSL` : damier alpha (`#002b36`/`#04313d`), `CielabRadialColorPicker`, `OrbitalDirectionSphere`, `SpringSpeedCurveEditor`.

## Acceptance Criteria

- [x] `mise exec -- task check` (`fmt`, `lint`, `audit`, `test`) 100% vert sans waiver.
- [x] `cargo mutants --package vstrem-ui-layout --package vstrem-ui-theme` : **0 mutant survivant**.
- [x] Zéro page applicative (01..14) dans cette phase ; zéro `#hex` en Rust ; zéro texte humain en `.rs`.
