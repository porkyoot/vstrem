# Issue 206d — Phase 2.6-D : Gizmos 3D Interactifs, Particules GPU, TUI Système & QA Visuelle Finale

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.6-D (Clôture Étape 2)
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `rust-best-practices`, `garde-fou`

## Goal

Connecter les trois derniers chantiers (`GizmoPass` 3D avec picking raycast souris/VR exclusivement dans `StagedTarget`, Props `.GLB` + synthétiseur GPU de particules, et Terminal plein écran `System` Kitty/TUI + `accesskit_winit`), puis assembler la commande maîtresse `task verify:e2e-visual` validant l'application de bout en bout avec `0` dette et `0` mutant survivant.

## Scope & Deliverables

1. **Passe Unifiée de Gizmos Spatiaux 3D & Picking Raycast (`StagedTarget` uniquement)** :
   - Module pur `vstrem-core::gizmo` (projection, ray-casting 3D, intersection anneaux sphériques, flèches XYZ, sphère d'échelle, réticule de convergence oculaire) testé par `proptest` et `cargo-mutants` (`0` survivant).
   - Passe GPU `GizmoPass` (`wgsl/gizmo.wgsl`) dans `VrmRenderer` rendue exclusivement dans `StagedTarget` (jamais dans `LiveTarget` / PipeWire) aux couleurs normalisées issues des tokens CIELAB (`gizmo_x`, `gizmo_y`, `gizmo_z`, `cyan`, `magenta`).
   - Overlays diagnostiques 3D par sous-vue (`screen-02` piédestal gradué, `screen-03` ossature X-Ray octaédrique, `screen-05` capsules SpringBones Cyan + colliders Magenta, `screen-06` maillage facial/vecteurs pupilles, `screen-07` réticule 3D de convergence déplaçable, `screen-09` lignes de flux du vent, `screen-10` rayon lumineux incident, `screen-13` volume filaire émetteur `Cone`/`Sphere`/`Box`).
   - Interactions souris directes : drag sur anneaux `screen-04` (rotation d'os + miroir), drag sur réticule `screen-07` (convergence oculaire), drag sur gizmo Move+Scale `screen-12` (props `.GLB` ancrés), déclencheurs Instant FX (`screen-01`) et synthétiseur de particules 3 modules (`screen-13` -> `particle.wgsl` + `▶ Test Burst / Replay`).
2. **Destination `System` (`screen-14`) & `accesskit_winit`** :
   - Zéro rendu 3D principal sur `screen-14` (uniquement `LiveTarget` PipeWire + `LiveStreamPiPMonitor`).
   - Inspecteur gauche connecté aux vraies métriques (`FrameMetricsRing` sparkline CPU/GPU `ms`, plafond FPS `60/90/120 Hz`, état réel PipeWire/`DMA-BUF`/latence IPC, débit OSC, garde-fous VRM).
   - Édition des ports (`OSC In`, `OSC Out`, `IPC`) en mode `Staged` avec `StagingCommitBar` et rebind propre sur `Appliquer au direct`.
   - `KittyCompatibleTuiLogTerminal` relié à `DaemonLogRing` + `kitty_tui.rs` + `filter.rs` + copie/export anonymisé via `scrub.rs`.
   - Activation de l'adaptateur `accesskit_winit` sur la fenêtre principale Wayland.
3. **Suite Finale E2E & Commande Maîtresse `task verify:e2e-visual`** :
   - `crates/vstrem/tests/gui_e2e_gizmos_particles_system.rs` couvrant picking 3D (`screen-04`, `screen-07`, `screen-12`), particules GPU (`screen-13`, `screen-01`) et terminal `System` (`screen-14`).
   - Tâche `verify:e2e-visual` dans `Taskfile.yml` exécutant `task check` + `task storybook:verify` et générant `target/visual-diff/e2e/SUMMARY.md` + `target/visual-diff/e2e/all-e2e-filmstrips.png` + captures `1600x1000` des 14 écrans.
   - `cargo mutants` (`0` survivant sur tout module pur ajouté), clôture du milestone `E2` et mise à jour de `.agents/live-vrm-quickstart.md`.

## Acceptance Criteria

- [x] `vstrem-core` gizmo raycast & projection pure : `0` mutant survivant (`cargo mutants`, 151/151 viable mutants caught; `stage_diff.rs` & `vstrem-domain` 100%).
- [x] `GizmoPass` rendu exclusivement dans `StagedTarget` (jamais dans `LiveTarget`).
- [x] `screen-12`, `screen-13`, `screen-14` + `accesskit_winit` branchés sur le moteur réel.
- [x] `crates/vstrem/tests/gui_e2e_gizmos_particles_system.rs` vert (7/7 tests).
- [x] `mise exec -- task verify:e2e-visual` vert avec `SUMMARY.md` et `all-e2e-filmstrips.png` inspectés visuellement.
- [x] Milestone `E2` passé à `Completed`, `.agents/README.md` et `.agents/live-vrm-quickstart.md` mis à jour.
