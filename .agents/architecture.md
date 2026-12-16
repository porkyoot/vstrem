# `vstrem` — System Architecture Specification

## 1. Architectural Philosophy: Core-First MVP, Functional Core & 4 Planes

`vstrem` is a deterministic, ultra-lightweight 3D VRM VTuber engine for Linux/Wayland. Its engineering strategy follows **Core-First, GUI-Second** delivery:

1. **Stage 1 — Complete Headless Core & Runtime First**: Deliver 100% of the pure Haskell-style simulation core (`vstrem-tokens`, `vstrem-domain`, `vstrem-core`), full control & observability planes (`vstrem-ipc`, `vstremctl` CLI/MCP, `ratatui`/`tui-logger` Solarized TUI), real VRM loading, OSC/gamepad/screen-color adapters, `wgpu` rendering to a transparent PipeWire `DMA-BUF` stream, and a minimal raw `--preview-window` output for visual verification — before building any complex GUI menus.
2. **Stage 2 — 4-Plane Split-Stage & VR MVP GUI**: Layer a strict 4-plane graphical studio (`Fond` Fluent i18n / `Mise en page` `taffy` + `accesskit` / `Forme` `vstrem-tokens` + `vstrem-ui-theme` / `Peintre` `egui-wgpu`) offering **5 consolidated MVP views** ergonomic on both Desktop (`48dp`) and VR (`64dp` + pointer stabilizer).
3. **Stage 3 — Post-MVP Studio Extensions**: Add advanced graphical editors (Props/FX alert catalogs, shader tuning, 3D bone adjustment, facial mesh tracking, expression editor) on top of the already-proven core and MVP shell.

Across all stages, two orthogonal architectural laws remain invariant:

- **Functional Core, Imperative Shell**: All simulation, UI topology, theming, and protocol codecs are 100% pure, deterministic, synchronous Rust crates with zero I/O, zero `async`, and zero system clock access. All OS, GPU, Wayland, PipeWire, OSC UDP, gamepad, and filesystem interactions live exclusively in outer adapter/binary crates.
- **Strict 4-Plane Separation** (see [`.agents/skills/vstrem-4planes/SKILL.md`](./skills/vstrem-4planes/SKILL.md)):
  - **Fond** (`locales/*.ftl`): Fluent i18n dictionaries (`fr-FR.ftl`, `en-US.ftl`). Zero human prose in `.rs`; Rust references `I18nKey` only.
  - **Mise en page** (`vstrem-ui-layout`): Spatial topology (`taffy` 3-column Split-Stage + M3E left vertical `NavRail` with 5 MVP views, Desktop `48dp` / VR `64dp` density modes, pointer stabilizer) and `accesskit` WCAG 2.2 semantics. Zero colors, zero raw pixel literals.
  - **Forme** (`tokens/*.toml` + `vstrem-tokens` + `vstrem-ui-theme`): Solarized palette in **CIELAB `L*a*b*`** and M3E dimensional/shape-morphing tokens as Single Source of Truth. Zero hardcoded `#hex`.
  - **Code / Comportement** (`vstrem-core`): Pure Haskell-style state transition `(AvatarState, DomainEvent) -> (AvatarState, SmallVec<[Effect; N]>)`.

---

## 2. Unidirectional Crate Dependency Graph (Strict DAG)

No cyclic dependencies are permitted (`GF071`). Dependencies flow strictly downward from binaries to pure foundation crates:

