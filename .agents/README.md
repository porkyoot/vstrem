# `vstrem` — Agent Governance & Project Dashboard

> **Project**: `vstrem` — Ultra-lightweight 3D VRM VTuber engine for Linux/Wayland with transparent PipeWire `DMA-BUF` output, OSC/gamepad/screen-color inputs, CLI/MCP automation (`vstremctl`), Solarized `ratatui` TUI cockpit, and a 4-plane Split-Stage Desktop/VR GUI.

## Current Status

| Field | Value |
| :--- | :--- |
| **Strategy** | **Core-First MVP VRM** (Stage 1 Headless Core & Runtime -> Stage 2 Split-Stage & VR GUI -> Stage 3 Studio Extensions) |
| **Active Stage / Milestone** | **E2 — Étape 2 : Interface Graphique MVP Split-Stage & VR** (`OPEN`) |
| **Next Issue to Execute** | [`201-ui-4planes-mvp-layout.md`](./issues/201-ui-4planes-mvp-layout.md) *(Phase 2.1)* |
| **Completed Foundations** | **M0** (Quality Fortress), **M1** (Workspace DAG & CIELAB Base), **E1** (Headless Core, IPC/CLI/TUI/MCP, `wgpu` VRM, PipeWire & `--preview-window`) |
| **Quality Gate** | `mise exec -- task check` (`fmt`, `lint`, `audit`, `test`) + `garde check` GREEN |

---

## Session Handoff Protocol (Mandatory for Every AI Session)

Before modifying any file in a new session, every agent MUST:

1. **Read orientation documents**:
   - Root [`AGENTS.md`](../AGENTS.md) (managed guardrails & active thresholds).
   - This dashboard (`.agents/README.md`) to locate the active stage and issue.
   - [`.agents/architecture.md`](./architecture.md) for the crate DAG, 4-plane boundaries, 7 avatar subsystems, and Google Stitch triage table.
   - [`.agents/plans/master-roadmap.md`](./plans/master-roadmap.md) for Stage 1 -> Stage 2 -> Stage 3 sequencing and exit criteria.
2. **Load applicable skills from `.agents/skills/`**:
   - [`vstrem-4planes`](./skills/vstrem-4planes/SKILL.md) — strict Fond / Mise en page / Forme / Code separation.
   - [`tdd-mutants-100`](./skills/tdd-mutants-100/SKILL.md) — Red-Green-Refactor, `proptest`, 100% `cargo-mutants` kill rate.
   - [`garde-fou`](./skills/garde-fou/SKILL.md), [`rust-best-practices`](./skills/rust-best-practices/SKILL.md), [`property-based-testing`](./skills/property-based-testing/SKILL.md), [`wcag-audit-patterns`](./skills/wcag-audit-patterns/SKILL.md), [`rust-review`](./skills/rust-review/SKILL.md), [`ast-grep`](./skills/ast-grep/SKILL.md).
3. **Respect Absolute Non-Negotiables**:
   - **Never** edit `garde.lock` by hand.
   - **Never** weaken thresholds in `garde-fou.toml` or add `#[allow(...)]` / inline suppression comments.
   - **Never** commit with `--no-verify`.
   - **Never** implement audio/sound playback inside `vstrem` (belongs exclusively to PipeWire / `regied`).
   - Always run tools through `mise exec -- <cmd>` (or `mise exec -- task <target>`).
4. **Close-out checklist before ending a session**:
   - Run `mise exec -- task check` (`fmt`, `lint`, `audit`, `test`).
   - On pure crates, run `mise exec -- task mutants` and verify **0 surviving mutants**.
   - Update the status table in this `.agents/README.md`, the relevant milestone in `.agents/milestones/`, and the issue file in `.agents/issues/`.

---

## Milestones Index

| ID | Milestone | File | Status |
| :--- | :--- | :--- | :--- |
| **M0** | Quality Fortress & Governance *(Acquis)* | [`M0-fortress.md`](./milestones/M0-fortress.md) | **DONE** |
| **M1** | Initial Workspace DAG, CIELAB Base & Telemetry *(Acquis)* | [`M1-workspace-tokens.md`](./milestones/M1-workspace-tokens.md) | **DONE** |
| **E1** | Étape 1 — Le Noyau & Backend Headless Complet (Phases 1.1–1.4) | [`E1-noyau-vrm-mvp.md`](./milestones/E1-noyau-vrm-mvp.md) | **Completed** |
| **E2** | Étape 2 — Interface Graphique MVP Split-Stage & VR (Phases 2.1–2.2) | [`E2-gui-split-stage-mvp.md`](./milestones/E2-gui-split-stage-mvp.md) | **OPEN** |
| **E3** | Étape 3 — Extensions Studio Post-MVP (Phase 3.1) | [`E3-studio-extensions.md`](./milestones/E3-studio-extensions.md) | PLANNED |

---

## Issues Index

| # | Phase | Title | Milestone | File | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **101** | 1.1 | CIELAB Tokens SSOT & Pure VRM Domain Model | E1 | [`101-tokens-and-vrm-domain.md`](./issues/101-tokens-and-vrm-domain.md) | **DONE** |
| **102** | 1.2 | Pure Haskell-Style Core Engine (`vstrem-core`) | E1 | [`102-pure-core-engine.md`](./issues/102-pure-core-engine.md) | **DONE** |
| **103** | 1.3 | IPC, OSC, `vstremctl` CLI, `rmcp` MCP Server & Solarized TUI | E1 | [`103-ipc-cli-tui-mcp.md`](./issues/103-ipc-cli-tui-mcp.md) | **DONE** |
| **104** | 1.4 | Imperative Shell (`wgpu` VRM, Transparent PipeWire `DMA-BUF`, OSC/Rig & `--preview-window`) | E1 | [`104-wgpu-vrm-pipewire-osc.md`](./issues/104-wgpu-vrm-pipewire-osc.md) | **DONE** |
| **201** | 2.1 | Pure 4-Plane MVP UI (`taffy` Split-Stage, `accesskit`, CIELAB Theme & Fluent i18n) | E2 | [`201-ui-4planes-mvp-layout.md`](./issues/201-ui-4planes-mvp-layout.md) | **NEXT** |
| **202** | 2.2 | Thin `egui-wgpu` Split-Stage MVP Painter | E2 | [`202-egui-wgpu-split-stage-mvp.md`](./issues/202-egui-wgpu-split-stage-mvp.md) | OPEN |
| **301** | 3.1 | Post-MVP Advanced Studio Panels | E3 | [`301-advanced-studio-panels.md`](./issues/301-advanced-studio-panels.md) | PLANNED |

---

## Governance & Reference Documents

- **Architecture & Stitch Triage**: [`.agents/architecture.md`](./architecture.md)
- **Master Roadmap**: [`.agents/plans/master-roadmap.md`](./plans/master-roadmap.md)
- **Read-Only Visual Design Reference**: [`.agents/design-ref/stitch/vstrem_design_system.md`](./design-ref/stitch/vstrem_design_system.md)
- **Agent Skills**: [`.agents/skills/`](./skills/)
