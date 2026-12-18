# Architecture Decision Records (`vstrem`)

> **Autorité normative obligatoire** : Tout agent ou contributeur doit lire cet index et les ADR actifs avant toute modification de code, de schéma, de token ou d'architecture. En cas de divergence avec une archive visuelle (`.agents/design-ref/`), ces ADR et [`.agents/architecture.md`](../architecture.md) font foi.

## Index des ADR

| ID | Titre | Périmètre | Statut |
| :--- | :--- | :--- | :--- |
| **0001** | [Observed vs Derived Functional Core](./0001-observed-vs-derived-functional-core.md) | `vstrem-core`, `vstrem-domain` | **Accepté** |
| **0002** | [Parse, Don't Validate & IEEE-754 Casts](./0002-parse-dont-validate-and-ieee754-casts.md) | `vstrem-domain`, `vstrem-vrm`, `vstrem-ipc` | **Accepté** |
| **0003** | [Crate DAG & Deep Modules](./0003-crate-dag-and-deep-modules.md) | Workspace Cargo, `crates/*` | **Accepté** |
| **0004** | [Honest Adapters & Local Sovereignty](./0004-honest-adapters-and-local-sovereignty.md) | `vstrem-adapters`, `vstrem`, `vstrem-camd` | **Accepté** |
| **0005** | [Atomic Design, Strict Layout & WCAG 2.2](./0005-atomic-design-strict-layout-and-wcag.md) | `vstrem-ui-layout`, `vstrem-ui-theme`, `vstrem-adapters` | **Accepté** |
| **0006** | [Realtime Loop Isolation & Log Hygiene](./0006-realtime-loop-isolation-and-log-hygiene.md) | `vstrem`, `vstrem-ipc`, `vstrem-telemetry` | **Accepté** |
| **0007** | [Algebraic Testing & Honest Mutants](./0007-algebraic-testing-and-honest-mutants.md) | Workspace tests, `cargo-mutants`, `proptest` | **Accepté** |
