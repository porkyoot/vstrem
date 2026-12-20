# Issue 206a — Phase 2.6-A : Double Passe 3D `wgpu` Zéro-Copie, Contrôles Studio & Harnais E2E Visuel

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.6-A (Priorité 1)
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `rust-best-practices`, `garde-fou`

## Goal

Remplacer l'ancienne preview brute (`crates/vstrem/src/preview*.rs`) par l'interface graphique complète des 14 écrans branchée sur une **double passe 3D `wgpu` zéro-copie (`Live` vs `Staged`)** via `StudioFrameDriver` (partageant un seul `wgpu::Device`/`Queue` entre `VrmRenderer` et `egui_wgpu::Renderer`), avec contrôles **souris + clavier** complets et un **harnais de test E2E headless** vérifiant les pixels rendus (`LiveTarget`, `StagedTarget`, `LivePiP`, occlusion Z-layer et stabilisateur VR).

## Delivered

1. **Pure Domain, Core & Asymmetric Calibration VRM (`0` surviving mutants)**:
   - `vstrem-domain/src/camera.rs` & `events.rs`: `CameraProjection` (`Perspective` / `Orthographic`), 4 presets caméra par défaut (`Bust`, `CloseUp`, `FullBody`, `Desk` dans `Slot1..=Slot4`), `AppEvent::ToggleCameraProjection`, `AppEvent::ResetCamera`.
   - `vstrem-core/src/camera.rs`, `reducer.rs`, `stage_diff.rs`: routage complet, transition ressort douce (`ResetCamera`), diff `projection`.
   - `vstrem-vrm/src/calibration.rs` & `calibration_mesh.rs`: `build_asymmetric_calibration_vrm()` (face gris neutre `L* ≈ 78`, gauche Rouge, droite Bleu, dos Jaune, mèche `SpringBone` Cyan, 4 morph targets `happy`/`aa`/`blinkLeft`/`blinkRight`).
   - `vstrem-ui-layout/src/pages/live_pods.rs`: bouton `Persp / Ortho` (`WidgetId(5151)`) ajouté au pod caméra droit.
2. **Zero-Copy Dual-Pass `StudioFrameDriver` & `wgpu` (`30.0.2` unifié)**:
   - Unification du workspace sur `wgpu = "30.0.2"` (identique à `egui-wgpu 0.38.1`) permettant le partage d'une seule instance `Arc<wgpu::Device>` / `Arc<wgpu::Queue>` entre `VrmRenderer` et `egui_wgpu::Renderer`.
   - `StudioDualTargets` (`studio_gpu.rs`) : `LiveTarget` toujours actif (transparent `Rgba8UnormSrgb`, `register_native_texture` zéro-copie GPU pour l'UI, readback CPU uniquement si `PipeWire` actif ou demande explicite E2E selon ADR-0006) ; `StagedTarget` actif uniquement sur `Avatar`, `Face`, `Ambiance`, `PropsFx` (désactivé sur `Live` et `System`).
   - `StudioFrameDriver` (`studio_driver.rs`, `studio_driver_pass.rs`, `studio_driver_init.rs`) utilisé à la fois par `studio_window.rs` (`--preview-window` / `--studio`) et par les tests E2E headless `1600x1000`. Suppression des anciens `crates/vstrem/src/preview*.rs`.
3. **Contrôles Souris & Clavier Complets (`studio_input*.rs`, `studio_events.rs`)**:
   - Occlusion stricte `ZLayer::Chrome` (`is_occluded_by_chrome` dans `ui_painter/painter.rs`) : les pods flottants bloquent systématiquement l'orbite/zoom du viewport 3D sous-jacent.
   - Orbite (gauche), panoramique (droit/milieu/`Shift+Gauche`), molette zoom, double-clic/`R` reset ressort, stabilisateur VR (`8dp` hystérésis + appui long `600ms` sauvegarde preset), raccourcis `Alt+1..6`, `Ctrl+B`/`[`, `F1..F4`, `Ctrl+Enter`/`Escape`, `Tab`/`Shift+Tab` + `Space`/`Enter`.
   - Câblage `NotchSelected` (5 ratios `21:9`..`9:16`), `OrbitalDragged` (caméra/vent/lumière), `LiveCameraProjection` (`Persp/Ortho` dans `camera_mat.rs`), `LiveCameraZoom`.
4. **Tests E2E Visuels + Input (`crates/vstrem/tests/gui_e2e_camera_staging.rs`) & Planche Contact**:
   - 4 suites E2E headless `1600x1000` pilotées uniquement via coordonnées `taffy` et frappes clavier + vérification pixel GPU.
   - Planche contact générée et inspectée visuellement : `target/visual-diff/e2e/206a-camera-and-staging-filmstrip.png` (6 panneaux validés : `Yaw 0°`, `Drag +90° Bleu`, `Yaw 180° Jaune`, `Close-Up 9:16 Portrait`, `Staged 90° vs Live PiP 0°`, `Committed Live PiP 90°`).

## Acceptance Criteria

- [x] `mise exec -- task storybook:verify` passe sans régression (`400 matrix checks, 0 violations`).
- [x] `mise exec -- task check` (`fmt`, `clippy -D warnings`, `ast-grep`, `garde check` 0 violation, `cargo deny`, `cargo nextest`) passe à 100 %.
- [x] `cargo mutants` sur les modules purs modifiés (`vstrem-domain/camera.rs`, `vstrem-core/camera.rs`, `vstrem-core/stage_diff.rs`, `vstrem-vrm/calibration*.rs`, `vstrem-ui-layout/live_pods.rs`) : **0 survivant (100 %)**.
- [x] Planche contact `target/visual-diff/e2e/206a-camera-and-staging-filmstrip.png` générée et inspectée visuellement.
