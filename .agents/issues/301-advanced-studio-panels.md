# Issue 301 — Phase 3.1 : Post-MVP Advanced Studio Panels

- **Milestone**: [`E3-studio-extensions.md`](../milestones/E3-studio-extensions.md)
- **Stage / Phase**: Étape 3 — Phase 3.1
- **Status**: `PLANNED`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `rust-best-practices`

## Goal

Add the advanced post-MVP studio authoring panels triaged from `.agents/design-ref/stitch/` on top of the completed 4-plane Split-Stage MVP, while strictly honoring SRP exclusions (no audio/sound panels).

## Scope

Extend `vstrem-ui-layout`, `locales/*.ftl`, and the thin `egui-wgpu` painter with:

- **Props & Stage FX Alert Catalog** (`vstrem_props_fx_catalogue_alertes`): Visual catalog for bone-anchored props and autonomous Stage FX alerts.
- **3D Particle & Prop Transform Gizmo** (`vstrem_props_fx_position_angle_particules`): Interactive position, angle, and emitter tuning controls.
- **Shader Parameter Inspector** (`vstrem_param_tres_shader`): MToon / PBR shader tuning (rim lighting, outline width, matcap, shading shift).
- **3D Bone Adjustment Panel** (`vstrem_ajustement_des_os_3d`): Fine-grained humanoid bone offset and constraint overrides.
- **Facial Mesh Tracking Calibration** (`vstrem_visage_suivi_facial_maillage`): Facial landmark / tracking mesh sensitivity and calibration view.
- **Custom Expression Editor** (`vstrem_visage_diteur_d_expression`): Multi-blendshape curve authoring and custom expression preset saving.

## Explicit Exclusions (SRP)

- **Never implement** `vstrem_props_fx_sons_dynamique_3d` or `vstrem_props_fx_combinaisons_prop_fx_son`: sound playback and audio-visual routing belong exclusively to PipeWire / `regied`.

## Acceptance Criteria

- [ ] Strict 4-plane separation preserved (`Fond`, `Mise en page`, `Forme`, `Code`).
- [ ] 100% key symmetry across `locales/fr-FR.ftl` and `locales/en-US.ftl` (`GF062`).
- [ ] **100% `cargo-mutants` kill rate** maintained on `vstrem-domain`, `vstrem-core`, `vstrem-ui-layout`, and `vstrem-ui-theme`.
- [ ] `mise exec -- task check` passes 100% green.
