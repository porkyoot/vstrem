# Issue 205c — Phase 2.5-C : Coque Plein Écran à Calques Z, Verrous `ast-grep` & Parité des 14 Écrans

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.5-C
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `ast-grep`, `garde-fou`, `wcag-audit-patterns`

## Goal

Assembler les organismes validés en `2.5-B1..B3` dans une coque spatiale plein écran `1600x1000` (responsive) à calques Z absolus dans `vstrem-ui-layout`, verrouiller la hiérarchie Atomic Design par les types Rust et des règles `ast-grep` exécutées dans `task lint`, puis aligner et vérifier visuellement les 14 vues de `SITE.md` (`screen-01` à `screen-14`) avant la Phase `2.6`.

## Scope

1. **Coque Plein Écran à Calques Z (`vstrem-ui-layout` & `ui_painter`)** :
   - `ZLayer` (`StageBackground`, `Chrome`) & `OverlayAnchor` (`FullBleedZ0`, `TopLeft`, `TopRight`, `RightCenter`, `BottomCenter`, `BottomCenterWithPip`, `BottomRight`) dans `z_layer.rs` et `taffy_overlay.rs`.
   - `MainWorkspace` (`Position::Relative`, `flex_grow: 1.0`, `height: 100%`) dans `templates/workspace.rs` et `templates/shell.rs` :
     - **Calque Z0 (`FullBleedZ0`, `Position::Absolute, inset: 0`)** : `StageViewportSlot` plein cadre (`1168x992` sur `Live`, `1058x992` sur Config à `1600x1000`) ou `KittyCompatibleTuiLogTerminal` plein cadre sur `screen-14`.
     - **Calque Z1 (`Position::Absolute`, marges `24px`)** : `Top-Left` (Environment Pod sur `Live` / `ExclusiveConnectedButtonGroup` sur Config), `Top-Right` (Telemetry Chip / filtres), `Right-Center` (barre verticale Caméra / direction), `Bottom-Center` (Notched Ratio Toolbar / pilules de test / `StagingCommitBar`), `Bottom-Right` (`LivePiPMonitorFrame` sur `02..14`).
   - Peinture `Z0 -> Z1` en 2 passes dans `painter.rs` (suppression de `egui::CentralPanel`), correction du damier alpha plein écran dans `stage_viewport_painter.rs`, visiteurs `LayoutNode::Box` restaurés dans `cielab_geom.rs` et `box_painter.rs`, et largeur adaptative des pilules de valeurs dans `telemetry_badge.rs`.
2. **Garde-Fous Matériels Atomic Design (Types + Règles `ast-grep` dans `task lint`)** :
   - `ast-grep = "0.51.4"` verrouillé dans `mise.toml`, `sgconfig.yml`, 4 règles dans `.ast-grep/rules/` et 4 suites de tests dans `.ast-grep/tests/` exécutées par `task lint` (`atomic-atoms-no-upward-import`, `atomic-pages-no-taffy-or-raw-layout`, `atomic-pages-no-bare-atoms`, `painter-no-egui-layout-panels`).
3. **Alignement et Vérification Visuelle des 14 Vues (`screen-01` à `screen-14`)** :
   - `pages/*.rs` recomposés exclusivement à partir de `templates/` (`build_shell_layout`, `build_staged_screen`, `tonal_module_card`, `grid_2x2`, `floating_pod_col`) et Molécules/Organismes.
   - Parité `fr-FR` / `en-US` et thèmes `Solarized Dark` / `Solarized Light` vérifiés visuellement sur les exports PNG `1600x1000` (zéro tofu, zéro troncature, zéro collision, zéro débordement).

## Acceptance Criteria

- [x] Coque plein écran Z0/Z1 implémentée dans `vstrem-ui-layout` et peinte fidèlement par `ui_painter` (`painter.rs`, `stage_viewport_painter.rs`, `telemetry_badge.rs`).
- [x] Règles `ast-grep` Atomic Design & `ui_painter` actives, testées (`4/4` PASS) et intégrées à `task lint` (`0` violation).
- [x] Les 14 vues (`screen-01`..`screen-14`) recomposées avec grilles `2x2`, cartes modulaires et parité `fr-FR` / `en-US`.
- [x] `task storybook:verify` à **0 violation** (`25 stories x 4 presets x Dark/Light x FR/EN`, `400/400` matrix checks PASS sur `1600x1000` et `1440x900`).
- [x] Inspection visuelle PNG (`1600x1000`) validée sur les 14 écrans (Dark/FR + échantillons Light/EN) selon `.agents/guides/visual-ui-inspection.md`.
- [x] `task check` (`fmt`, `taplo fmt`, `clippy -D warnings`, `ast-grep`, `garde check` `480/480` 0 violation, `cargo deny`, `cargo nextest` `522/522` PASS) vert.
- [x] `cargo mutants` sur les modules purs modifiés (`z_layer`, `taffy_overlay`, `taffy_box`, `taffy_solve`, `taffy_specs_molecules`, `layout_box`, `xray`, `templates/*`, `pages/*`) : **0 mutant survivant (100% kill rate)**.
- [x] Issue `205c` clôturée et `.agents/README.md` mis à jour avant Phase `2.6`.
