# `vstrem` — Master Roadmap (MVP VRM Core-First Strategy)

## Vision

Deliver a working, ultra-lightweight, deterministic 3D VRM VTuber engine for Linux/Wayland (`vstrem`) via a pragmatic **Core-First, GUI-Second** roadmap: ship a complete headless VRM runtime with PipeWire `DMA-BUF` output and a minimal `--preview-window` in **Stage 1**, then layer the strict 4-plane Split-Stage & VR MVP interface (**5 consolidated views**) in **Stage 2**, followed by advanced studio editors in **Stage 3**.

---

## Completed Foundations (Acquis)

| Milestone | Scope | Exit Gate | Status |
| :--- | :--- | :--- | :--- |
| **M0** | Quality Fortress (`garde`, `mise`, `Taskfile`, `deny.toml`, `.agents/` skills & governance) | `garde check` & `task check` green | **DONE** |
| **M1** | Initial Cargo Workspace DAG (11 crates), `vstrem-tokens` CIELAB `LabColor` & `TelemetryTokens`, `vstrem-telemetry` structured `tracing` + `tui-logger` pipeline | `task check` + `vstrem-tokens` 100% mutants | **DONE** |

---

## Stage 1 — Le Noyau & Backend Headless Complet (`E1`)

> **Goal**: Load a real `.vrm` file, execute 100% of the pure Haskell-style core (TDD Red-Green, `proptest`, 100% `cargo-mutants`), pilot it via CLI, Solarized `ratatui`+`tui-logger` TUI, and `rmcp` MCP server, receive OSC/gamepad/CPU screen-color inputs, and render the VRM avatar in `wgpu` to a transparent PipeWire `DMA-BUF` stream (+ minimal raw `--preview-window` with zero complex menus to visually verify the avatar at the end of Stage 1).

| Phase | Issue | Scope | Pure Crates & Mutation Gate | Status |
| :--- | :--- | :--- | :--- | :--- |
| **1.1** | [`101-tokens-and-vrm-domain.md`](../issues/101-tokens-and-vrm-domain.md) | Complete `tokens/*.toml` (CIELAB Solarized Dark/Light + M3E dimensions `48dp`/`64dp`) & `vstrem-tokens` TOML loader; build complete `vstrem-domain` (VRM skeleton/blendshapes/springs, `AvatarState`, `CameraState`, `DomainEvent`, `Effect`, `I18nKey`, bounded newtypes, typed errors). | `vstrem-tokens`, `vstrem-domain` (**100% `cargo-mutants`**) | **DONE** |
| **1.2** | [`102-pure-core-engine.md`](../issues/102-pure-core-engine.md) | Complete Haskell-style `vstrem-core::reduce(state, event) -> (state, SmallVec<[AppEffect; 8]>)` covering all pure subsystems (Physics/CIELAB, Avatar/Camera, Motion/Expressions/Wind, Lighting, Attached Props, Stage FX, Peripheral Rig, VR Pointer Stabilizer). | `vstrem-core` (**100% `cargo-mutants`** + `proptest`) | **DONE** |
| **1.3** | [`103-ipc-cli-tui-mcp.md`](../issues/103-ipc-cli-tui-mcp.md) | `vstrem-ipc` pure OSC (`rosc`), Unix socket IPC & `rmcp` MCP codecs; `vstremctl` CLI + `vstremctl mcp` stdio server; live Solarized `ratatui` + `tui-logger` cockpit (`vstrem --tui` / `vstremctl top`). | `vstrem-ipc` codecs & TUI reducer (**100% `cargo-mutants`**) | **DONE** |
| **1.4** | [`104-wgpu-vrm-pipewire-osc.md`](../issues/104-wgpu-vrm-pipewire-osc.md) | Imperative Shell (`vstrem-adapters`, `vstrem`, `vstrem-camd`): VRM 0.x/1.0 glTF loader, `wgpu` VRM renderer (skinning, blendshapes, MToon/PBR, CIELAB lighting), transparent PipeWire `DMA-BUF` sink, minimal raw `--preview-window`, OSC UDP, `gilrs`/`evdev` rig, CPU screen-color sampler. | `osc_vmc` **100% `cargo-mutants`** + headless `wgpu` E2E (`task check` green) | **DONE** |

---

## Stage 2 — L'Interface Graphique Solarized M3 Expressive & Safe-Stream Staging (`E2`)

> **Goal**: Enforce strict 4-plane separation (`Fond` Fluent i18n / `Mise en page` `taffy` + `accesskit` / `Forme` `vstrem-tokens` + `vstrem-ui-theme` / `Peintre` `wgpu` SDF) and the **Principle of Parsimony** (`DESIGN.md` > `SITE.md` > `tokens/*.toml` > Stitch HTML) to deliver all **6 destinations / 14 views**, **Safe-Stream Staging** (`BroadcastStore<Config>` + Live PiP Monitor), **Kitty-compatible TUI parity**, and **3D Spatial Gizmos**.

