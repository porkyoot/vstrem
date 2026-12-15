# Issue 101 — Phase 1.1 : CIELAB Tokens SSOT & Pure VRM Domain Model

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.1
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `property-based-testing`, `rust-best-practices`

## Goal

Complete the pure foundation layer (`vstrem-tokens` + `tokens/*.toml` and `vstrem-domain`) so the entire VRM model, 7 avatar subsystems, camera framing, and 4-plane contracts are represented by airtight, validated algebraic types with zero I/O and 100% mutation coverage.

## Scope

- **`tokens/*.toml` & `vstrem-tokens` (Plane 3 — Forme SSOT)**:
  - Author `tokens/solarized-cielab.toml` (canonical Solarized Dark & Light surfaces, accents, semantic status roles strictly in CIELAB `L*a*b*` — zero `#hex`).
  - Author `tokens/m3e-dimensions.toml` (spacing scale, corner radii including M3E `16px` squircle -> `9999px` pill morphing, Desktop `48dp` & VR `64dp` minimum target sizes, 3-column Split-Stage proportions, motion curves).
  - Extend `crates/vstrem-tokens` with deterministic TOML parsing/validation (`TokenSet`) and CIELAB Delta-E / luminance helpers.
- **`crates/vstrem-domain` (Pure Algebraic Types)**:
  - VRM asset descriptors: humanoid bone graph, SpringBone chain & collider specs, VRM expression/blendshape catalog, shader/material metadata.
  - Core state types: `AvatarState`, `CameraState` (aspect ratio, orbit yaw/pitch, zoom/FOV, camera presets), `PoseState`, `ExpressionState`, `WindSpringState`, `LightingState` (CIELAB + screen-color tint), `PropsState`, `StageFxState`, `PeripheralRigState`.
  - Pure step contract types: `DomainEvent`, `Effect`, `DeltaTime`, deterministic `RngState`, bounded numeric newtypes (`NormalizedWeight`, `Radians`, `Meters`), `I18nKey` enum, and typed `DomainError`.

## Acceptance Criteria

- [x] Red-Green-Refactor TDD with `proptest` invariants (bounds clamping, finite values, TOML round-trips, zero `NaN`/`Inf`).
- [x] Zero I/O, zero `async`, zero `Instant::now()` / `SystemTime::now()`, zero hardcoded `#hex` or human prose.
- [x] `mise exec -- task check` passes with 0 warnings and 0 `garde check` violations.
- [x] `mise exec -- task mutants` achieves **100% kill rate (0 surviving mutants)** on `vstrem-tokens` and `vstrem-domain`.

## Closing Report (Phase 1.1)

- **Workspace Dependencies**: Added pinned `glam = { version = "0.34.3", features = ["serde"] }` (for `vstrem-domain` and `vstrem-core`) and `toml = "1.2.3"` (for `vstrem-tokens`), verified via `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`).
- **Forme SSOT (`tokens/*.toml`)**:
  - Created `tokens/palette.cielab.toml` with Solarized Dark & Light palettes strictly in CIELAB D65 (`l, a, b`) covering all M3E semantic roles and TUI log levels (`log_trace`..`log_error`), zero `#hex`, verified against WCAG 2.2 AA (`>= 4.5:1` text, `>= 3.0:1` UI/focus).
  - Created `tokens/m3e.dimensions.toml` covering Desktop (`48dp`) & VR Comfort (`64dp` + `8dp` hysteresis) densities, spacing/radii/Split-Stage scales, critically damped physical springs (`spatial_fast`, `spatial_default`, `effects`), and camera aspect ratios (`16:9`, `9:16`, `1:1`, `4:3`).
- **`vstrem-tokens` (100% Pure)**:
  - Implemented `LabColor -> LinearSrgb -> Srgb8`, `LabColor::from_srgb8`, `delta_e`, WCAG 2.2 `relative_luminance`, `contrast_ratio`, `validate_theme_wcag`, and embedded/string TOML loaders (`PaletteTokens`, `M3eDimensions`).
- **`vstrem-domain` (100% Pure, 0 I/O, 0 `async`)**:
  - Implemented algebraic invariants (`UnitFloat`, `SignedUnitFloat`, `FovDegrees`, `DeltaTime`, `RngState`, `AvatarAssetPath`, `VrmMetadata`, `VrmVersion`, `HumanoidBone`, `SpringBoneChain`, `DomainError`).
  - Implemented complete pure state & contract types (`StageCameraState` with 8 `CameraPresetSlot`s & `AspectRatioPreset`, `MotionState`, `ExpressionState` with 52 `ArkitBlendshape`s, `WindPhysicsState`, `LightingState`, `AttachedPropState`, `StageFxState`, `PeripheralRigState`, `I18nKey`, `AppState`, `AppEvent`, `AppEffect`).
- **Quality Gates**:
  - `mise exec -- task check`: **GREEN** (`cargo fmt`, `taplo fmt`, `cargo clippy -- -D warnings`, `garde check`, `cargo deny check`, `cargo nextest run`).
  - `mise exec -- cargo mutants --package vstrem-tokens --package vstrem-domain --output mutants.out --no-shuffle`: **165 mutants tested — 145 caught, 20 unviable, 0 missed (100% kill rate)**.
