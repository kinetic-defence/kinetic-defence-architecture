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

The documentation follows the twelve sections of [arc42](https://arc42.org/overview) ([ADR-0008](../adr/0008-document-the-architecture-with-arc42-c4-and-adr-tools.md)). Start with section 1. **Gap** marks content that does not exist yet.

| Section | Content |
| :-- | :-- |
| [1. Introduction and goals](01-introduction-and-goals.md) | Problem, quality goals, stakeholders |
| [2. Constraints](02-constraints.md) | Reuse, Rust, licences, and how the project works |
| [3. Context and scope](03-context-and-scope.md) | C4 system context, and what is out of scope |
| [4. Solution strategy](04-solution-strategy.md) | The seven layers, nine principles, and candidates for glue code |
| [5. Building block view](05-building-block-view.md) | C4 containers by layer. **Gap:** our own code |
| [6. Runtime view](06-runtime-view.md) | A request and a policy change, step by step |
| [7. Deployment view](07-deployment-view.md) | Build order. **Gap:** target environment |
| [8. Crosscutting concepts](08-crosscutting-concepts.md) | Checks for Rust code, and the [threat model](08-threat-model.md) |
| [9. Architecture decisions](09-architecture-decisions.md) | How decisions are recorded |
| [10. Quality requirements](10-quality-requirements.md) | Scenarios per goal. **Gap:** performance |
| [11. Risks and technical debt](11-risks-and-technical-debt.md) | Risk register and known shortcuts |
| [12. Glossary](12-glossary.md) | Terms |

The C4 diagrams in sections 3, 5 and 6 are generated from [`workspace.dsl`](../workspace.dsl). Change the model, then run:

```bash
cargo xtask model
```
