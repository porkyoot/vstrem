# Issue 205b3 — Phase 2.5-B3 : Organismes, Shaders WGSL & Kitty TUI (`03 — Organisms`)

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.5-B3
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `garde-fou`, `wcag-audit-patterns`

## Goal

Mettre tous les organismes du Storybook (`03 — Organisms`) au niveau de qualité de `DESIGN.md` et `m3-parity-audit.md` en remplaçant les rendus mathématiques erronés (croix plate 2D, roue HSV saturée hors gamut, courbe ressort inversée) et en finalisant `StudioNavRail`, `FloatingToolbar`, `LiveStreamPiPMonitor`, `CollapsibleSupportingInspector`, `StageViewport` et `KittyCompatibleTuiLogTerminal`.

## Scope

1. **`StudioNavRail`** (`nav_rail_painter.rs`) :
   - Hauteur pleine (`>= 780px` dans Storybook, `100%` en application), largeur `88px`, fond `Base02 #073642`.
   - Haut : Toggle maître *Virtual Camera* (`56x56`, Vert `#859900` actif) + `M3IconButton` de repli/dépli de l'inspecteur (`8px` gap).
   - Centre : 6 destinations (`>= 68px` par cellule, `gap: 10px`), pilule active `56x32px` en Primary Cyan tonal `#0f4c4a` (icône `#2aa198` `fill1`), label `Recursive Casual` à `4px` en dessous sans collision, badges ancrés coin haut-droit avec contour `2px` `#073642`.
   - Bas : `M3IconButton` circulaire Solarized Dark <-> Light.
2. **`OrbitalDirectionSphere`** (`wgsl/sdf_sphere.wgsl` + `sdf_callback.rs`) :
   - Vraie sphère trackball 3D SDF : normale `N = (x, y, sqrt(1 - x² - y²))`, ombrage hémisphérique Solarized (`#04313d` -> `#0d404e`), liseré Fresnel Cyan `#2aa198`, projection orthographique équateur/méridien (`z >= 0` net devant, `z < 0` estompé derrière), vecteur 3D `d(azimuth, elevation)` avec tête Cyan lumineuse, et 2 badges `Recursive Mono` (`Az`, `El`) en mode standard.
3. **`CielabRadialColorPicker`** (`cielab_geom.rs`, `cielab_picker.rs`, `wgsl/sdf_cielab.wgsl`) :
   - Coupe `CIE L*a*b* (D65) -> XYZ -> Linear sRGB` exacte avec détection hors-gamut (`R,G,B ∉ [0, 1]` fondu vers `#04313d` + liseré `1px` `#586e75`), domaine `(a*, b*) ∈ [-110, 110]²`, anneau `L* ∈ [0, 100]` `28px` rotatif avec curseur contrasté.
   - Supporte mode `Compact` et mode `Full` (aperçu split `Live / Staged` sur damier alpha + 4 pills `Recursive Mono` : `L*`, `a*`, `b*`, `#HEX`).
4. **`SpringSpeedCurveEditor`** (`vstrem-core::spring_response` + `spring_curve_painter.rs`) :
   - Réponse analytique exacte 2nd ordre dans `vstrem-core::spring_response` (`0 -> 1`, overshoot inclus) avec `proptest`.
   - Axe Y montant `v ∈ [-0.08, 1.35]` du bas vers le haut, `height >= 180px`, fond `Base03 #002b36`, asymptote cible pointillée `v = 1.0`, courbe Cyan `#2aa198` `3px` anti-aliasée, 2 poignées VR Magenta `#d33682` (`hit-box 56x56`).
5. **`FloatingToolbar`, `LiveStreamPiPMonitor`, `CollapsibleSupportingInspector`, `StageViewport` & `KittyCompatibleTuiLogTerminal`** :
   - `FloatingToolbar` : variante horizontale (`64px`) + variante verticale Caméra (`Persp/Ortho`, `OrbitalDirectionSphere` compacte, `VrStepperVertical` Zoom `±`).
   - `LiveStreamPiPMonitor` (`272x153`, `20px`) : fond `AlphaCheckerboard`, guides/silhouette, badge Tertiary Magenta `● LIVE` (`#531b3b` / `#d33682` / `#eee8d5`) + badge `Recursive Mono` `120 FPS`.
   - `CollapsibleSupportingInspector` : titre de section clair `Recursive Casual` Bold sur `TonalInspectorCard`, enfants étirés à `width: 100%`.
   - `KittyCompatibleTuiLogTerminal` : branché sur `vstrem-telemetry::{kitty_tui, filter, scrub}`, `Base03 #002b36`, `Recursive Mono`, barre Regex + chips `ALL..ERROR` + actions Copy/Scrub + cadre Unicode `╭───╮`.

## Acceptance Criteria

- [x] `StudioNavRail` pleine hauteur (`>= 780px` en story, `100%` en application), `56x56` VCam + `M3IconButton` collapse, 6 destinations sans collision, `M3IconButton` thème.
- [x] `OrbitalDirectionSphere` sphère trackball 3D SDF avec Fresnel, équateur/méridien, vecteur 3D et badges `Az`/`El`.
- [x] `CielabRadialColorPicker` coupe CIELAB D65 exacte avec gamut dynamique `[-110, 110]²`, damier alpha split swatch, 4 pills `L*`, `a*`, `b*`, `#HEX`, modes `Compact`/`Full`.
- [x] `SpringSpeedCurveEditor` évalué via `vstrem-core::spring_response`, axe Y montant `[-0.08, 1.35]`, asymptote `v = 1.0`, courbe Cyan `3px`, 2 poignées Magenta VR.
- [x] `FloatingToolbar` (H + V avec sphère orbitale compacte), `LivePiP` (`AlphaCheckerboard`, silhouette, badge Tertiary Magenta `● LIVE` + `120 FPS`), `TonalInspectorCard` avec titre non-collidant, `KittyCompatibleTuiLogTerminal` (cadre Solarized + sparkline vectorielle + ANSI logs).
- [x] PNGs `03 — Organisms` (Dark/FR et Light/EN) exportés et inspectés visuellement (zéro tofu, zéro collision, `X-Ray: err=0`).
- [x] `task storybook:verify` (400/400 PASS), `task check` (`fmt`, `taplo fmt`, `clippy -D warnings`, `garde check` 466/466 0 violation, `cargo deny`, `nextest` PASS) et `cargo mutants` : `spring_response.rs` (67 testés, 67 tués, 0 survivant) + `catalog_organisms.rs` (7 testés, 3 tués, 4 non viables, 0 survivant).
- [x] `.agents/README.md` mis à jour et cette issue clôturée.
