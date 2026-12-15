# Milestone E3 — Étape 3 : Extensions Studio Post-MVP

- **Status**: `PLANNED`
- **Phases & Issues**:
  - **Phase 3.1**: [`301-advanced-studio-panels.md`](../issues/301-advanced-studio-panels.md)

## Objectives

Extend the proven Split-Stage MVP GUI with the remaining advanced authoring panels triaged from `.agents/design-ref/stitch/`:

- Props & Stage FX alert catalog (`vstrem_props_fx_catalogue_alertes`).
- 3D particle & prop position/angle gizmo (`vstrem_props_fx_position_angle_particules`).
- MToon / PBR shader parameter inspector (`vstrem_param_tres_shader`).
- Fine-grained 3D bone adjustment panel (`vstrem_ajustement_des_os_3d`).
- Facial tracking mesh calibration view (`vstrem_visage_suivi_facial_maillage`).
- Custom blendshape & expression curve editor (`vstrem_visage_diteur_d_expression`).

## Explicit Exclusions (SRP)

- `vstrem_props_fx_sons_dynamique_3d` and `vstrem_props_fx_combinaisons_prop_fx_son` are permanently excluded; sound belongs to PipeWire / `regied`.

## Exit Criteria

- Strict 4-plane separation preserved across all new panels.
- **100% `cargo-mutants` kill rate** maintained on all pure crates.
- `mise exec -- task check` 100% green.
