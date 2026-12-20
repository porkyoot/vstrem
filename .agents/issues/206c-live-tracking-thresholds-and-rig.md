# Issue 206c — Phase 2.6-C : Tracking Live OSC/VRCFT, Seuils Fantômes, Offsets d'Os 3D & Rig Périphériques

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.6-C (Priorité 3)
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `rust-best-practices`, `garde-fou`

## Goal

Relier de bout en bout les entrées temps réel (OSC VMC / VRCFT v2, webcam, rig clavier/souris/manette) à la fois aux indicateurs temps réel de l'UI (barres fantômes Cyan, tuiles de détection vertes, compteurs de débit OSC) et à la déformation GPU du squelette/visage VRM (`pose.rs`, `morph.rs`), avec vérification E2E automatisée (`crates/vstrem/tests/gui_e2e_tracking_and_bones.rs`) et planche contact visuelle (`target/visual-diff/e2e/206c-tracking-ghostbars-bones-filmstrip.png`).

## Scope & Deliverables

1. **Boucle Live OSC / VRCFT / Webcam -> UI Ghost Bars & Déformation Faciale GPU (`screen-03` & `screen-06..08`)**:
   - Métriques OSC live (`pkt/s`, `kbps`, `jitter`), sources actives (*Babble / Monado / MediaPipe*), filtrage par canal (`Body`, `Hands`, `Face`), et lissage **Kalman / 1€** (`screen-03`).
   - Barres fantômes Cyan (`35%`) des `GhostThresholdComparator` (`JawOpen`, `BrowInnerUp`, `BlinkLeft`, `BlinkRight`, `LookUpDown`) + curseurs Magenta (`≥` / `≤`) + témoins Vert `#859900` sur les tuiles `ExpressionDetectEditTile` et porte de seuil vers `morph.rs` (`screen-06` & `07`).
   - Bouton `Calibrate Neutral Pose`, modes de regard (`Camera`, `Cursor`, `Micro-Saccades`) + auto-blink (`screen-07`), et `SpringSpeedCurveEditor` + `Test Transition Loop` (`screen-08`).
2. **Offsets de Rotation d'Os 3D & Symétrie Miroir `G ↔ D` (`screen-04`)**:
   - Sélecteur d'os humanoïde, switch `Mirror Symmetry (L ↔ R)`, lecture `Base + Offset` en `Recursive Mono`, sliders `Décalage X / Y / Z` (`±`) et `Reset Selected Bone` / `Reset All Offsets` reliés à `vstrem-core` -> `renderer/pose.rs`.
3. **Rig Périphériques Temps Réel (`evdev_rig.rs` & `gamepad.rs`)**:
   - Cinématique bras/mains (`LeftUpperArm`/`RightUpperArm`/`LeftLowerArm`/`RightLowerArm`/`LeftHand`/`RightHand`) et respiration procédurale reliées aux zones clavier anonymisées, souris normalisée et manette `gilrs` dans `renderer/pose.rs`.
4. **Tests E2E Automatisés Réseau OSC + UI + Pixels 3D (`crates/vstrem/tests/gui_e2e_tracking_and_bones.rs`)**:
   - Test E2E UDP OSC (`127.0.0.1:0`) -> barre fantôme Cyan ~72 % -> drag curseur Magenta `0.85 -> 0.50` -> tuile Verte `#859900` + ouverture morph `aa`.
   - Test visuel `Calibrate Neutral Pose` (`+25°` yaw -> `0°`).
   - Test visuel Symétrie Miroir des Os (`screen-04`, `UpperArm` `Décalage Z` -> abaissement symétrique des deux bras).
   - Planche contact `target/visual-diff/e2e/206c-tracking-ghostbars-bones-filmstrip.png`.

## Acceptance Criteria

- [x] `mise exec -- task storybook:verify` passe sans régression (`400 matrix checks, 0 violations`).
- [x] `mise exec -- task check` (`fmt`, `clippy -D warnings`, `ast-grep`, `garde check` 0 violation, `cargo deny`, `cargo nextest`) passe à 100 %.
- [x] `cargo mutants` sur tous les modules purs touchés (`vstrem-domain/tracking.rs`, `vstrem-core/{studio,tracking_tuning,stage_diff,facial/{effective,resolver,ocular}}.rs`, `vstrem-vrm/calibration*.rs`, `vstrem-ui-layout/{templates/tracking_props,templates/props,pages/{avatar_rig,avatar_offsets,face_tracking,face_eyes}}.rs`) : **0 survivant (100 %)**.
- [x] Planche contact `target/visual-diff/e2e/206c-tracking-ghostbars-bones-filmstrip.png` générée et inspectée visuellement (6 panneaux : `OSC JAW 0.72 THR 0.85`, `THR 0.50 TRIGGERED`, `HEAD YAW +25 DEG`, `CALIBRATE NEUTRAL`, `BONES REST`, `MIRROR Z OFFSET`).
