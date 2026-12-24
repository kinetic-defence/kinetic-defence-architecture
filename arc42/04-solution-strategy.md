---
type: architecture
scope: Architecture
subject: "arc42 section 4: seven layers, nine principles, and reuse before own code"
artifact: arc42-04-solution-strategy
status: draft
owner: "@atterdag"
concepts: [arc42, defence-in-depth, zero-trust]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 4. Solution strategy

Part of the [arc42 documentation](README.md).

This section gives the few ideas that the rest of the design follows.

## 4.1 Seven independent layers

| Letter | Name | Layer | Question |
| :-- | :-- | :-- | :-- |
| **K** | [Kernel](../layers/kernel.md) | 5. Workload and runtime | Should this run, and behave like this? |
| **I** | [Identity](../layers/identity.md) | 2. Workload identity and secrets | Which service is this, provably? |
| **N** | [Network](../layers/network.md) | 4. Network segmentation | May these two talk at all? |
| **E** | [Edge](../layers/edge.md) | 1. Edge and access | Should this user or request get in? |
| **T** | [Telemetry](../layers/telemetry.md) | 6. Detection and recovery | What got through, and can we recover? |
| **I** | [Intent](../layers/intent.md) | 7. Source of truth and automation | Is the policy right, and still in place? |
| **C** | [Control](../layers/control.md) | 3. Service authorisation | May this service or user do this? |

The letters do not follow the layer numbers. Diagrams show both.

```mermaid
flowchart TB
    U["Users and external requests"] --> E
    subgraph BLOCK["Blocking layers"]
        direction TB
        E["1. Edge"] --> I["2. Identity"] --> C["3. Control"] --> N["4. Network"] --> K["5. Kernel"]
    end
    K --> D["Applications and data"]
    T["6. Telemetry"]
    IN["7. Intent<br/>Nautobot and Git"]
    BLOCK -- "logs, flows, events" --> T
    IN -- "tested policy" --> BLOCK
    T -- "drift and incidents" --> IN
```

The order shows a typical request. It is not a chain of trust: each layer enforces its own policy.

## 4.2 Principles

| ID | Principle | Consequence |
| :-- | :-- | :-- |
| P1 | Separate decision from enforcement | Enforcement continues when the management plane is down |
| P2 | Identity, not location | An address never grants access by itself |
| P3 | Default deny, in and out | Every allowed flow is listed and has an owner |
| P4 | Independent layers | One stolen credential must not open two layers |
| P5 | Fail closed where the risk warrants it | The effect on availability is written down for each component |
| P6 | Policy is reviewed code | An emergency change goes back to its source of truth |
| P7 | Open source | A component without an OSI-approved licence needs its own ADR |
| P8 | Reuse first | Our own code is mainly glue between open-source projects ([ADR-0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md)) |
| P9 | Own code in Rust | Policy and configuration keep the language of the project that reads them ([ADR-0007](../adr/0007-write-our-own-code-only-in-rust.md)) |

## 4.3 Reuse, and connect with Rust

The controls come from existing open-source projects, listed per layer in [Layers and projects](../layers/README.md). What the project writes itself is mainly the glue between them, in Rust. The place for that glue is where one project's output must become another's input, with a check between them.

These are **candidates**, derived from requirements that no listed project meets alone. None is designed.

| Candidate | Connects | Requirement |
| :-- | :-- | :-- |
| Export an approved, fixed version of the intent | Nautobot to the CI pipeline | INT-04 |
| Apply and compare workload registrations | Git to SPIRE | IDN-03 |
| Report rules without an owner or a reason | Nautobot and Git to the alert channel | NET-05 |
| Report log sources that went silent | Event sources to the alert channel | TEL-03 |

Look first for a feature in a listed project. A candidate is dropped if one exists.