| Phase | Issue | Scope | Pure Crates & Mutation Gate | Status |
| :--- | :--- | :--- | :--- | :--- |
| **2.0** | [`200-design-constitution-and-staging-core.md`](../issues/200-design-constitution-and-staging-core.md) | Constitutional alignment (`DESIGN.md` / `SITE.md` / Anti-Overfit Stitch Law & Parsimony), complete `tokens/` + `vstrem-tokens` CIELAB tonal hierarchy & M3E/`Recursive`/spring SSOT, 6-destination / 14-view navigation & domain types (`vstrem-domain`), and generic `BroadcastStore<Config>` Safe-Stream Staging (`vstrem-core`). | `vstrem-tokens`, `vstrem-domain`, `vstrem-core` (**100% `cargo-mutants`**) | **DONE** |
| **2.1** | [`201-atomic-design-primitives.md`](../issues/201-atomic-design-primitives.md) | Atomes, Molécules (`SliderMolecule`, `SegmentedGroupMolecule`), Organismes autonomes (`vstrem-ui-layout`, `vstrem-ui-theme`, `locales/*.ftl`) + Peintre SDF `WGSL` (`egui-wgpu`), zéro page applicative. | `vstrem-ui-layout`, `vstrem-ui-theme` (**100% `cargo-mutants`**) | **DONE** |
| **2.2** | [`202-interactive-storybook-cli.md`](../issues/202-interactive-storybook-cli.md) | Commande `vstrem storybook` / `task storybook` + fixtures déterministes + mode X-Ray VR `56px`. | `task check` vert + `storybook` 100% mutants | **DONE** |
| **2.3** | [`203-pages-batch-a-live-and-avatar.md`](../issues/203-pages-batch-a-live-and-avatar.md) | Coque globale persistante + écrans 01 à 05 (`Live`, `Avatar`) en sandbox. | Composition pure + `100% cargo-mutants` | **DONE** |
| **2.4** | [`204-pages-batch-b-face-and-ambiance.md`](../issues/204-pages-batch-b-face-and-ambiance.md) | Écrans 06 à 11 (`Face`, `Ambiance`) en sandbox. | Composition pure + `100% cargo-mutants` | **DONE** |
| **2.5** | [`205-pages-batch-c-props-and-system-tui.md`](../issues/205-pages-batch-c-props-and-system-tui.md) | Écrans 12 à 14 (`PropsFx`, `System` Terminal Kitty TUI 1:1 avec `--tui`) en sandbox. | Composition pure + `100% cargo-mutants` | **DONE** |
| **2.6** | [`206-backend-live-wiring-and-3d-gizmos.md`](../issues/206-backend-live-wiring-and-3d-gizmos.md) | Branchement sur `crates/vstrem/src/preview*.rs`, `actor.rs`, double passe `wgpu` Live/Staged et Gizmos 3D spatiaux. | `task check` + `100% cargo-mutants` | OPEN |

---

## Stage 3 — Extensions Studio Post-MVP (`E3`)

> **Goal**: Deliver advanced graphical authoring panels from the Stitch reference once the VRM MVP is battle-tested in production streams.

| Phase | Issue | Scope | Gate | Status |
| :--- | :--- | :--- | :--- | :--- |
| **3.1** | [`301-advanced-studio-panels.md`](../issues/301-advanced-studio-panels.md) | Graphical Props & Stage FX alert catalog (`catalogue_alertes`), particle/prop 3D position & angle gizmo (`position_angle_particules`), MToon/PBR shader tuner (`param_tres_shader`), 3D bone adjustment (`ajustement_des_os_3d`), facial tracking mesh calibration (`suivi_facial_maillage`), and custom expression editor (`diteur_d_expression`). | Strict 4-plane compliance + 100% pure-crate mutants | PLANNED |

---

## Explicit Scope Exclusions (SRP)

- **`vstrem_props_fx_sons_dynamique_3d`** & **`vstrem_props_fx_combinaisons_prop_fx_son`**: Permanently excluded from `vstrem`. Audio playback, spatial sound, and audio-visual cue routing belong exclusively to PipeWire / `regied`.

## Execution Rules

1. **Strict Sequential Dependencies**: Complete Stage 1 (`101` -> `102` -> `103` -> `104`) before starting Stage 2 (`201` -> `202`).
2. **TDD & 100% Mutation Gate**: Every pure crate follows Red-Green-Refactor + `proptest` + **0 surviving mutants** (`.agents/skills/tdd-mutants-100/SKILL.md`).
3. **4-Plane Integrity**: Every commit is audited against `.agents/skills/vstrem-4planes/SKILL.md`.
4. **Zero Waivers**: Never weaken `garde-fou.toml`, never hand-edit `garde.lock`, never add `#[allow(...)]`, never bypass Git hooks.
