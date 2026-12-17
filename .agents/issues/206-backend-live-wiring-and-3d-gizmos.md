# Issue 206 — Phase 2.6 : Branchement Backend Live, Double Passe `wgpu` & Gizmos 3D

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.6
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `rust-best-practices`, `garde-fou`

## Goal

Brancher l'interface 4-plans complète sur le runtime réel (`crates/vstrem/src/preview*.rs`, `actor.rs`), activer la double passe `wgpu` (Sandbox Staged + Live `DMA-BUF` PiP Monitor), et câbler les Gizmos 3D spatiaux (Translation/Scale XYZ, Rotation Sphérique `L <-> R`, Squelette X-Ray VRM, Capsules SpringBone, Émetteur de particules wireframe).

## Acceptance Criteria

- [ ] Double rendu `wgpu` Live/Staged fonctionnel sans perturbation du flux PipeWire `DMA-BUF` pendant l'édition sandbox.
- [ ] `mise exec -- task check` et `cargo mutants` sur les réducteurs purs à 100%.
