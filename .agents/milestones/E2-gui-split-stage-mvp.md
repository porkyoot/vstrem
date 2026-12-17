# Milestone E2 — Étape 2 : Interface Graphique Solarized M3 Expressive & Safe-Stream Staging (4 Plans)

- **Status**: `IN-PROGRESS`
- **Phases & Issues**:
  - **Phase 2.0**: [`200-design-constitution-and-staging-core.md`](../issues/200-design-constitution-and-staging-core.md) (`DONE`)
  - **Phase 2.1**: [`201-parsimonious-atomic-ui-algebra.md`](../issues/201-parsimonious-atomic-ui-algebra.md) (`OPEN`)
  - **Phase 2.2**: [`202-wgpu-sdf-painter-and-dual-viewport.md`](../issues/202-wgpu-sdf-painter-and-dual-viewport.md) (`OPEN`)
  - **Phase 2.3**: [`203-system-kitty-tui-and-3d-gizmos.md`](../issues/203-system-kitty-tui-and-3d-gizmos.md) (`OPEN`)

## Objectives

Deliver the 4-plane Solarized M3 Expressive studio (`Fond` Fluent i18n / `Mise en page` `taffy` + `accesskit` / `Forme` `vstrem-tokens` + `vstrem-ui-theme` / `Peintre` `wgpu` SDF) governed by `DESIGN.md` > `SITE.md` > `tokens/*.toml` > Stitch HTML, covering all **6 destinations / 14 views** with **Safe-Stream Staging** (`BroadcastStore<Config>` + Live PiP Monitor), **Kitty-compatible TUI parity**, and **3D Spatial Gizmos**.

## Exit Criteria

- Zero human prose in `.rs` (`locales/fr-FR.ftl` & `locales/en-US.ftl` 100% key-symmetric, `GF062`).
- Zero colors or raw pixel literals in `vstrem-ui-layout`; zero `#hex` in Rust; automated WCAG 2.2 AA contrast proofs in `vstrem-tokens` and `vstrem-ui-theme`.
- **100% `cargo-mutants` kill rate (0 survivors)** on all pure crates (`vstrem-tokens`, `vstrem-domain`, `vstrem-core`, `vstrem-ui-layout`, `vstrem-ui-theme`).
- Thin `wgpu` SDF painter contains zero business logic and passes `mise exec -- task check`.
