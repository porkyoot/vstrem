# Milestone M1 — Initial Workspace DAG, CIELAB Foundation & Telemetry (Acquis)

- **Status**: `DONE`
- **Scope**: Phase 1 initial foundation completed before the MVP Core-First realignment. Remaining TOML token parsing and VRM domain modeling continue directly in [`E1-noyau-vrm-mvp.md`](./E1-noyau-vrm-mvp.md) ([`101-tokens-and-vrm-domain.md`](../issues/101-tokens-and-vrm-domain.md)).

## Completed Deliverables

- [x] Root virtual Cargo workspace (`resolver = "2"`, Edition 2024) with 11 isolated crates matching the strict unidirectional DAG (`GF071`), shared `[workspace.lints]` (`unsafe_code = "forbid"`, `missing_docs = "deny"`, Clippy `all`/`pedantic`/`nursery`/`unwrap_used`/`expect_used`/`panic`/`todo`/`dbg_macro` denied), and pinned `[workspace.dependencies]`.
- [x] `crates/vstrem-tokens`: Validated `LabColor` (`L*` in `[0.0, 100.0]`, finite channels), deterministic `LabColor::to_srgb8()` via `palette`, and canonical Solarized Dark/Light `TelemetryTokens` in CIELAB `L*a*b*` with zero `#hex` literals, `proptest` invariants, and **100% `cargo-mutants` kill rate** (34 caught, 0 missed).
- [x] `crates/vstrem-telemetry`: Modular `tracing-subscriber` pipeline (`OutputMode::{ConsoleOnly, TuiOnly, ConsoleAndTui}`), thread-safe `TelemetryReloadHandle` synced with `tui-logger`, `FilterSpec`/`TargetDirective` validation, token-derived `TelemetryPalette` + `lab_to_ansi`, and `configure_tui_logger_widget` verified via headless `ratatui::backend::TestBackend`.
- [x] Symmetric empty Fluent locale skeletons (`locales/en-US.ftl`, `locales/fr-FR.ftl`).
- [x] Strict `deny.toml` supply-chain auditing (`advisories ok, bans ok, licenses ok, sources ok`) and `garde sync` alignment.
