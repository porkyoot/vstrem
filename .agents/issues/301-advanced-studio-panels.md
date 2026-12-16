# Issue 301 — Phase 3.1 : Post-MVP Advanced Studio Panels

- **Milestone**: [`E3-studio-extensions.md`](../milestones/E3-studio-extensions.md)
- **Stage / Phase**: Étape 3 — Phase 3.1
- **Status**: `PLANNED`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `wcag-audit-patterns`, `rust-best-practices`

## Goal

Add the advanced post-MVP studio authoring panels triaged from `.agents/design-ref/stitch/` on top of the completed 4-plane Split-Stage MVP, while strictly honoring SRP exclusions (no audio/sound panels).

## Scope

Extend `vstrem-ui-layout`, `locales/*.ftl`, and the thin `egui-wgpu` painter to unlock the Stage 3 progressive-disclosure destinations and sub-tabs defined in `.agents/design-ref/stitch/index.html`:

- **Props & Stage FX Alert Catalog** (`?nav=props&tab=catalog`): Visual catalog for bone-anchored props (`24dp` check-token cards, never `9999px` stadium radius on multi-line cards) and autonomous Stage FX alerts.
- **Complete 3-Axis (`X`/`Y`/`Z`) Prop Gizmo & Particle Tuner** (`?nav=props&tab=gizmo`): Interactive `Move`/`Rotate`/`Scale` mode group, `X`/`Y`/`Z` axis selector, position/angle steppers, and emitter density controls.
- **3D Bone Adjustment & MToon Shader Sub-Tab** (`?nav=avatar&tab=studio`): Symmetric humanoid bone Euler offset controls paired with VRM MToon / PBR material shader tuning (`Emission`, `Fresnel Rim`, `Cel-Shading Step`).
- **Facial Mesh Tracking Calibration Sub-Tab** (`?nav=visage&tab=mesh`): 468-pt facial landmark zone toggles, confidence readout, and neutral pose calibration overlay.
- **Custom Expression Curve Editor Sub-Tab** (`?nav=visage&tab=editor`): Multi-blendshape curve authoring, canonical `Additive`/`Multiply` blend mode, and transition speed tuning.

## Explicit Exclusions (SRP)

- **Never implement** `vstrem_props_fx_sons_dynamique_3d` or `vstrem_props_fx_combinaisons_prop_fx_son`: sound playback and audio-visual routing belong exclusively to PipeWire / `regied`.

## Acceptance Criteria

- [ ] Strict 4-plane separation preserved (`Fond`, `Mise en page`, `Forme`, `Code`).
- [ ] 100% key symmetry across `locales/fr-FR.ftl` and `locales/en-US.ftl` (`GF062`).
- [ ] **100% `cargo-mutants` kill rate** maintained on `vstrem-domain`, `vstrem-core`, `vstrem-ui-layout`, and `vstrem-ui-theme`.
- [ ] `mise exec -- task check` passes 100% green.
