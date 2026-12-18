---
name: vstrem-4planes
description: Enforce strict 4-plane architectural separation in vstrem across Fond (Fluent i18n), Mise en page (M3E Nav-Rail layout + accesskit WCAG 2.2), Forme (CIELAB L*a*b* Solarized tokens), and Code/Comportement (pure Functional Core). Use whenever creating or reviewing UI, tokens, locales, or core domain crates in vstrem.
---

# `vstrem` 4-Plane Separation Architecture

Every module in `vstrem` belongs to **one and only one** architectural plane. Crossing plane boundaries is a structural defect and must be rejected at review and static-analysis time (`garde check`).

## 0. Loi d'Anti-Overfit Stitch & Principe de Parcimonie (Rasoir d'Ockham)

- **Hiérarchie de vérité stricte** :
  `.agents/adr/*` & `.agents/architecture.md` > `DESIGN.md` (`.agents/design-ref/DESIGN.md`) > `SITE.md` (`.agents/design-ref/SITE.md`) > `tokens/*.toml` > `stitch_vr_vtuber_ui_kit/*.html`.
- **Interdiction d'overfit Stitch** : Le HTML généré par Google Stitch contient du bruit, des redondances et de petites incohérences visuelles ; il sert **uniquement** d'inspiration d'esprit et de composition générale. Il est **formellement interdit** de copier ses valeurs en pixels arbitraires, ses duplications DOM ou ses styles inline.
- **Principe de Parcimonie (Rasoir d'Ockham)** : Le code UI doit maximiser la réutilisation par composition algébrique. Un écran ne contient jamais de logique de rendu ni de géométrie ad-hoc : ce n'est qu'une description déclarative pure assemblant un jeu minimal et fini d'Atomes, Molécules et Organismes paramétriques.

## 1. Plane 1 — Fond (Content & i18n)

- **Location**: `locales/*.ftl` (Project Fluent syntax, e.g., `locales/en-US.ftl`, `locales/fr-FR.ftl`) + `crates/vstrem-i18n` (`O(1)` `I18nKey`, `FluentLocalizer`, `TelemetryEvent -> I18nKey` projection).
- **Rust interface**: strongly typed `I18nKey` enum in `vstrem-i18n` (and `vstrem-domain` / `vstrem-ui-layout` without pulling UI/OS dependencies into `vstrem-core`).
- **Invariants**:
  - **Zero human-readable prose** inside `.rs` files (labels, button captions, tooltips, error explanations, accessible names).
  - 100% key symmetry across all locale `.ftl` files (`GF062`).
  - Zero markup/HTML/ANSI escape codes inside `.ftl` values.
  - Every interactive widget's visible label and `accesskit` accessible name resolves from an `I18nKey`.

## 2. Plane 2 — Mise en page (Spatial Topology & Accessibility)

- **Location**: `crates/vstrem-ui-layout`.
- **Responsibilities**:
  - Pure declarative layout tree describing the Material Design 3 Expressive (M3E) shell (`DESIGN.md` & `SITE.md`):
    - Persistent left **`NavRail` (`88px`)** serving the **6 destinations / 14 logical views** (`Live`, `Avatar`, `Face`, `Ambiance`, `Props & FX`, `System`), plus top Virtual Camera / Inspector Collapse and bottom Solarized Dark/Light toggle.
    - Collapsible **`SupportingInspector`** (`320px` compact / `430px` standard), **Safe-Stream Staging Commit Bar**, and draggable **Live Stream PiP Monitor** on all staged views.
    - Semantic regions, navigation landmarks, focus order, keyboard shortcuts, and responsive breakpoints.
  - **WCAG 2.2 AA/AAA semantics via `accesskit`**:
    - Every node carries an explicit `accesskit::Role`, `I18nKey` accessible name/description, live-region politeness where dynamic, and state flags (selected, expanded, disabled, range min/max/value).
    - Minimum VR hit-target height >= `56px` (`64px` floating toolbars), referenced exclusively via semantic tokens from `vstrem-tokens`, never raw pixels.
- **Invariants**:
  - **Zero colors** (no RGB, no hex, no Lab values — only semantic role identifiers like `SurfaceRole::NavRail`).
  - **Zero raw pixel numbers** (all spacing, radii, and elevation reference semantic size/density tokens from `vstrem-tokens`).
  - **Zero I/O, zero GPU/windowing dependencies**: `vstrem-ui-layout` produces pure, diffable layout/accessibility trees testable headlessly.
  - **Exhaustive `LayoutNode` traversal & `audit_layout_strict`**: every visitor (`Container`, `Box`, `TonalInspectorCard`, etc.) indexes `BTreeMap<WidgetId, &LayoutNode>` in a single pass, `pages`/`templates` stay outside `storybook/`, and `audit_layout_strict` must pass with **0 violations** in both `fr-FR` and `en-US`.

## 3. Plane 3 — Forme (Visual Tokens & Theme)

- **Location**: `tokens/*.toml` (Single Source of Truth) + `crates/vstrem-tokens` + `crates/vstrem-ui-theme`.
- **Responsibilities**:
  - **Solarized palette in CIELAB (`L*a*b*`)** color space (`L*` in `[0.0, 100.0]`, `a*`, `b*`) as the sole canonical chromatic source.
  - Deterministic, pure conversion from CIELAB `L*a*b*` -> linear sRGB / `wgpu` surface color space (and WCAG contrast ratio / APCA verification at build/test time).
  - M3E dimensional tokens: spacing scale, corner radii, elevation levels, typography scale, motion/spring curves (expressive damping & stiffness).
- **Invariants**:
  - **Zero hardcoded hexadecimal colors** (`#RRGGBB`) in Rust code or UI components.
  - All color contrast pairs (foreground on surface, focus indicator on surface) are verified by automated property/unit tests against WCAG 2.2 contrast thresholds (4.5:1 text, 3:1 UI/focus).
  - Theme switching (Solarized Dark / Solarized Light / High Contrast) is a pure function `ThemeMode -> ResolvedTheme`.

## 4. Plane 4 — Code / Comportement (Functional Core)

- **Location**: `crates/vstrem-core` (and pure types in `crates/vstrem-domain`).
- **Signature**: Haskell-style pure state transition:
  ```rust
  pub fn step(state: &AvatarState, event: DomainEvent) -> (AvatarState, SmallVec<[Effect; 8]>)
  ```
- **Responsibilities**:
  - Pure deterministic simulation of the 7 avatar subsystems:
    1. Pose / Respiration
    2. Expressions / Auto-Blink / Winks
    3. Wind / SpringBones
    4. CIELAB Lighting
    5. Attached Props
    6. Autonomous Stage FX Alerts (particles & animated props)
    7. Peripheral Rig (gamepad / keyboard-mouse)
- **Invariants**:
  - **Strict `Observed` vs `Derived` separation (ADR-0001)**: external observation buffers (`tracked_blendshapes`, OSC/peripheral inputs) are never mutated in place by `tick`; derived outputs (`resolve_effective_blendshapes`) are pure total projections, and finite domains use fixed `Copy` arrays instead of heap `BTreeMap`s at 60 Hz.
  - **Zero textual numeric casts (ADR-0002)**: never use `format!(...).parse()`, `(0_u8..=255).find(...)`, or `format!("{x:?}")` for protocol/domain IDs — use O(1) IEEE-754 `to_bits`/`from_bits` or exhaustive `const fn` `match`.
  - **Zero I/O** (no `std::fs`, no `std::net`, no `std::env`, no stdout/stderr).
  - **Zero `async` / executors / threads**.
  - **Zero system clock calls** (`Instant::now()`, `SystemTime::now()` are forbidden; time enters strictly as explicit monotonic `DeltaTime` / `TickTimestamp` inside `DomainEvent`).
  - **Zero randomness from OS** (deterministic seeded PRNG state passed explicitly in `AvatarState` or `DomainEvent` for auto-blink/wind/particles).
  - All side effects (GPU upload, PipeWire DMA-BUF frame submit, OSC send, tracing/telemetry emit, IPC reply) are returned as declarative `Effect` values executed exclusively by the Imperative Shell (`vstrem-adapters`, binaries).

## Verification Checklist Before Committing

- [ ] No human strings in `.rs`? All UI text uses `I18nKey` via `vstrem-i18n` backed by `locales/*.ftl`.
- [ ] `audit_layout_strict` reports 0 violations in `fr-FR` and `en-US`, and `pages`/`templates` are outside `storybook/`?
- [ ] No colors or raw `px` literals in `vstrem-ui-layout`?
- [ ] No hardcoded `#hex` in Rust? All colors originate from `tokens/*.toml` in CIELAB `L*a*b*`.
- [ ] `vstrem-core` keeps `Observed` vs `Derived` strictly separated, has zero `format!(...).parse()`, zero `async`, zero I/O, zero `Instant::now()` / `SystemTime::now()`, and returns `(State, SmallVec<[Effect; N]>)`?
- [ ] `garde check --staged --format agent` reports 0 violations?
