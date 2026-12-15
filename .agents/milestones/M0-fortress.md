# Milestone M0 — Quality Fortress & Governance

- **Status**: `DONE`
- **Scope**: Zero business code. Establish reproducible toolchain, static analysis fortress, agent skills, and session handoff governance.

## Deliverables

- [x] `garde init` (`archetype = "software"`, Rust/YAML/TOML, `git-hooks`, `task-runner`, `tdd`, `cargo-workspace`) generating `garde-fou.toml`, `lefthook.yml`, `garde.lock`.
- [x] Installed community skills in `.agents/skills/` (`garde-fou`, `ast-grep`, `property-based-testing`, `rust-best-practices`, `rust-review`, `wcag-audit-patterns`).
- [x] Authored custom skills:
  - `.agents/skills/vstrem-4planes/SKILL.md`
  - `.agents/skills/tdd-mutants-100/SKILL.md`
- [x] Reproducible `mise.toml` pinning `garde-fou`, `rust` (`clippy`, `rustfmt`), `task`, `cargo-nextest`, `cargo-mutants`, `cargo-deny`, `taplo` + `mise install`.
- [x] `Taskfile.yml` exposing `fmt`, `lint`, `audit`, `test`, `mutants`, `check`, `check:staged`.
- [x] `deny.toml` configured for strict license/advisory/source auditing.
- [x] Full `.agents/` governance (`README.md`, `architecture.md`, `plans/master-roadmap.md`, `milestones/M0..M7`, `issues/001..008`) and root `AGENTS.md` pointer.
- [x] `garde check` and `task check` passing 100% green.
