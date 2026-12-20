# `vstrem` — Agent Governance & Project Dashboard

> **Project**: `vstrem` — Ultra-lightweight 3D VRM VTuber engine for Linux/Wayland with transparent PipeWire `DMA-BUF` output, OSC/gamepad/screen-color inputs, CLI/MCP automation (`vstremctl`), Solarized `ratatui` TUI cockpit, and a 4-plane Split-Stage Desktop/VR GUI.

## Current Status

| Field | Value |
| :--- | :--- |
| **Strategy** | **Core-First MVP VRM** (Stage 1 Headless Core & Runtime -> Stage 2 Split-Stage & VR GUI -> Stage 3 Studio Extensions) |
| **Active Stage / Milestone** | **E3 — Étape 3 : Extensions Studio Post-MVP** (`PLANNED`, **E2 Completed**) |
| **Next Issue to Execute** | [`301-advanced-studio-panels.md`](./issues/301-advanced-studio-panels.md) *(Phase 3.1 — Post-MVP Advanced Studio Panels)* |
| **Completed Foundations** | **M0** (Quality Fortress), **M1** (Workspace DAG & CIELAB Base), **E1** (Headless Core, IPC/CLI/TUI/MCP, `wgpu` VRM, PipeWire), **E2** (4-Plane Solarized M3E Studio, Dual-Pass `wgpu`, 3D Gizmos, GPU Particles, Kitty TUI & `verify:e2e-visual`) |
| **Quality Gate** | `mise exec -- task verify:e2e-visual` (`fmt`, `lint`, `audit`, `nextest`, `storybook:verify`, 14-screen E2E visual dashboard) GREEN |

---

## Session Handoff Protocol (Mandatory for Every AI Session)

Before modifying any file in a new session, every agent MUST:

1. **Read orientation documents**:
   - Root [`AGENTS.md`](../AGENTS.md) (managed guardrails & active thresholds).
   - **Normative ADR Registry**: [`.agents/adr/README.md`](./adr/README.md) (mandatory architectural decisions `0001`–`0007` & anti-workaround rules — authoritative over visual archives).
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
| **E2** | Étape 2 — Interface Graphique Solarized M3E & Safe-Stream Staging (Phases 2.0–2.6) | [`E2-gui-split-stage-mvp.md`](./milestones/E2-gui-split-stage-mvp.md) | **Completed** |
| **E3** | Étape 3 — Extensions Studio Post-MVP (Phase 3.1) | [`E3-studio-extensions.md`](./milestones/E3-studio-extensions.md) | PLANNED |

---

## Issues Index

