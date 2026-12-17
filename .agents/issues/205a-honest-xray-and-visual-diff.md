# Issue 205a — Phase 2.5-A : Honest X-Ray & Visual Diff Tooling (Stitch vs `wgpu`)

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.5-A
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `garde-fou`

## Goal

Construire l'outillage de vérité visuelle (Playwright Stitch vs Export PNG `wgpu`) économe en tokens et durcir l'auditeur géométrique `LayoutAudit` dans `vstrem-ui-layout` pour rendre les défauts de mise en page actuels mathématiquement impossibles à dissimuler (`err=0` ne doit plus être un faux positif).

> **Portée stricte** : ne pas réécrire les pages dans cette phase ; construire l'instrument de mesure qui prouve objectivement les erreurs.

## Acceptance Criteria

- [x] Export PNG headless `1600x1000` & `<id>.landmarks.json` dans `vstrem storybook --export-png <id|all> --out-dir target/visual-diff/vstrem --size 1600x1000 --dump-landmarks`.
- [x] Micro-projet Playwright isolé dans `tools/visual-diff/` rendant les 3 planches Stitch + 14 écrans en `1600x1000` dans `target/visual-diff/stitch/<id>.png` + landmarks DOM JSON (`17/17` rendus en cache).
- [x] Comparateur basse-consommation de tokens (`task visual:stitch`, `task visual:vstrem`, `task visual:compare SCREEN=<id>`) produisant un diff texte `< 35` lignes et une bandelette comparative `1280x400` dans `target/visual-diff/compare/<id>.png`.
- [x] Durcissement TDD + `100% cargo-mutants` de l'auditeur géométrique (`vstrem-ui-layout`) avec les 5 règles structurelles strictes :
  - `WindowBoundsOverflow`
  - `TextTruncationViolation`
  - `ShellOccupationViolation`
  - `OrphanControlViolation`
  - `InspectorWidthWasteViolation`
- [x] Rapport d'audit initial (`vrm_live_studio_desktop_vr` / `screen-01-live-studio`) consigné ci-dessous.
- [x] Audit de parité Material Design 3 Expressive (`https://m3.material.io/components`, 36 composants scrapés dans `.agents/design-ref/m3-components/m3-parity-audit.md`).
- [x] `mise exec -- task check` vert et `0` mutants survivants sur les modules d'audit purs.

## Rapport d'Audit Initial (`vrm_live_studio_desktop_vr`)

Exécution de `mise exec -- task visual:stitch`, `mise exec -- task visual:vstrem` et `mise exec -- task visual:compare SCREEN=vrm_live_studio_desktop_vr` :

```text
=== VISUAL DIFF: vrm_live_studio_desktop_vr (1600x1000) ===
Region            | Stitch Reference        | Vstrem Render           | Proportion Delta
------------------+-------------------------+-------------------------+---------------------------
nav_rail          | 88x992 @(16,16)         | 88x336 @(9,9)           | dw=+0px (100%), dh=-656px (34%)
inspector         | 320x992 @(120,16)       | 320x744 @(111,9)        | dw=+0px (100%), dh=-248px (75%)
stage_viewport    | 1128x992 @(456,16)      | 364x224 @(449,14)       | dw=-764px (32%), dh=-768px (23%)
hud_0             | 343x110 @(473,33)       | MISSING                 | n/a
hud_1             | 436x48 @(1131,33)       | MISSING                 | n/a
hud_2             | 520x66 @(760,925)       | MISSING                 | n/a
hud_camera_toolba | MISSING                 | 214x401 @(1484,261)     | n/a
hud_env_pod       | MISSING                 | 703x401 @(459,261)      | n/a
hud_telemetry_chi | MISSING                 | 294x56 @(1176,261)      | n/a
------------------+-------------------------+-------------------------+---------------------------
STRICT AUDIT: total=17 | bounds=3 | trunc=3 | shell=3 | orphan=8 | waste=0 | hit56=0 | coll=0
Strip (1280x400): target/visual-diff/compare/vrm_live_studio_desktop_vr.png
```

### Preuve objective du faux positif précédent

Alors que l'ancien X-Ray affichait `hit56=0 | coll=0` (vert), l'auditeur strict `audit_layout_strict` prouve **17 violations structurelles** sur `screen-01-live-studio` (`1600x1000`) :
- **`shell=3`** : `nav_rail` (`88x336` au lieu de `>= 950px`), `stage_viewport` (`364x224` au lieu de `>= 960x900px`).
- **`bounds=3`** : `hud_camera_toolbar` et ses contrôles dépassent `x=1600px` (`x=1484, w=214 -> 1698px`).
- **`trunc=3`** : 3 segments de la puce télémétrie tronquent leur texte français.
- **`orphan=8`** : 4 `UnambiguousSwitch` sans label externe visible + 2 `SliderMolecule` (zoom vertical + barre de ratio) sans label visible ni sous-boîtes anatomiques (piste + steppers / crans).
