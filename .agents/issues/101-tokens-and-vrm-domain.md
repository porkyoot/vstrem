# Issue 101 — Phase 1.1 : CIELAB Tokens SSOT & Pure VRM Domain Model

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.1
- **Status**: `OPEN`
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

- [ ] Red-Green-Refactor TDD with `proptest` invariants (bounds clamping, finite values, TOML round-trips, zero `NaN`/`Inf`).
- [ ] Zero I/O, zero `async`, zero `Instant::now()` / `SystemTime::now()`, zero hardcoded `#hex` or human prose.
- [ ] `mise exec -- task check` passes with 0 warnings and 0 `garde check` violations.
- [ ] `mise exec -- task mutants` achieves **100% kill rate (0 surviving mutants)** on `vstrem-tokens` and `vstrem-domain`.
