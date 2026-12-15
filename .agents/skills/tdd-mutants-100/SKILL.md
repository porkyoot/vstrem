---
name: tdd-mutants-100
description: Enforce strict Red-Green-Refactor TDD, property-based testing with proptest, and 100% mutation score via cargo-mutants on all pure vstrem crates before closing any issue. Use for all feature, domain, layout, theme, and bugfix work in vstrem.
---

# Strict TDD, `proptest` & 100% `cargo-mutants` Protocol

No issue touching a pure crate (`vstrem-tokens`, `vstrem-domain`, `vstrem-core`, `vstrem-ui-layout`, `vstrem-ui-theme`) may be closed unless it was developed via **Red-Green-Refactor**, covered with **algebraic `proptest` invariants**, and achieves **100% mutation kill rate (0 surviving mutants)** under `cargo-mutants`.

## 1. Mandatory Red-Green-Refactor Cycle

1. **RED — Write the failing test first**:
   - Before writing production code, write a targeted unit test (or `proptest!` property) specifying the exact observable behavior or algebraic invariant.
   - Run `task test` (`cargo nextest run`) and confirm the new test **fails for the expected reason**.
2. **GREEN — Write the minimal pure implementation**:
   - Implement the smallest clean, idiomatic Rust code that satisfies the test and `garde-fou` limits (`max_function_lines = 50`, `max_parameters = 4`, `max_cyclomatic_complexity = 10`, zero `unwrap`/`expect`/`panic`).
   - Run `task test` and confirm all tests pass.
3. **REFACTOR — Improve structure under green tests**:
   - Eliminate duplication, tighten types (newtypes, enums instead of booleans — `max_struct_bools = 2`), narrow visibility (`pub(crate)`), and verify `task check` remains 100% green.

## 2. Property-Based Testing (`proptest`)

For every numerical, chromatic, layout, state-machine, or serialization invariant, add `proptest!` suites verifying:
- **Bounds & Clamping**: normalized weights `[0.0, 1.0]`, angles, CIELAB `L*` `[0.0, 100.0]`, spring stability (no `NaN` or `Inf` for any finite `DeltaTime`).
- **Determinism**: identical `(State, Event)` always yields bit-for-bit identical `(NextState, Effects)`.
- **Round-trip / Conservation**: token parsing, IPC/OSC codec round-trips, CIELAB <-> linear sRGB accuracy within documented Delta-E tolerance.
- **State Machine Invariants**: invalid transitions return typed domain errors rather than panicking; `accesskit` tree always has a valid root and acyclic node IDs.

Avoid assertion-free smoke tests or tautologies (`GF076`).

## 3. Zero-Survivor Mutation Gate (`cargo-mutants` 100%)

Before marking any issue complete:

1. Run `task mutants` (which invokes `cargo mutants` on pure crates and fails if any mutant survives).
2. Inspect every **caught**, **missed**, or **timeout** outcome in `mutants.out/outcomes.json`:
   - **Missed mutant**: write a discriminating test that kills the mutant by asserting the real behavioral difference, OR remove dead/redundant code that caused an equivalent mutant.
   - **Never** add `#[mutants::skip]` on domain logic to game the score. Only genuinely non-observable side-effect glue in imperative shell crates is excluded from pure-crate mutation runs.
3. Re-run `task mutants` until **0 missed mutants** (100% kill rate) and `task check` passes cleanly.

## 4. Issue Closure Gate

An issue in `.agents/issues/` can be marked `DONE` only when all of the following succeed with zero warnings and zero waivers:

- [ ] `task fmt` (clean `rustfmt` & `taplo` formatting)
- [ ] `task lint` (`cargo clippy --workspace --all-targets --all-features -- -D warnings` + `garde check`)
- [ ] `task audit` (`cargo deny check`)
- [ ] `task test` (`cargo nextest run`)
- [ ] `task mutants` (0 surviving mutants — 100% score on pure crates)
