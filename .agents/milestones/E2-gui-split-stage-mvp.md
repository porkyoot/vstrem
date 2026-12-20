# Milestone E2 — Étape 2 : Interface Graphique Solarized M3 Expressive & Safe-Stream Staging (4 Plans)

- **Status**: `Completed`
- **Phases & Issues**:
  - **Phase 2.0**: [`200-design-constitution-and-staging-core.md`](../issues/200-design-constitution-and-staging-core.md) (`DONE`)
  - **Phase 2.1**: [`201-atomic-design-primitives.md`](../issues/201-atomic-design-primitives.md) (`DONE`)
  - **Phase 2.2**: [`202-interactive-storybook-cli.md`](../issues/202-interactive-storybook-cli.md) (`DONE`)
  - **Phase 2.3**: [`203-pages-batch-a-live-and-avatar.md`](../issues/203-pages-batch-a-live-and-avatar.md) (`DONE`)
  - **Phase 2.4**: [`204-pages-batch-b-face-and-ambiance.md`](../issues/204-pages-batch-b-face-and-ambiance.md) (`DONE`)
  - **Phase 2.5**: [`205-pages-batch-c-props-and-system-tui.md`](../issues/205-pages-batch-c-props-and-system-tui.md) (`DONE`)
  - **Phase 2.5-A**: [`205a-honest-xray-and-visual-diff.md`](../issues/205a-honest-xray-and-visual-diff.md) (`DONE`)
  - **Phase 2.5-B1**: [`205b1-m3e-quarks-and-atoms-parity.md`](../issues/205b1-m3e-quarks-and-atoms-parity.md) (`DONE`)
  - **Phase 2.5-B2**: [`205b2-m3e-molecules-composition.md`](../issues/205b2-m3e-molecules-composition.md) (`DONE`)
  - **Phase 2.5-B3**: [`205b3-organisms-wgsl-and-kitty-tui.md`](../issues/205b3-organisms-wgsl-and-kitty-tui.md) (`DONE`)
  - **Phase 2.5-C**: [`205c-zlayer-shell-and-14-screens-parity.md`](../issues/205c-zlayer-shell-and-14-screens-parity.md) (`DONE`)
  - **Phase 2.5-D1**: [`205d1-clipping-fixes-and-thirds-grid.md`](../issues/205d1-clipping-fixes-and-thirds-grid.md) (`DONE`)
  - **Phase 2.5-D2**: [`205d2-cielab-rounded-caps-and-mini-live-pods.md`](../issues/205d2-cielab-rounded-caps-and-mini-live-pods.md) (`DONE`)
  - **Phase 2.5-D3**: [`205d3-storybook-live-dynamic-interactions.md`](../issues/205d3-storybook-live-dynamic-interactions.md) (`DONE`)
  - **Phase 2.6-A**: [`206a-core-dual-viewport-and-input-e2e.md`](../issues/206a-core-dual-viewport-and-input-e2e.md) (`DONE`)
  - **Phase 2.6-B**: [`206b-appearance-cielab-mtoon-and-physics.md`](../issues/206b-appearance-cielab-mtoon-and-physics.md) (`DONE`)
  - **Phase 2.6-C**: [`206c-live-tracking-thresholds-and-rig.md`](../issues/206c-live-tracking-thresholds-and-rig.md) (`DONE`)
  - **Phase 2.6-D**: [`206d-3d-gizmos-particles-system-and-final-qa.md`](../issues/206d-3d-gizmos-particles-system-and-final-qa.md) (`DONE`)
  - **Phase 2.6**: [`206-backend-live-wiring-and-3d-gizmos.md`](../issues/206-backend-live-wiring-and-3d-gizmos.md) (`DONE`)

## Objectives

Deliver the 4-plane Solarized M3 Expressive studio (`Fond` Fluent i18n / `Mise en page` `taffy` + `accesskit` / `Forme` `vstrem-tokens` + `vstrem-ui-theme` / `Peintre` `wgpu` SDF) governed by `DESIGN.md` > `SITE.md` > `tokens/*.toml` > Stitch HTML, covering all **6 destinations / 14 views** with **Safe-Stream Staging** (`BroadcastStore<Config>` + Live PiP Monitor), **Kitty-compatible TUI parity**, and **3D Spatial Gizmos**.

## Exit Criteria

- Zero human prose in `.rs` (`locales/fr-FR.ftl` & `locales/en-US.ftl` 100% key-symmetric, `GF062`).
- Zero colors or raw pixel literals in `vstrem-ui-layout`; zero `#hex` in Rust; automated WCAG 2.2 AA contrast proofs in `vstrem-tokens` and `vstrem-ui-theme`.
- **100% `cargo-mutants` kill rate (0 survivors)** on all pure crates (`vstrem-tokens`, `vstrem-domain`, `vstrem-core`, `vstrem-ui-layout`, `vstrem-ui-theme`).
- Thin `wgpu` SDF painter contains zero business logic and passes `mise exec -- task check`.
