---
type: index
scope: Architecture
subject: "Index of the arc42 documentation of KINETIC"
artifact: arc42-index
status: draft
owner: "@atterdag"
concepts: [arc42, c4]
tags: [architecture, kinetic, arc42, index]
sources:
  - "[arc42: overview](https://arc42.org/overview)"
date: 2026-12-24
---

# KINETIC architecture (arc42)

The documentation follows the twelve sections of [arc42](https://arc42.org/overview), a common outline for describing a system ([ADR-0008](../adr/0008-document-the-architecture-with-arc42-c4-and-adr-tools.md)). It describes one target design. [Section 9](09-architecture-decisions.md) shows which decisions are accepted, which are rejected, and which are only **proposed**. **Gap** marks content that does not exist yet.

**Status:** first draft of a target design. A prototype is being built and tested in a test lab, and cannot demonstrate the architecture yet ([status and ambition](../README.md#status-and-ambition)).

## Choose your way in

You need no knowledge of security to begin.

```mermaid
flowchart LR
    Q{"What do you<br/>want?"}
    Q -- "Understand<br/>the subject" --> A1["1. Goals"] --> A2["8. Ideas,<br/>explained"] --> A3["6. Runtime:<br/>follow a request"]
    Q -- "Judge<br/>the design" --> B1["4. Strategy"] --> B2["9. Decisions"] --> B3["11. Risks"]
    Q -- "Build<br/>something" --> C1["5. Parts"] --> C2["7. Zones and<br/>runway"] --> C3["Layer<br/>documents"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class Q d
    class A1,A2,A3 h
    class B1,B2,B3 n
    class C1,C2,C3 k
```

| Section | What you learn |
| :-- | :-- |
| [1. Introduction and goals](01-introduction-and-goals.md) | The problem, the answer on one page, and what matters most |
| [2. Constraints](02-constraints.md) | What the design had to accept |
| [3. Context and scope](03-context-and-scope.md) | Who and what is around KINETIC, and what it leaves out |
| [4. Solution strategy](04-solution-strategy.md) | The seven layers, nine principles, and the choices behind them. Proposed: the [intentional architecture](04-intentional-architecture.md), the whole on one page |
| [5. Building block view](05-building-block-view.md) | The parts of each layer, drawn |
| [6. Runtime view](06-runtime-view.md) | Requests, identities, changes and alerts, step by step, and what happens when a part stops |
| [7. Deployment view](07-deployment-view.md) | Five zones, who may talk to whom, the build order, and the [architectural runway](07-runway.md) under it |
| [8. Crosscutting concepts](08-crosscutting-concepts.md) | [The ideas, explained](08-concepts-explained.md), the [threat model](08-threat-model.md), [how the parts connect](08-integration.md), and checks for our code |
| [9. Architecture decisions](09-architecture-decisions.md) | Every decision, its status, and how they depend on each other |
| [10. Quality requirements](10-quality-requirements.md) | How each goal is checked. **Gap:** performance |
| [11. Risks and technical debt](11-risks-and-technical-debt.md) | What can go wrong with the design itself |
| [12. Glossary](12-glossary.md) | Every term in one sentence |

## About the diagrams

Diagrams with the title "Container View", "Dynamic View" and similar are generated from [`workspace.dsl`](../workspace.dsl). Change the model, then run:

```bash
cargo xtask model
```

Pictures in [`assets/diagrams/`](../assets/diagrams/) and small flowcharts explain an idea. They are drawn by hand. On GitHub, use the controls on a diagram to zoom. On the [website](https://kinetic-defence.github.io/kinetic-architecture/), select the caption under a system diagram.
