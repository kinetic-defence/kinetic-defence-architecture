---
type: architecture
scope: Architecture
subject: "arc42 section 2: rules the design must accept"
artifact: arc42-02-constraints
status: draft
owner: "@atterdag"
concepts: [arc42, constraints, licensing]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 2. Constraints

Part of the [arc42 documentation](README.md).

A constraint is something the design accepts instead of choosing. These come from the maintainer or from the way the project works.

## 2.1 Technical

| ID | Constraint | Source |
| :-- | :-- | :-- |
| C1 | Reuse existing open-source projects, and mainly write glue code | [ADR-0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md) |
| C2 | Our own code is written only in Rust | [ADR-0007](../adr/0007-write-our-own-code-only-in-rust.md) |
| C3 | A component without an OSI-approved licence needs its own ADR | Principle P7 in [section 4](04-solution-strategy.md#42-principles) |
| C4 | No forks. Changes that a project needs are offered to that project | [ADR-0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md) |

## 2.2 Organisational

- One maintainer accepts decisions and merges.
- The repository is public and generic. It holds no details of a real environment.
- Documents and code are under the [MIT licence](../LICENSE). Project logos are not: see [their terms](../assets/logos/README.md).
- Every commit is signed off under the [Developer Certificate of Origin](https://developercertificate.org/).

## 2.3 Assumptions

- Workloads run on Linux, mostly on Kubernetes. Windows endpoints are not covered yet.
- The team can operate the components it selects. Not every environment needs all of them; see [the build order](07-deployment-view.md#72-build-order).
