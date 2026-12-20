# Issue 206b — Phase 2.6-B : Apparence CIELAB, Shaders MToon, Physique SpringBones & Bibliothèque VRM

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.6-B (Priorité 2)
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `rust-best-practices`, `garde-fou`

## Goal

Connecter tous les contrôles d'apparence visuelle, d'orientation lumineuse 3D, de shader `MToon`, de physique Vent/`SpringBones` et d'import `.VRM` / piédestal tournant au pipeline GPU `wgpu` (en respectant strictement la séparation `LiveTarget` vs `StagedTarget`), et prouver par tests E2E visuels sur pixels (`crates/vstrem/tests/gui_e2e_appearance_physics.rs`) + planche contact (`target/visual-diff/e2e/206b-appearance-mtoon-wind-filmstrip.png`) que chaque réglage modifie réellement le rendu 3D de l'avatar.

## Scope & Deliverables

1. **Éclairage Dynamique CIELAB & Orientation 3D (`screen-01` & `screen-10`)**:
   - Câblage complet `CielabRadialColorPicker` (`Compact 80x80` & `Full`, anneau `L*` molette/drag + disque `a*b*`), switch `Auto (Screen)` (`screen_color.rs` -> `vstrem-core::lighting`), `OrbitalDirectionSphere` Key Light `(azimuth, elevation)` (`5132`, `6005`), et sliders *Main Key Light Strength* / *Ambient Fill Power* vers `uniforms.rs` & `vrm_mtoon.wgsl`.
   - Orientation 3D cohérente : lumière à gauche (`-60°`) éclaire la moitié gauche du torse et ombre la moitié droite ; lumière à droite (`+60°`) inverse la coupure cel-shading.
2. **Contrôles Shader MToon & Modes d'Isolation Diagnostiques (`screen-11`)**:
   - Profils (`MToon 1.0`, `LilToon Style`, `Unlit`), 4 presets visuels, *Toon Shadows* (`Shade Toony`, `Shade Shift`), *Rim Contour & Fine Tip* (`Rim Intensity`, `Fresnel Power`, `Rim Lift`, `Outline Width`), *Emissive Glow Multiplier* HDR.
   - Chip diagnostique `[Full Render | Isolate Rim | Isolate Shadow]` appliqué **uniquement** à `StagedTarget` (jamais à `LiveTarget`).
3. **Physique du Vent, Rafales & Groupes `SpringBones` (`screen-01`, `screen-05` & `screen-09`)**:
   - Câblage `OrbitalDirectionSphere` Vent (`5131`, `5904`), force de base, turbulence, rafales périodiques, impulsions manuelles (`Trigger Test Gust`, `Fire Manual Gust Impulse`), et paramètres par groupe (`Stiffness`, `Damping`, `Gravity`, `Affected by Studio Wind`) vers `renderer/spring.rs`.
   - Skinning réel de la mèche Cyan du VRM de calibration pour validation visuelle du déplacement et retour au repos.
4. **Bibliothèque `.VRM`, Import Asynchrone & Piédestal Tournant (`screen-02`)**:
   - Chargement asynchrone non-bloquant de fichiers `.vrm` (`0.x`/`1.0`) avec normalisation A-Pose/T-Pose (`apose.rs`) et mise à jour `VrmMetadata` (groupes `SpringBones`, morphs) dans `actor.rs`.
   - Contrôles piédestal tournant (`Play/Pause`, `0.5x` / `1.0x`, molette) appliqués à `StagedTarget` sur `screen-02`.
5. **Suite E2E Visuelle & Planche Contact (`crates/vstrem/tests/gui_e2e_appearance_physics.rs`)**:
   - 4 oracles pixels (`CIELAB L* & a*b*`, `Key Light -60° -> +60°`, `MToon Isolate Rim / Isolate Shadow / Unlit`, `Vent + SpringBone Cyan`) + export `target/visual-diff/e2e/206b-appearance-mtoon-wind-filmstrip.png`.

## Acceptance Criteria

- [x] `mise exec -- task storybook:verify` passe sans régression (`400 matrix checks, 0 violations`).
- [x] `mise exec -- task check` (`fmt`, `clippy -D warnings`, `ast-grep`, `garde check` 0 violation, `cargo deny`, `cargo nextest`) passe à 100 %.
- [x] `cargo mutants` sur les crates/modules purs modifiés (`vstrem-domain`, `vstrem-core/spring.rs`, `vstrem-vrm/calibration*.rs`, `vstrem-ui-layout/props.rs` + `ambiance_shader.rs`) : **0 survivant (100 %)**.
- [x] Planche contact `target/visual-diff/e2e/206b-appearance-mtoon-wind-filmstrip.png` générée et inspectée visuellement (8 panneaux : `KEY LIGHT LEFT`, `KEY LIGHT RIGHT`, `CIELAB CYAN`, `CIELAB AMBER`, `ISOLATE RIM`, `ISOLATE SHADOW`, `WIND REST`, `WIND GUST`).
