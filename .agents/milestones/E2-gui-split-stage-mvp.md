# Milestone E2 — Étape 2 : Interface Graphique Solarized M3 Expressive & Safe-Stream Staging (4 Plans)

- **Status**: `IN-PROGRESS`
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
  - **Phase 2.6**: [`206-backend-live-wiring-and-3d-gizmos.md`](../issues/206-backend-live-wiring-and-3d-gizmos.md) (`NEXT`)

## Objectives

Deliver the 4-plane Solarized M3 Expressive studio (`Fond` Fluent i18n / `Mise en page` `taffy` + `accesskit` / `Forme` `vstrem-tokens` + `vstrem-ui-theme` / `Peintre` `wgpu` SDF) governed by `DESIGN.md` > `SITE.md` > `tokens/*.toml` > Stitch HTML, covering all **6 destinations / 14 views** with **Safe-Stream Staging** (`BroadcastStore<Config>` + Live PiP Monitor), **Kitty-compatible TUI parity**, and **3D Spatial Gizmos**.

## Exit Criteria

- Zero human prose in `.rs` (`locales/fr-FR.ftl` & `locales/en-US.ftl` 100% key-symmetric, `GF062`).
- Zero colors or raw pixel literals in `vstrem-ui-layout`; zero `#hex` in Rust; automated WCAG 2.2 AA contrast proofs in `vstrem-tokens` and `vstrem-ui-theme`.
- **100% `cargo-mutants` kill rate (0 survivors)** on all pure crates (`vstrem-tokens`, `vstrem-domain`, `vstrem-core`, `vstrem-ui-layout`, `vstrem-ui-theme`).
- Thin `wgpu` SDF painter contains zero business logic and passes `mise exec -- task check`.