| # | Phase | Title | Milestone | File | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **101** | 1.1 | CIELAB Tokens SSOT & Pure VRM Domain Model | E1 | [`101-tokens-and-vrm-domain.md`](./issues/101-tokens-and-vrm-domain.md) | **DONE** |
| **102** | 1.2 | Pure Haskell-Style Core Engine (`vstrem-core`) | E1 | [`102-pure-core-engine.md`](./issues/102-pure-core-engine.md) | **DONE** |
| **103** | 1.3 | IPC, OSC, `vstremctl` CLI, `rmcp` MCP Server & Solarized TUI | E1 | [`103-ipc-cli-tui-mcp.md`](./issues/103-ipc-cli-tui-mcp.md) | **DONE** |
| **104** | 1.4 | Imperative Shell (`wgpu` VRM, Transparent PipeWire `DMA-BUF`, OSC/Rig & `--preview-window`) | E1 | [`104-wgpu-vrm-pipewire-osc.md`](./issues/104-wgpu-vrm-pipewire-osc.md) | **DONE** |
| **105** | 1.5 | Low-Latency CPU Face Tracking (`vstrem-camd`) & Unified OSC/VMC Pipeline | E1 | [`105-face-tracking-camd-osc.md`](./issues/105-face-tracking-camd-osc.md) | **DONE** |
| **106** | 1.6 | Lifelike VRCFT v2 (Unified Expressions) & Biological Face Tracking | E1 | [`106-lifelike-vrcft-face-tracking.md`](./issues/106-lifelike-vrcft-face-tracking.md) | **DONE** |
| **200** | 2.0 | Design Constitution, CIELAB/M3E SSOT & Safe-Stream Staging Core | E2 | [`200-design-constitution-and-staging-core.md`](./issues/200-design-constitution-and-staging-core.md) | **DONE** |
| **201** | 2.1 | Primitives de Design Atomique & Peintre SDF `WGSL` | E2 | [`201-atomic-design-primitives.md`](./issues/201-atomic-design-primitives.md) | **DONE** |
| **202** | 2.2 | Storybook CLI Interactif (`vstrem storybook`) & X-Ray VR 56px | E2 | [`202-interactive-storybook-cli.md`](./issues/202-interactive-storybook-cli.md) | **DONE** |
| **203** | 2.3 | Coque Globale & Pages Lot A (Écrans 01 à 05 en Sandbox) | E2 | [`203-pages-batch-a-live-and-avatar.md`](./issues/203-pages-batch-a-live-and-avatar.md) | **DONE** |
| **204** | 2.4 | Pages Lot B — Visage & Ambiance (Écrans 06 à 11 en Sandbox) | E2 | [`204-pages-batch-b-face-and-ambiance.md`](./issues/204-pages-batch-b-face-and-ambiance.md) | **DONE** |
| **205** | 2.5 | Pages Lot C — Props & FX + Système TUI Kitty (Écrans 12 à 14) | E2 | [`205-pages-batch-c-props-and-system-tui.md`](./issues/205-pages-batch-c-props-and-system-tui.md) | **DONE** |
| **205a** | 2.5-A | Honest X-Ray Strict Audit, Visual Diff Tooling & M3 Parity Audit | E2 | [`205a-honest-xray-and-visual-diff.md`](./issues/205a-honest-xray-and-visual-diff.md) | **DONE** |
| **205b1** | 2.5-B1 | Parité M3 Expressive des Fondations, Quarks & Atomes | E2 | [`205b1-m3e-quarks-and-atoms-parity.md`](./issues/205b1-m3e-quarks-and-atoms-parity.md) | **DONE** |
| **205b2** | 2.5-B2 | Composition des molécules M3 Expressive (`02 — Molecules`) | E2 | [`205b2-m3e-molecules-composition.md`](./issues/205b2-m3e-molecules-composition.md) | **DONE** |
| **205b3** | 2.5-B3 | Organismes, Shaders WGSL & Kitty TUI (`03 — Organisms`) | E2 | [`205b3-organisms-wgsl-and-kitty-tui.md`](./issues/205b3-organisms-wgsl-and-kitty-tui.md) | **DONE** |
| **205c** | 2.5-C | Coque Plein Écran à Calques Z, Verrous `ast-grep` & Parité des 14 Écrans | E2 | [`205c-zlayer-shell-and-14-screens-parity.md`](./issues/205c-zlayer-shell-and-14-screens-parity.md) | **DONE** |
| **205d1** | 2.5-D1 | Corrections de Clipping, Anatomie Slider 2 Lignes & Grille 9 Cases (Tiers) | E2 | [`205d1-clipping-fixes-and-thirds-grid.md`](./issues/205d1-clipping-fixes-and-thirds-grid.md) | **DONE** |
| **205d2** | 2.5-D2 | Caps Arrondis CIELAB, Gamut Net & Mini-Pods Jumeaux 80x80 | E2 | [`205d2-cielab-rounded-caps-and-mini-live-pods.md`](./issues/205d2-cielab-rounded-caps-and-mini-live-pods.md) | **DONE** |
| **205d3** | 2.5-D3 | Interactions Dynamiques Live, Ressorts M3E & Télémétrie Storybook | E2 | [`205d3-storybook-live-dynamic-interactions.md`](./issues/205d3-storybook-live-dynamic-interactions.md) | **DONE** |
| **206a** | 2.6-A | Double Passe 3D `wgpu` Zéro-Copie, Contrôles Studio & Harnais E2E Visuel | E2 | [`206a-core-dual-viewport-and-input-e2e.md`](./issues/206a-core-dual-viewport-and-input-e2e.md) | **DONE** |
| **206b** | 2.6-B | Apparence CIELAB, Shaders `MToon`, Physique `SpringBones` & Bibliothèque VRM | E2 | [`206b-appearance-cielab-mtoon-and-physics.md`](./issues/206b-appearance-cielab-mtoon-and-physics.md) | **DONE** |
| **206c** | 2.6-C | Tracking Live OSC/VRCFT, Seuils Fantômes, Offsets d'Os 3D & Rig Périphériques | E2 | [`206c-live-tracking-thresholds-and-rig.md`](./issues/206c-live-tracking-thresholds-and-rig.md) | **DONE** |
| **206d** | 2.6-D | Gizmos 3D Interactifs, Particules GPU, TUI Système & QA Visuelle Finale | E2 | [`206d-3d-gizmos-particles-system-and-final-qa.md`](./issues/206d-3d-gizmos-particles-system-and-final-qa.md) | **DONE** |
| **206** | 2.6 | Branchement Backend Live, Double Passe `wgpu` & Gizmos 3D | E2 | [`206-backend-live-wiring-and-3d-gizmos.md`](./issues/206-backend-live-wiring-and-3d-gizmos.md) | **DONE** |
| **301** | 3.1 | Post-MVP Advanced Studio Panels | E3 | [`301-advanced-studio-panels.md`](./issues/301-advanced-studio-panels.md) | PLANNED |

