# Issue 203 — Phase 2.3 : System Kitty-Compatible TUI Organism & 3D Spatial Gizmos

- **Milestone**: [`E2-gui-split-stage-mvp.md`](../milestones/E2-gui-split-stage-mvp.md)
- **Stage / Phase**: Étape 2 — Phase 2.3
- **Status**: `OPEN`
- **Skills**: `vstrem-4planes`, `rust-best-practices`, `tdd-mutants-100`, `garde-fou`

## Goal

Complete the Stage 2 studio experience by wiring the full-screen **Kitty-Compatible CLI/TUI Log Terminal** on `Destination 6 (System)` with 1:1 `ratatui`/ANSI parity to CLI `--tui` mode, and implementing the VR-grabbable **3D Spatial Gizmos** (Translation/Scale/Rotation, VRM X-Ray Armature, SpringBone Colliders, Particle Emitter Wireframe) in `wgpu`.

## Scope

- **Destination 6 — `System` (`screen-14-system-telemetry-tui`)**:
  - Zero 3D viewport on the right workspace (only bottom-right `LiveStreamPipMonitor` + bottom `StagingCommitBar` for safe port rebinding).
  - Left System Inspector (`430px`): CPU/GPU frame time sparkline, PipeWire/DMA-BUF/IPC health badges, OSC throughput & editable port fields, VRM runtime safeguards.
  - Right Full-Screen Kitty-Compatible TUI Terminal (`Base03`, `Recursive Mono`): regex search, segmented log level chips (`ALL..ERROR`), multi-line selection (`Copy Selected` / `Copy All`), privacy-scrubbed `Export to Pastebin`, and pinned Unicode TUI dashboard (`╭───╮`) fed by the same `tracing` ring-buffer as `vstrem --tui`.
- **3D Spatial Gizmos (`wgpu`)**:
  - XYZ Translation & Scale gizmo (`gizmo_x` Red, `gizmo_y` Green, `gizmo_z` Blue + central Cyan uniform scale sphere).
  - Spherical Rotation gizmo with `Base + Offset` angular wedge and Magenta mirror symmetry highlight.
  - VRM X-Ray Armature, articulated SpringBone collider capsules, and glowing wireframe Particle Emitter volume gizmo.

## Acceptance Criteria

- [ ] 1:1 visual and data parity between GUI `System` TUI organism and CLI `--tui` mode.
- [ ] All gizmo colors originate exclusively from `vstrem-tokens` (`gizmo_x`, `gizmo_y`, `gizmo_z`, `primary`, `tertiary`).
- [ ] `mise exec -- task check` green and 100% `cargo-mutants` on pure gizmo/TUI reducers.
