# Issue 102 — Phase 1.2 : Pure Haskell-Style Core Engine (`vstrem-core`)

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.2
- **Status**: `OPEN`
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

- [ ] `proptest` proves bit-for-bit determinism, `[0.0, 1.0]` weight clamping, zero `NaN`/`Inf` across arbitrary finite `DeltaTime`, and bounded entity counts under alert-storm fuzzing.
- [ ] Zero I/O, zero `async`, zero `Instant::now()` / `SystemTime::now()` in `vstrem-core`.
- [ ] `mise exec -- task check` passes with 0 violations.
- [ ] `mise exec -- task mutants` achieves **100% kill rate (0 surviving mutants)** on `vstrem-core`.
