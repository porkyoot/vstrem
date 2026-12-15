# Issue 103 — Phase 1.3 : IPC, OSC, `vstremctl` CLI, `rmcp` MCP Server & Solarized TUI

- **Milestone**: [`E1-noyau-vrm-mvp.md`](../milestones/E1-noyau-vrm-mvp.md)
- **Stage / Phase**: Étape 1 — Phase 1.3
- **Status**: `OPEN`
- **Skills**: `tdd-mutants-100`, `property-based-testing`, `rust-best-practices`, `rust-review`

## Goal

Build the complete headless control and observability plane so `vstrem` can be inspected and piloted cleanly from the terminal, scripts, Stream Decks/OSC bridges, and AI agents (via MCP) before any GUI exists.

## Scope

- **`crates/vstrem-ipc`**:
  - Pure bidirectional OSC (`rosc`) address/argument codec mapping cleanly to/from `DomainEvent` (VMC/VRM tracking, expressions, wind, lighting, camera, props, Stage FX).
  - Versioned Unix domain socket framing protocol with strict payload bounds and zero panics on malformed input.
  - Typed `rmcp` Model Context Protocol (MCP) tool definitions and read-only state resource schemas covering all 7 subsystems + camera + VRM loading.
- **`crates/vstremctl` (CLI & MCP Binary)**:
  - Scriptable `clap` CLI subcommands (`load`, `camera`, `pose`, `expr`, `wind`, `light`, `prop`, `fx`, `rig`, `status`, `top`).
  - `vstremctl mcp` stdio server forwarding validated tool calls over Unix IPC.
- **`crates/vstrem-telemetry` (Live Solarized TUI Cockpit)**:
  - Complete the live interactive `ratatui` + `tui-logger` cockpit (`vstrem --tui` / `vstremctl top`) displaying frame pacing, subsystem timings, active Stage FX count, OSC/IPC event counters, and filterable log levels styled strictly from `vstrem-tokens` Solarized CIELAB.
  - Keep the metric ring buffer and TUI state reducer 100% pure and verified headlessly with `ratatui::backend::TestBackend`.

## Acceptance Criteria

- [ ] `proptest` round-trip and malformed-packet fuzzing on OSC, Unix IPC, and MCP codecs.
- [ ] Headless `TestBackend` tests assert real rendered telemetry metrics and log filtering behavior.
- [ ] Pure codec modules in `vstrem-ipc` and pure TUI reducer/ring-buffer modules achieve **100% `cargo-mutants` kill rate (0 survivors)**.
- [ ] `mise exec -- task check` passes with 0 warnings and 0 violations.
