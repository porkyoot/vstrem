# Issue 102 — Phase 1.2 : Pure Haskell-Style Core Engine (`vstrem-core`)

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.2
- **Status**: `DONE`
- **Skills**: `vstrem-4planes`, `tdd-mutants-100`, `property-based-testing`, `rust-best-practices`

## Goal

Implement 100% of the pure Functional Core in `crates/vstrem-core` with the deterministic Haskell-style transition signature:

```rust
pub fn step(state: &AvatarState, event: DomainEvent) -> (AvatarState, SmallVec<[Effect; 8]>)
```

## Scope

Implement all 7 pure avatar subsystems (plus camera orbit/framing) with zero I/O, zero `async`, and zero system clock access:

1. **Pose, Respiration & Camera (`pose`, `camera`)**: Procedural breathing curve, idle micro-sway, head look-at clamping, pose preset blending, plus camera aspect-ratio framing, click-drag orbit/zoom, and smooth camera preset transitions.
2. **Expressions, Auto-Blink & Winks (`expression`)**: VRM blendshape mixing (`happy`, `angry`, `sad`, `relaxed`, `surprised`, visemes) clamped to `[0.0, 1.0]`, deterministic seeded-PRNG auto-blink scheduler, and left/right wink overrides.
3. **Wind & SpringBones (`spring`)**: Pure Verlet / spring-damper solver for VRM SpringBone chains (hair, ears, ribbons, clothing), 2D polar directional wind + deterministic gust turbulence, gravity & colliders.
4. **CIELAB Lighting & Screen Color (`lighting`)**: Key/fill/rim/ambient lights parameterized in CIELAB `L*a*b*`, perceptual mood interpolation, and smooth adaptation to sampled CPU screen-dominant CIELAB color.
5. **Attached Props (`props`)**: Bone-anchored prop visibility, slot conflict rules, local transforms, and optional spring lag.
6. **Autonomous Stage FX Alerts (`stage_fx`)**: Bounded particle bursts & animated visual alert props with deterministic TTL expiration and strict entity budget caps.
7. **Peripheral Rig (`peripheral_rig`)**: Deterministic mapping from normalized gamepad (`gilrs`) and keyboard/mouse (`evdev`) states to hand/finger/arm and desk-prop poses.

## Acceptance Criteria

- [x] `proptest` proves bit-for-bit determinism, `[0.0, 1.0]` weight clamping, zero `NaN`/`Inf` across arbitrary finite `DeltaTime`, and bounded entity counts under alert-storm fuzzing.
- [x] Zero I/O, zero `async`, zero `Instant::now()` / `SystemTime::now()` in `vstrem-core`.
- [x] `mise exec -- task check` passes with 0 violations.
- [x] `mise exec -- task mutants` achieves **100% kill rate (0 surviving mutants)** on `vstrem-core`.

## Closing Report (Phase 1.2)

- **Pure State Transition Machine (`crates/vstrem-core`)**:
  - Exposed `pub fn reduce(state: &AppState, event: AppEvent) -> (AppState, SmallVec<[AppEffect; 8]>)` with zero I/O, zero `async`, zero OS clock calls, and zero `unsafe`/`unwrap`/`expect`/`panic`.
  - **Physics & Perceptual Solvers (`physics.rs`)**: Unconditionally stable implicit-Euler `Spring1D` / `SpringVec3` (for arbitrary finite `dt_ms`, honoring `reduced_motion`) and CIELAB `smooth_lab` perceptual exponential smoothing.
  - **Avatar Lifecycle & Stage Camera (`avatar.rs`, `camera.rs`)**: `LoadAvatarRequested` -> `AppEffect::LoadVrmFromDisk`, `AvatarLoaded` blendshape mapping & reset, `AvatarLoadFailed` telemetry; spherical orbit, pan, zoom/FOV clamping, aspect ratio selection, and spring-animated recall/save across 8 camera presets.
  - **Procedural Animation & Tracking (`motion.rs`, `expression.rs`, `environment.rs`)**: 6DoF OSC pose fusion + organic idle sway + breathing oscillator + OSC timeout decay to neutral; 52 ARKit blendshapes + deterministic auto-blink (yielding to active OSC eye tracking) + left/right winks + damped emotion presets; 3D polar wind force vector with continuous gusts & global `SpringBone` stiffness/gravity multipliers.
  - **Scene, Props, FX & Peripherals (`lighting.rs`, `props.rs`, `stage_fx.rs`, `peripheral.rs`, `pointer.rs`)**: CIELAB screen-color smoothing + 3-point rig + timed flashes; bone-attached props with slot conflict resolution separated from bounded TTL Stage FX alerts; radial gamepad deadzone + hand/finger IK targets + anonymized keyboard/mouse zones + automatic `Gamepad` / `KeyboardMouse` / `HandsFree` switching; pure `VrPointerStabilizer` (`8dp` VR / `3dp` Desktop hysteresis + `600ms` long-press).
- **Quality Gates**:
  - `mise exec -- task check`: **GREEN** (`cargo fmt`, `taplo fmt`, `cargo clippy -- -D warnings`, `garde check`, `cargo deny check`, `cargo nextest run`).
  - `mise exec -- cargo mutants --package vstrem-core --output mutants.out --no-shuffle`: **423 mutants tested — 406 caught, 17 unviable, 0 missed (100% kill rate)**.
  - `vstrem-domain` extensions also verified at **0 missed mutants**.
