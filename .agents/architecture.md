# `vstrem` — System Architecture Specification

## 0. Normative Authority (Mandatory Session Start)

Before modifying any code, token, or schema, every agent MUST read the Architecture Decision Records in [`.agents/adr/README.md`](./adr/README.md) (`ADR-0001`–`ADR-0007`). In case of any divergence between visual reference archives (`.agents/design-ref/`) and `.agents/architecture.md` or `.agents/adr/*`, `.agents/architecture.md` and `.agents/adr/*` are authoritative.

## 1. Architectural Philosophy: Core-First MVP, Functional Core & 4 Planes

`vstrem` is a deterministic, ultra-lightweight 3D VRM VTuber engine for Linux/Wayland. Its engineering strategy follows **Core-First, GUI-Second** delivery:

1. **Stage 1 — Complete Headless Core & Runtime First**: Deliver 100% of the pure Haskell-style simulation core (`vstrem-tokens`, `vstrem-domain`, `vstrem-core`), full control & observability planes (`vstrem-ipc`, `vstremctl` CLI/MCP, `ratatui`/`tui-logger` Solarized TUI), real VRM loading, OSC/gamepad/screen-color adapters, `wgpu` rendering to a transparent PipeWire `DMA-BUF` stream, and a minimal raw `--preview-window` output for visual verification — before building any complex GUI menus.
2. **Stage 2 — 4-Plane Solarized M3 Expressive GUI & Safe-Stream Staging**: Layer a strict 4-plane graphical studio (`Fond` Fluent i18n / `Mise en page` `taffy` + `accesskit` / `Forme` `vstrem-tokens` + `vstrem-ui-theme` / `Peintre` `wgpu` SDF) governed by [`DESIGN.md`](./design-ref/DESIGN.md) and [`SITE.md`](./design-ref/SITE.md), offering **6 primary destinations / 14 logical views** with **Safe-Stream Staging** (`BroadcastStore<Config>` + Live PiP Monitor) and **Kitty-compatible TUI parity**, ergonomic on both Desktop and VR (`56px` min hit target + `64px` floating toolbars).
3. **Stage 3 — Post-MVP Studio Extensions**: Advanced authoring plugins, OpenXR multi-overlay ergonomics, and extended community ecosystems on top of the proven core and 4-plane studio.

Across all stages, three orthogonal architectural laws remain invariant:

- **Functional Core, Imperative Shell**: All simulation, Safe-Stream Staging (`BroadcastStore<Config>`), UI topology, theming, and protocol codecs are 100% pure, deterministic, synchronous Rust crates with zero I/O, zero `async`, and zero system clock access. All OS, GPU, Wayland, PipeWire, OSC UDP, gamepad, and filesystem interactions live exclusively in outer adapter/binary crates.
- **Strict 4-Plane Separation** (see [`.agents/skills/vstrem-4planes/SKILL.md`](./skills/vstrem-4planes/SKILL.md)):
  - **Fond** (`locales/*.ftl`): Fluent i18n dictionaries (`fr-FR.ftl`, `en-US.ftl`). Zero human prose in `.rs`; Rust references `I18nKey` only.
  - **Mise en page** (`vstrem-ui-layout`): Pure declarative spatial topology (`taffy` + `88px` left `NavRail` + collapsible `320px`/`430px` `SupportingInspector` + Stage/TUI workspace, `56px` VR min hit targets) and `accesskit` WCAG 2.2 semantics. Zero colors, zero raw pixel literals.
  - **Forme** (`tokens/*.toml` + `vstrem-tokens` + `vstrem-ui-theme`): Solarized Dark/Light palette in **CIELAB `L*a*b*`** with tonal elevation (zero drop shadows), single variable font `Recursive` (`ui_casual` / `telemetry_mono`), and M3E dimensional/shape-morphing/spring tokens as Single Source of Truth. Zero hardcoded `#hex`.
  - **Code / Comportement** (`vstrem-core`): Pure Haskell-style state transition `(State, Event) -> (State, SmallVec<[Effect; N]>)` plus generic `BroadcastStore<Config>` separating `live` (PipeWire `DMA-BUF` + Live PiP) from `staged` (sandbox edits).