```mermaid
flowchart TD
    %% Binaries
    BIN_VSTREM["bin: vstrem (Headless Runtime, --preview-window, TUI, MVP egui-wgpu GUI)"]
    BIN_CTL["bin: vstremctl (CLI + rmcp MCP Server)"]
    BIN_CAMD["bin: vstrem-camd (PipeWire DMA-BUF Daemon)"]

    %% Imperative Shell & I/O Boundary
    ADAPTERS["vstrem-adapters (VRM glTF, wgpu, PipeWire DMA-BUF, OSC, gilrs/evdev, screen color)"]
    TELEMETRY["vstrem-telemetry (tracing, ratatui, tui-logger)"]
    IPC["vstrem-ipc (OSC codec, Unix IPC, rmcp MCP schema)"]

    %% Pure UI Planes (Stage 2)
    UI_THEME["vstrem-ui-theme (CIELAB -> sRGB/wgpu, WCAG contrast)"]
    UI_LAYOUT["vstrem-ui-layout (taffy Split-Stage, 5 MVP Views, accesskit WCAG 2.2)"]

    %% Functional Core & Pure Foundations (Stage 1)
    CORE["vstrem-core (Pure step: State x Event -> State x SmallVec Effect)"]
    DOMAIN["vstrem-domain (VRM Skeleton, AvatarState, Events, Effects, I18nKey, Errors)"]
    TOKENS["vstrem-tokens (CIELAB L*a*b* Solarized & M3E TOML SSOT)"]

    BIN_VSTREM --> ADAPTERS
    BIN_VSTREM --> TELEMETRY
    BIN_VSTREM --> IPC
    BIN_VSTREM --> UI_THEME
    BIN_VSTREM --> UI_LAYOUT
    BIN_VSTREM --> CORE

    BIN_CTL --> IPC
    BIN_CTL --> TELEMETRY
    BIN_CTL --> DOMAIN

    BIN_CAMD --> ADAPTERS
    BIN_CAMD --> TELEMETRY
    BIN_CAMD --> IPC

    ADAPTERS --> CORE
    ADAPTERS --> DOMAIN
    ADAPTERS --> IPC
    ADAPTERS --> UI_THEME
    ADAPTERS --> UI_LAYOUT
    ADAPTERS --> TELEMETRY

    IPC --> DOMAIN
    TELEMETRY --> DOMAIN

    UI_THEME --> TOKENS
    UI_THEME --> DOMAIN

    UI_LAYOUT --> TOKENS
    UI_LAYOUT --> DOMAIN

    CORE --> DOMAIN
    DOMAIN --> TOKENS
```

### Crate Responsibilities & Purity Contract

| Crate | Stage | Layer | Purity | Mutation Gate | Responsibilities |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `vstrem-tokens` | Stage 1 (1.1) | Forme (SSOT) | **100% Pure** | 100% `cargo-mutants` | Parses & validates `tokens/*.toml` (CIELAB `L*a*b*` Solarized palette, M3E spacing/radii/elevation/motion, Desktop `48dp` & VR `64dp` density tokens). |
| `vstrem-domain` | Stage 1 (1.1) | Domain Types | **100% Pure** | 100% `cargo-mutants` | VRM skeleton/blendshape/spring descriptors, `AvatarState`, `CameraState`, `DomainEvent`, `Effect`, `I18nKey`, bounded numeric newtypes, typed errors. |
| `vstrem-core` | Stage 1 (1.2) | Functional Core | **100% Pure** | 100% `cargo-mutants` | Pure `step(state, event) -> (state, SmallVec<[Effect; 8]>)` implementing all 7 avatar subsystems + camera orbit/presets. |
| `vstrem-ipc` | Stage 1 (1.3) | Protocol Codecs | **Pure Codecs + Thin Transport** | 100% on codecs | Bidirectional OSC address mapping, Unix domain socket framing, and `rmcp` MCP tool/resource schemas. |
| `vstrem-telemetry` | Phase 1 + 1.3 | Observability | Thin Shell | Pure ring/reducer 100% | Structured `tracing` subscribers, hot reload, Solarized `ratatui` + `tui-logger` live cockpit. |
| `vstrem-adapters` | Stage 1 (1.4) | Imperative Shell | I/O & GPU | Integration | VRM 0.x/1.0 glTF loader, `wgpu` renderer (MToon/PBR), transparent PipeWire `DMA-BUF` sink, minimal `--preview-window`, OSC UDP, `gilrs`/`evdev`, CPU screen-color sampler. |
| `vstrem-ui-layout` | Stage 2 (2.1) | Mise en page | **100% Pure** | 100% `cargo-mutants` | Pure `taffy` 3-column Split-Stage topology, M3E `NavRail` (5 MVP views), Desktop `48dp`/VR `64dp` density + pointer stabilizer, `accesskit` WCAG 2.2 tree. Zero colors/pixels. |
| `vstrem-ui-theme` | Stage 2 (2.1) | Forme (Resolver) | **100% Pure** | 100% `cargo-mutants` | CIELAB `L*a*b*` -> linear sRGB / `wgpu` conversion, Solarized Dark/Light/High-Contrast themes, M3E shape morphing (`16px` -> `9999px`), WCAG contrast proofs. |
| `bin: vstrem` | Stage 1.4 + 2.2 | Application | Composition Root | E2E / Smoke | Wires core loop, adapters, headless PipeWire mode, `--preview-window` (Stage 1.4), TUI cockpit, and `egui-wgpu` Split-Stage painter (Stage 2.2). |
| `bin: vstremctl` | Stage 1 (1.3) | CLI / MCP | Composition Root | CLI / MCP Tests | Scriptable CLI controller and `rmcp` stdio MCP server communicating with `vstrem` over Unix IPC. |
| `bin: vstrem-camd` | Stage 1 (1.4) | Camera Daemon | Composition Root | Integration | Lightweight PipeWire virtual camera producer exporting transparent GPU `DMA-BUF` frames directly to OBS/Wayland apps. |