---

## Governance & Reference Documents

- **Normative ADRs**: [`.agents/adr/README.md`](./adr/README.md) (`0001`–`0007`)
- **Architecture & Stitch Triage**: [`.agents/architecture.md`](./architecture.md)
- **Master Roadmap**: [`.agents/plans/master-roadmap.md`](./plans/master-roadmap.md)
- **Constitutional UI Specs (Visual Reference Archive)**: [`DESIGN.md`](./design-ref/DESIGN.md) & [`SITE.md`](./design-ref/SITE.md)
- **Read-Only Visual Reference Sheets**: [`.agents/design-ref/stitch_vr_vtuber_ui_kit/`](./design-ref/stitch_vr_vtuber_ui_kit/) (`ds-01`, `ds-02`, `ds-03`)
- **Agent Skills**: [`.agents/skills/`](./skills/)
- **Visual UI Inspection Guide**: [`.agents/guides/visual-ui-inspection.md`](./guides/visual-ui-inspection.md)

---

## Interactive Storybook & Visual Verification (`vstrem storybook`)

- **Interactive Explorer**: `mise exec -- task storybook` (supports `-- --filter <id>`, `--theme <dark|light>`, `--lang <fr|en>`, `--xray`, `--app-sandbox`).
  - **Live Interactive Mode (default)**: Hover for `2px` Cyan `VR Focus Halo`, press & hold buttons for `Spring1D` M3E shape morphing (`pill -> 14px`), click `UnambiguousSwitch` for spring thumb animation (`16px -> 24px`), drag or **scroll-wheel** on sliders, `DiscreteNotchedIcon`, `OrbitalDirectionSphere` (`Full` & `Mini 80x80`), `CielabRadialColorPicker` (`L*` ring + `a*b*` disc), and `SpringSpeedCurveEditor` Magenta handles.
  - **TUI Terminal (`03 — Organisms`)**: Click `ALL..ERROR` chips to filter logs; hover over the terminal and type (or `Backspace`) to edit the live search query.
  - **Telemetry Bar & Power Saving**: Bottom `Recursive Mono` bar shows `Last Event`, active spring count, theme, locale, and quick toggles (`Mode: Interactive / Forced`, `Live Wave`, `X-Ray`, `Dark/Light`, `FR/EN`). The `winit` loop uses `ControlFlow::Wait` at rest (0% CPU/GPU) and redraws continuously only while springs are unsettled or the live calibration wave is enabled.
- **Headless CI Audit (`taffy` + `56px` VR X-Ray + Dark/Light + FR/EN)**: `mise exec -- task storybook:verify`.
- **Headless PNG Visual Snapshots**: `mise exec -- task storybook:snapshots` (or `OUT=<dir>` to inspect rendered views as PNGs before committing — see [`.agents/guides/visual-ui-inspection.md`](./guides/visual-ui-inspection.md)).