- **Loi d'Anti-Overfit Stitch & Principe de Parcimonie (Rasoir d'Ockham)**:
  - **Hiérarchie de vérité stricte** : `.agents/adr/*` & `.agents/architecture.md` > `DESIGN.md` ([`DESIGN.md`](./design-ref/DESIGN.md)) > `SITE.md` ([`SITE.md`](./design-ref/SITE.md)) > `tokens/*.toml` > `stitch_vr_vtuber_ui_kit/*.html`.
  - Le HTML généré par Google Stitch contient du bruit, des redondances et de petites incohérences visuelles : il sert UNIQUEMENT d'inspiration d'esprit et de composition générale. **Interdiction formelle** de sur-apprendre (*overfit*) ses valeurs en pixels arbitraires, ses duplications DOM ou ses styles inline.
  - **Principe de Parcimonie (Rasoir d'Ockham)** : Le code UI doit maximiser la réutilisation par composition algébrique. Un écran ne contient jamais de logique de rendu ni de géométrie ad-hoc : ce n'est qu'une description déclarative pure assemblant un jeu minimal et fini d'Atomes, Molécules et Organismes paramétriques.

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
    ADAPTERS["vstrem-adapters (wgpu, PipeWire DMA-BUF, OSC UDP, gilrs/evdev, screen color, VRM fs wrapper)"]
    TELEMETRY["vstrem-telemetry (tracing, ratatui, tui-logger)"]
    IPC["vstrem-ipc (Unified OSC/VMC/VRCFT codecs, Unix IPC, rmcp MCP schema)"]
    VRM["vstrem-vrm (Pure VRM 0.x/1.0 glTF parser & bounds validator)"]

    %% Pure UI Planes (Stage 2)
    UI_THEME["vstrem-ui-theme (CIELAB -> sRGB/wgpu, WCAG contrast)"]
    UI_LAYOUT["vstrem-ui-layout (taffy Split-Stage, 5 MVP Views, accesskit WCAG 2.2)"]
    I18N["vstrem-i18n (Plane 1 Fond: O(1) I18nKey macro, FluentLocalizer, locales/*.ftl)"]

    %% Functional Core & Pure Foundations (Stage 1)
    CORE["vstrem-core (Pure step: State x Event -> State x SmallVec Effect)"]
    DOMAIN["vstrem-domain (VRM Skeleton, AvatarState, Events, Effects, TelemetryEvent, Errors)"]
    TOKENS["vstrem-tokens (CIELAB L*a*b* Solarized & M3E TOML SSOT)"]

    BIN_VSTREM --> ADAPTERS
    BIN_VSTREM --> TELEMETRY
    BIN_VSTREM --> IPC
    BIN_VSTREM --> UI_THEME
    BIN_VSTREM --> UI_LAYOUT
    BIN_VSTREM --> I18N
    BIN_VSTREM --> CORE

    BIN_CTL --> IPC
    BIN_CTL --> TELEMETRY
    BIN_CTL --> DOMAIN

    BIN_CAMD --> TELEMETRY
    BIN_CAMD --> IPC
    BIN_CAMD --> CORE

    ADAPTERS --> CORE
    ADAPTERS --> DOMAIN
    ADAPTERS --> I18N
    ADAPTERS --> IPC
    ADAPTERS --> VRM
    ADAPTERS --> UI_THEME
    ADAPTERS --> UI_LAYOUT
    ADAPTERS --> TELEMETRY

    VRM --> DOMAIN
    VRM --> TOKENS

    IPC --> DOMAIN
    IPC --> TOKENS
    TELEMETRY --> DOMAIN

    UI_THEME --> TOKENS
    UI_THEME --> DOMAIN
    UI_THEME --> I18N

    UI_LAYOUT --> TOKENS
    UI_LAYOUT --> DOMAIN
    UI_LAYOUT --> I18N

    I18N --> DOMAIN
    CORE --> DOMAIN
    DOMAIN --> TOKENS
```

### Crate Responsibilities & Purity Contract

| Crate | Stage | Layer | Purity | Mutation Gate | Responsibilities |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `vstrem-tokens` | Stage 1 (1.1) | Forme (SSOT) | **100% Pure** | 100% `cargo-mutants` | Parses & validates `tokens/*.toml` (CIELAB `L*a*b*` Solarized palette, M3E spacing/radii/elevation/motion, Desktop `48dp` & VR `64dp` density tokens). |
| `vstrem-domain` | Stage 1 (1.1) | Domain Types | **100% Pure** | 100% `cargo-mutants` | VRM skeleton/blendshape/spring descriptors, `AvatarState`, `CameraState`, `DomainEvent`, `Effect`, `TelemetryEvent`, bounded numeric newtypes, typed errors. |
| `vstrem-i18n` | Stage 1/2 | Fond (Plane 1) | **100% Pure** | 100% `cargo-mutants` | Macro-generated `O(1)` `I18nKey` enums, `UiLocale`, `FluentLocalizer` (static + `format_with_args`), `TelemetryEvent -> I18nKey` projection, and `locales/*.ftl` parity gate. |
| `vstrem-core` | Stage 1 (1.2) | Functional Core | **100% Pure** | 100% `cargo-mutants` | Pure `step(state, event) -> (state, SmallVec<[Effect; 8]>)` implementing all 7 avatar subsystems + camera orbit/presets. |
| `vstrem-ipc` | Stage 1 (1.3) | Protocol Codecs | **Pure Codecs + Thin Transport** | 100% on codecs | Bidirectional `/vstrem/*`, VMC & VRCFT v2 OSC codecs, persistent `IpcClient` Unix domain socket framing (`GetTelemetryFeed`, `StageCommit`, `StageDiscard`, `StudioNavigate`), and `rmcp` MCP tool/resource schemas. |
| `vstrem-vrm` | Stage 1 (1.4) | VRM Parser | **100% Pure** | 100% `cargo-mutants` | Pure VRM 0.x/1.0 glTF container parser (`bytes -> Result<LoadedVrmAsset, VrmError>`) with strict GPU/skeleton bounds validation. |
| `vstrem-telemetry` | Phase 1 + 1.3 | Observability | Thin Shell | Pure ring/reducer 100% | Structured `tracing` subscribers, `DaemonLogRing` + `DaemonLogLayer` (512 scrubbed entries with monotonic `seq`), hot reload, Solarized `ratatui` cockpit (`render_dashboard_with_logs`). |
| `vstrem-adapters` | Stage 1 (1.4) | Imperative Shell | I/O & GPU | Integration | Thin VRM file-read wrapper, `wgpu` renderer (MToon/PBR + `.wgsl`), transparent PipeWire `DMA-BUF` sink, minimal `--preview-window`, `ui_painter` (`ViewportTextures` + SDF), OSC UDP, `gilrs`/`evdev`, CPU screen-color sampler. |
| `vstrem-ui-layout` | Stage 2 (2.1) | Mise en page | **100% Pure** | 100% `cargo-mutants` | Pure `taffy` Atomic Design hierarchy (`atoms -> molecules -> organisms -> templates/ -> pages/` with `StudioViewProps` decoupled from Storybook), M3E `NavRail` (6 destinations / 14 views), Desktop `48dp`/VR `64dp` density, `accesskit` WCAG 2.2 tree, and `audit_layout_strict`. Zero colors/pixels. |
| `vstrem-ui-theme` | Stage 2 (2.1) | Forme (Resolver) | **100% Pure** | 100% `cargo-mutants` | CIELAB `L*a*b*` -> linear sRGB / `wgpu` conversion, Solarized Dark/Light/High-Contrast themes, M3E shape morphing (`16px` -> `9999px`), WCAG contrast proofs. |
| `bin: vstrem` | Stage 1.4 + 2.6 | Application | Composition Root | E2E / Smoke | `HeadlessActor` backed by `BroadcastStore<AppState>` (live/staged + real-time tracking propagation), persistent multi-request Unix IPC server, `--preview-window`, `--studio` (full 14-screen `egui-wgpu` + `VrmRenderer` dual-pass GUI), and `storybook` (`--app-sandbox` sharing `studio_events`). |
| `bin: vstremctl` | Stage 1 (1.3) | CLI / MCP | Composition Root | CLI / MCP Tests | Scriptable CLI controller, persistent `IpcClient` `tui` streaming real daemon logs via `GetTelemetryFeed` (with scrubbed export), and `rmcp` stdio MCP server. |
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

## 4. Constitutional UI Architecture (`DESIGN.md` & `SITE.md` — 6 Destinations / 14 Views)

The interface is governed strictly by the truth hierarchy **`DESIGN.md` > `SITE.md` > `tokens/*.toml` > Stitch HTML** (`.agents/design-ref/stitch_vr_vtuber_ui_kit/`). The Stitch sheets (`ds-01` Component Sheet, `ds-02` Spatial 3D & CIELAB Sheet, `ds-03` System / Staging / TUI Sheet) remain read-only outside `Code`, `Forme`, and `Asset` runtime directories.

### 4.1. Global Persistent Shell & Safe-Stream Staging (`BroadcastStore<Config>`)

- **Far-Left M3 Navigation Rail (`88px` width)**: Top *Virtual Camera* master toggle (Secondary Green) + *Inspector Collapse* button; Center **6 primary destinations**; Bottom *Solarized Dark <-> Solarized Light* theme switch.
- **Safe-Stream Staging (`BroadcastStore<Config>` in `vstrem-core`)**:
  - Separates `live: Config` (broadcasted over PipeWire `DMA-BUF` and displayed in the bottom-right **Live Stream PiP Monitor**) from `staged: Config` (sandbox edited in all views except `Live`).
  - Direct actions in `Live` mutate `live` and synchronize `staged`.
  - Edits in `Avatar`, `Face`, `Ambiance`, `PropsFx`, and `System` mutate `staged` only; `staged_diff_count() > 0` surfaces the floating **Staging Commit Bar** (`DiscardDraft` / `CommitToLive`).

### 4.2. Complete 6-Destination / 14-View Sitemap (`SITE.md`)

| Destination (`NavDestination`) | Sub-Views (14 Logical Screens) | Stage & Organisms |
| :--- | :--- | :--- |
| **1. `Live`** | `LiveStudio` (`screen-01`) | Direct on-air Free-Ratio Crop Viewport (`21:9`..`9:16` notched slider), 4 floating HUD pods (Env Pod, Telemetry Chip, Camera Toolbar, Aspect Ratio Toolbar). |
| **2. `Avatar`** | `Library`, `OscKalman`, `BoneOffsets`, `SpringBones` (`screen-02`..`05`) | Pedestal Turntable, X-Ray Armature Skeleton, 3D Spherical Rotation Gizmo (`L <-> R` mirror symmetry), SpringBone Capsules & Colliders + Staging Bar + Live PiP. |
| **3. `Face`** | `CameraThresholds`, `EyesBlink`, `TransitionsSpring` (`screen-06`..`08`) | Live Webcam 3D Wireframe Mesh + Ghost-Threshold Comparator Sliders (`>=`/`<=`), Close-Up Gaze/Blink Stage, M3 Spring/Speed Curve Editor + Staging Bar + Live PiP. |
| **4. `Ambiance`** | `Wind`, `CielabLighting`, `MToonShader` (`screen-09`..`11`) | Orbital Direction Sphere + Wind Streamlines, Perceptual CIELAB Radial Color Picker (`L*` ring + `a*b*` disc), MToon Sharp Rim Tip / Toon Shadow / Emission Inspector + Staging Bar + Live PiP. |
| **5. `PropsFx`** | `PropsAnchors`, `ParticleFxCreator` (`screen-12`..`13`) | 3D Move+Scale Gizmo on VRM Bone Sockets, 3-Module Compact Particle FX Synthesizer (Emission, Motion/Forces, CIELAB Color & Size Over Time) + Staging Bar + Live PiP. |
| **6. `System`** | `TelemetryTui` (`screen-14`) | **Zero 3D viewport**: Left System Inspector (`430px`, Frame Time, PipeWire/DMA-BUF/IPC, OSC Ports, VRM Safeguards) + Full-Screen **Kitty-Compatible CLI/TUI Terminal** (`Base03`, `Recursive Mono`) + Staging Bar + Live PiP. |

### 4.3. Explicit SRP Exclusions (Permanently Excluded from `vstrem`)

| Excluded Capability | Disposition & Rationale (SRP) |
| :--- | :--- |
| 3D audio playback & spatial sound effects | **EXCLUDED** — Audio playback and spatial sound belong exclusively to PipeWire / `regied`, never to the visual avatar engine `vstrem`. |
| Audio-visual sound routing & cue combinations | **EXCLUDED** — Orchestrated externally via PipeWire / `regied` (triggered over OSC/IPC/MCP). |

---

## 5. Instrumentation (`tracing` + TUI) & Automation (`vstremctl` CLI / MCP)

- **Structured Observability (`vstrem-telemetry`)**:
  - `tracing` spans around frame ticks, subsystem updates, GPU submissions, PipeWire DMA-BUF exports, and OSC/IPC commands.
  - Solarized interactive **`ratatui` + `tui-logger`** cockpit (`vstrem --tui` or `vstremctl top`) delivering live frame pacing, subsystem timings, active Stage FX count, OSC/IPC event stream, and filterable log levels from Stage 1.3 onward.
- **Control Plane (`vstrem-ipc` & `vstremctl`)**:
  - **OSC over UDP (`rosc`)**: low-latency external triggers (Stream Deck, TouchOSC, OBS, `regied`) decoded into pure `DomainEvent`s.
  - **`vstremctl` CLI**: scriptable subcommands (`load`, `camera`, `pose`, `expr`, `wind`, `light`, `prop`, `fx`, `rig`, `status`, `top`) over a local Unix domain socket.
  - **`vstremctl mcp` (`rmcp`)**: stdio Model Context Protocol (MCP) server exposing typed tools and read-only state resources through the exact same `DomainEvent` pipeline.
