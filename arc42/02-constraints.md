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

**You learn here:** what the design had to accept before the first choice was made, and what each constraint rules out.

A **constraint** is not a decision. It is a fence around the area where decisions can be made. These come from the maintainer or from the way the project works.

```mermaid
flowchart LR
    ALL["All possible<br/>products and designs"] --> O{"Open-source<br/>licence?"}
    O -- "yes" --> E{"Does a project<br/>do it already?"}
    O -- "no" --> X1["Needs its own ADR"]
    E -- "yes" --> USE["Use it,<br/>unchanged"]
    E -- "no" --> G["Write a small<br/>connection, in Rust"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class ALL n
    class O,E k
    class USE,G h
    class X1 d
```

## 2.1 Technical

| ID | Constraint | What it rules out | Source |
| :-- | :-- | :-- | :-- |
| C1 | Reuse existing open-source projects, and mainly write glue code: code that connects two projects | Building our own firewall, proxy or scanner | [ADR-0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md) |
| C2 | Our own code is written only in Rust | Helper scripts in Python or shell | [ADR-0007](../adr/0007-write-our-own-code-only-in-rust.md) |
| C3 | A component without an OSI-approved licence needs its own ADR | Quiet use of "source available" products | Principle P7 in [section 4](04-solution-strategy.md#43-principles) |
| C4 | No forks: changes that a project needs are offered to that project | A private version that we must maintain alone | [ADR-0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md) |

**OSI-approved** means that the Open Source Initiative recognises the licence as open source.

## 2.2 Organisational

- One maintainer accepts decisions and merges.
- The repository is public and generic. It holds no details of a real environment.
- Documents and code are under the [MIT licence](../LICENSE). Project logos are not: see [their terms](../assets/logos/README.md).
- Every commit is signed off under the [Developer Certificate of Origin](https://developercertificate.org/).

## 2.3 Assumptions

An assumption is something we believe without proof. If one is wrong, part of the design must change.

| Assumption | If it is wrong |
| :-- | :-- |
| Workloads run on Linux, mostly on Kubernetes (a system that runs programs in *containers* across many machines) | Kyverno, Flux and Cilium do not apply. Kernel and Network need other products |
| Windows endpoints are protected by something else | They are an unprotected way in |
| OPNsense, or another firewall that Ansible can configure, can stand between the zones | Zones need another border |
| The team can operate the components it selects | Start with fewer. See the [build order](07-deployment-view.md#75-build-order) |