---

## 3. The 7 Pure Avatar Subsystems (`vstrem-core`)

Every frame tick or external command enters `vstrem-core::step` as a `DomainEvent` carrying an explicit monotonic `DeltaTime` (never `Instant::now()`). The core deterministically updates the 7 subsystems (plus camera framing/orbit):

1. **Pose, Respiration & Camera (`pose`)**: Procedural breathing cycle, idle micro-sway, head look-at clamping, pose preset blending, plus camera aspect-ratio framing, orbit/zoom, and camera presets.
2. **Expressions, Auto-Blink & Winks (`expression`)**: VRM expression blendshape weights (`happy`, `angry`, `sad`, `relaxed`, `surprised`, visemes) clamped to `[0.0, 1.0]`, deterministic seeded-PRNG auto-blink scheduler, and left/right wink overrides.
3. **Wind & SpringBones (`spring`)**: Pure Verlet / spring-damper solver for VRM SpringBone chains (hair, ears, ribbons, clothing), directional wind + deterministic gust turbulence, gravity & colliders, `proptest`-verified zero `NaN`/`Inf`.
4. **CIELAB Lighting (`lighting`)**: Key, fill, rim, and ambient lights parameterized exclusively in **CIELAB `L*a*b*`**, including live screen-dominant color adaptation without muddy RGB interpolation.
5. **Attached Props (`props`)**: Bone-anchored 3D props with deterministic visibility toggles, slot conflict rules, local transforms, and optional spring lag (headless/CLI/OSC controllable from Stage 1; graphical editor in Stage 3).
6. **Autonomous Stage FX Alerts (`stage_fx`)**: Event-driven visual alerts (confetti, floating emotes, spotlight sweep, particles) with strict entity budget caps and deterministic TTL expiration (headless/CLI/OSC controllable from Stage 1; graphical catalog in Stage 3).
7. **Peripheral Rig (`peripheral_rig`)**: Pure mapping from normalized gamepad (`gilrs`) / keyboard-mouse (`evdev`) state to avatar hand/finger/arm poses and desk prop animation.

---

## 4. MVP Split-Stage GUI & Atomic Design Stitch Reference (`.agents/design-ref/stitch/`)

The interactive Atomic Design Stitch reference stored in `.agents/design-ref/stitch/` (`index.html`, `workbench.html`, `components/{atoms,molecules,organisms}.html`, `tokens/tokens.css`, and `vstrem_design_system.md`) is a **self-contained, read-only visual & ergonomic specification** built on Material Design 3 Foundations / XR Orbiters and *Design for Ducks* UI/UX principles. It is deliberately kept outside `Code`, `Forme`, and `Asset` runtime directories so HTML/CSS/JS prototypes never enter Cargo builds, Rust/TOML/YAML linters, or `garde check` quality gates (and `garde.lock` / `garde-fou.toml` are never altered to accommodate them).

To eliminate all redundancies and toolbar clipping from the original 17 Stitch screens while honoring strict SRP, the studio UI uses a **Zero-Clipping 3-Column Split-Stage** (`104dp`/`112dp` left `NavRail` -> collapsible `InspectorDrawer` with progressive-disclosure `SubTabBar` -> `StageWorkspace` with **Clean VR Orbiters**: 1 Top Pipeline Status Pill + 1 Bottom Unified Camera Orbiter hidden on 2D logs, zero duplicate `DMA-BUF` PiP, and zero Inspector-echo bottom docks):

### 4.1. Consolidated 5-View Split-Stage MVP (Stage 2 — Phases 2.1 & 2.2)

Layout follows the **3-Column Split-Stage** supporting Desktop (`48dp` targets, `104dp` rail) and VR Comfort (`64dp` targets, `112dp` rail + `8dp` pointer stabilizer) ergonomics:

