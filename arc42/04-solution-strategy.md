---
type: architecture
scope: Architecture
subject: "arc42 section 4: seven layers, nine principles, and reuse before own code"
artifact: arc42-04-solution-strategy
status: draft
owner: "@atterdag"
concepts: [arc42, defence-in-depth, zero-trust]
tags: [architecture, kinetic, arc42]
sources:
  - "[NIST SP 800-207, Zero Trust Architecture](https://csrc.nist.gov/pubs/sp/800/207/final)"
date: 2026-12-24
---

# 4. Solution strategy

Part of the [arc42 documentation](README.md).

**You learn here:** the few ideas from which the rest follows. If you read one section to judge the design, read this one.

## 4.1 The strategy in five steps

| Problem | Our answer | Idea behind it |
| :-- | :-- | :-- |
| No single entrance to guard | Check every request where it arrives | [Zero trust](08-concepts-explained.md#zero-trust) |
| Every control fails some day | Seven layers that do not depend on each other | [Defence in depth](08-concepts-explained.md#defence-in-depth) |
| Passwords in files are stolen | Give programs an identity that expires in hours | [Workload identity](08-concepts-explained.md#workload-identity) |
| An attack is faster than a person | Refuse automatically, and alert afterwards | [eBPF](08-concepts-explained.md#ebpf-and-the-kernel) |
| Rules decay and nobody knows why they exist | Rules are text, tested and approved | [Policy as code](08-concepts-explained.md#policy-as-code-and-gitops) |

## 4.2 Seven independent layers

Each layer answers one question.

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
flowchart LR
    IN["7. Intent<br/>decides the rules"] -- "approved policy" --> BLOCK
    subgraph BLOCK["Layers 1 to 5 enforce"]
        direction LR
        E["1. Edge"] ~~~ I["2. Identity"] ~~~ C["3. Control"] ~~~ N["4. Network"] ~~~ K["5. Kernel"]
    end
    BLOCK -- "events" --> T["6. Telemetry<br/>watches"]
    T -- "incidents and drift" --> IN
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class E,I,C,N,K k
    class IN,T d
```

The three groups form a loop: decide, enforce, watch, and decide better.

### How independent are they really?

Independence is our first goal, so we looked for what the layers share. This matrix is the honest answer.

| Shared by several layers | Layers | What could fail together | What limits it |
| :-- | :-- | :-- | :-- |
| Envoy | Edge, Control | One flaw opens the entrance, the services and the way out | Inside a cluster, Cilium checks calls instead. OPNsense, the firewall between the zones, is another product behind both |
| Cilium | Network, Control, Telemetry (Hubble) | Inside a cluster, connections and requests are open, and nobody sees it. We accepted this in [ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md) | Envoy at the cluster borders, firewalls, Kyverno, and Zeek at the zone borders |
| The Linux kernel | Network, Kernel | An attacker with kernel rights stops both, including Tetragon and SELinux or AppArmor | Signed host images, and OPNsense between the zones, which runs on FreeBSD |
| The pipeline and Forgejo | All | A harmful change reaches every layer | Second approval, signatures, separate runners |
| OpenTelemetry Collector | Telemetry, and through it what every layer reports | Enforcement continues, but the signals from a node vanish together ([ADR-0018](../adr/0018-collect-telemetry-with-the-opentelemetry-collector.md)) | An alert when a source goes silent, and Zeek, which does not pass through the nodes |
| SPIRE | Edge, Identity, Control | No certificates, so no calls | One server in each cluster, and a repair within hours |

[Risks R2, R5, R13, R17 and R18](11-risks-and-technical-debt.md) follow from this table.

## 4.3 Principles

A principle settles a discussion before it starts.

| ID | Principle | Consequence |
| :-- | :-- | :-- |
| P1 | Separate decision from enforcement | Enforcement continues when the management systems are down |
| P2 | Identity, not location | An address never grants access by itself |
| P3 | Default deny, in and out | Every allowed flow is listed and has an owner |
| P4 | Independent layers | One stolen credential must not open two layers |
| P5 | Fail closed where the risk warrants it | Written down for each component ([ADR-0016](../adr/0016-fail-closed-fail-static-or-fail-loud.md)) |
| P6 | Policy is reviewed code | An emergency change goes back to its source of truth |
| P7 | Open source | A component without an OSI-approved licence needs its own ADR |
| P8 | Reuse first | Our own code is mainly glue between open-source projects ([ADR-0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md)) |
| P9 | Own code in Rust | Policy and configuration keep the language of the project that reads them ([ADR-0007](../adr/0007-write-our-own-code-only-in-rust.md)) |

Which principle serves which [quality goal](01-introduction-and-goals.md#14-quality-goals)?

| | Independence | Verifiability | Continuity | Operability |
| :-- | :-: | :-: | :-: | :-: |
| P1 Decision apart from enforcement | ● | | ● | |
| P2 Identity, not location | ● | ● | | |
| P3 Default deny | ● | ● | | |
| P4 Independent layers | ● | | ● | |
| P5 Fail closed where warranted | ● | ● | against | |
| P6 Reviewed code | | ● | | ● |
| P7 Open source | | ● | | ● |
| P8 Reuse first | | | | ● |
| P9 Own code in Rust | | ● | | ● |

P5 works *against* continuity: refusing is safer, and it also stops work. That is why ADR-0016 decides it for each kind of component.

## 4.4 Reuse, and connect with Rust

The controls come from existing open-source projects, listed per layer in [Layers and projects](../layers/README.md). Our own code is written only where one project's output must become another's input and nobody does it yet.

We checked four candidates for own code. Three were dropped:

| Candidate | Result |
| :-- | :-- |
| Export a fixed version of the network intent | **Keep.** Designed in [section 5.4](05-building-block-view.md#54-our-own-code-the-intent-exporter) |
| Report rules without an owner or a reason | Becomes one check inside that exporter |
| Apply workload registrations from Git | Dropped. SPIRE Controller Manager does it |
| Report log sources that went silent | Dropped for now. Try the alert rules of vmalert and Wazuh first |