| MVP View (`NavRail` #) | View Name | Stitch Reference Route (`index.html`) | MVP Capabilities |
| :--- | :--- | :--- | :--- |
| **1** | **Direct & Caméra** | `?nav=direct` + Unified Bottom Camera Orbiter | PipeWire `DMA-BUF` live toggle/metrics, quick expression/FX pads, emergency Stop FX & Recenter, `16:9`/`9:16`/`1:1`/`4:3` container-query framing guides, click-drag orbit & Unified Camera Presets Orbiter. |
| **2** | **Avatar & Tracking** | `?nav=avatar&tab=models\|osc\|physics` | VRM model switcher & `.vrm` import, OSC/VMC tracking status & Kalman smoothing, gamepad/keyboard desk rig status, SpringBone chain toggles & stiffness/drag/gravity sliders. |
| **3** | **Visage & Expressions** | `?nav=visage&tab=expr` | Emotion presets & left/right winks, live vs. threshold blendshape bars, deterministic auto-blink cadence, Eye LookAt toggle. |
| **4** | **Ambiance** | `?nav=ambiance&tab=light\|wind` *(deduplicated)* | CIELAB `L*a*b*` dynamic lighting (`Key`/`Fill`/`Rim` + CPU screen-dominant color sync) and 2D Polar Wind Radar (`direction`, `force`, `turbulence`). |
| **5** | **Système & Logs** | `?nav=systeme` *(2D stage, camera orbiter hidden)* | 2×2 FPS / frame-pacing / port telemetry, Desktop (`48dp`) / VR Comfort (`64dp`) density toggle, Solarized Dark/Light theme & `fr-FR`/`en-US` locale switches, full-stage filterable 2D log console. |

### 4.2. Post-MVP Studio Extensions (Stage 3 — Phase 3.1)

Unlocked via progressive disclosure (`Props & FX` NavRail destination + `Avatar` / `Visage` studio sub-tabs):

| Stitch Reference Route (`index.html`) | Target Feature (Stage 3.1) |
| :--- | :--- |
| `?nav=props&tab=catalog` | Graphical bone-anchored Props & autonomous Stage FX alert catalog (`24dp` check-token cards, zero `9999px` multi-line corner clipping). |
| `?nav=props&tab=gizmo` | Complete 3-axis (`X`/`Y`/`Z`) prop transform gizmo (`Move`/`Rotate`/`Scale`) and particle emitter tuning. |
| `?nav=avatar&tab=studio` | Symmetric 3D humanoid bone Euler offset panel + VRM MToon / PBR material shader inspector (`Emission`, `Fresnel Rim`, `Cel-Shading Step`). |
| `?nav=visage&tab=mesh` | 468-pt facial tracking mesh zone toggles, confidence readout, and neutral pose calibration overlay. |
| `?nav=visage&tab=editor` | Custom blendshape curve, `Additive`/`Multiply` blend mode, and transition speed editor. |

### 4.3. Explicit SRP Exclusions (Permanently Removed from Stitch & `vstrem`)

| Removed Legacy Stitch Screen | Disposition & Rationale (SRP) |
| :--- | :--- |
| `vstrem_props_fx_sons_dynamique_3d` | **DELETED / EXCLUDED** — 3D audio playback and sound effects belong exclusively to PipeWire / `regied`, never to the visual avatar engine `vstrem`. |
| `vstrem_props_fx_combinaisons_prop_fx_son` | **DELETED / EXCLUDED** — Audio-visual sound routing and cue combinations are orchestrated externally via PipeWire / `regied` (triggered over OSC/IPC/MCP). |

---

## 5. Instrumentation (`tracing` + TUI) & Automation (`vstremctl` CLI / MCP)

- **Structured Observability (`vstrem-telemetry`)**:
  - `tracing` spans around frame ticks, subsystem updates, GPU submissions, PipeWire DMA-BUF exports, and OSC/IPC commands.
  - Solarized interactive **`ratatui` + `tui-logger`** cockpit (`vstrem --tui` or `vstremctl top`) delivering live frame pacing, subsystem timings, active Stage FX count, OSC/IPC event stream, and filterable log levels from Stage 1.3 onward.
- **Control Plane (`vstrem-ipc` & `vstremctl`)**:
  - **OSC over UDP (`rosc`)**: low-latency external triggers (Stream Deck, TouchOSC, OBS, `regied`) decoded into pure `DomainEvent`s.
  - **`vstremctl` CLI**: scriptable subcommands (`load`, `camera`, `pose`, `expr`, `wind`, `light`, `prop`, `fx`, `rig`, `status`, `top`) over a local Unix domain socket.
  - **`vstremctl mcp` (`rmcp`)**: stdio Model Context Protocol (MCP) server exposing typed tools and read-only state resources through the exact same `DomainEvent` pipeline.
