---
type: architecture
scope: Architecture
subject: "The intentional architecture: one model behind all decisions, and what must be settled before building"
artifact: arc42-04-intentional-architecture
status: draft
owner: "@atterdag"
concepts: [arc42, architecture, zero-trust, defence-in-depth, roadmap]
tags: [architecture, kinetic, arc42]
sources:
  - "[NIST SP 800-207, Zero Trust Architecture](https://csrc.nist.gov/pubs/sp/800/207/final)"
date: 2026-12-30
---

# 4.5 The intentional architecture

Part of the [solution strategy](04-solution-strategy.md) in the [arc42 documentation](README.md).

**You learn here:** the one model that all decisions serve, which abilities it needs, where the decisions still disagree, and what comes now, next and later.

An **intentional architecture** is the part of a design that is decided on purpose, before building. Everything else may grow while people build. This page holds the whole on one page. The [decisions](09-architecture-decisions.md) hold the reasons, and the [runway](07-runway.md) holds the order.

**Status:** proposal. It rests on ADRs 0030, 0033, 0034, 0038 and 0039, which are accepted, and on ADRs 0029, 0031, 0032 and 0035 to 0037, which are proposed. If one of those is rejected, this page changes.

## The model in five sentences

1. **Nothing is trusted by itself.** Each person, device, program and change has a declared role ([ADR-0038](../adr/0038-trust-nothing-by-itself-and-act-when-anything-leaves-its-declared-role.md)).
2. **Access is a chain of proofs through independent layers.** Each link is checked at each call.
3. **Whoever leaves the role breaks the chain,** and it can be closed at any link.
4. **Trust can come back,** in a way that fits the violation.
5. **The aim is time.** An intruder is slowed and watched, while we decide and recover.

```mermaid
flowchart LR
    G["<b>1. Govern</b><br/>who exists,<br/>in which role"] --> P["<b>2. Prove</b><br/>who is it,<br/>right now"] --> D["<b>3. Decide and<br/>enforce</b><br/>at each call"] --> S["<b>4. See</b><br/>what left<br/>its role"] --> R["<b>5. Respond</b><br/>suspend, slow,<br/>steer"]
    R -- "prove anew" --> P
    R -- "correct the role" --> G
    C["<b>6. Change</b><br/>only through gates"] -.-> G
    C -.-> D
    X["<b>7. Recover</b><br/>works without<br/>all the others"] -.-> P
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class G,P,D,S,R k
    class C d
    class X h
```

## Seven abilities

The [seven layers](04-solution-strategy.md#42-seven-independent-layers) are the slices: *where* something is stopped. The seven abilities are the cycle: *what* the whole must be able to do. An ability uses several layers.

| Ability | Must be able to | Products, by [ADR-0035](../adr/0035-judge-each-product-by-the-capability-that-it-provides.md) only candidates until shown | Decided in | Runway |
| :-- | :-- | :-- | :-- | :-- |
| **1. Govern** | Say who exists, who owns them, and what they are entitled to | midPoint, a privileged directory, Nautobot, Git | 0002, 0030, 0033. **Proposed:** 0031 | EN7, EN14, EN15 |
| **2. Prove** | Show at each sign-in and each call who it is, and from which device | Keycloak, SPIRE, TPM | 0014, 0030. **Proposed:** 0032 | EN4, EN5, EN17 |
| **3. Decide and enforce** | Refuse everything outside the role, at several independent places | Envoy, OPA, Cilium, NetBird, OPNsense, Kyverno, Tetragon, SELinux or AppArmor | 0010, 0015 to 0017, 0025, 0026, 0028, 0038, 0039 | EN8 to EN11 |
| **4. See** | Tell a person in time | OpenTelemetry Collector, VictoriaMetrics, VictoriaLogs, vmalert, Alertmanager, ntfy, Perses, Hubble, Zeek, Suricata | 0018, 0019, 0024, 0027 | EN6, EN8 |
| **5. Respond** | Suspend, slow and steer | Own controller, decoys | **Proposed:** 0029, 0036 | EN16, EN18 |
| **6. Change** | Let nothing in that has not passed the gates, and let only systems deploy | Forgejo, OpenBao, cosign, Trivy, Gitleaks, Flux, Kairos, OpenTofu, Ansible, Batfish | 0002, 0004, 0005, 0009, 0011, 0012. **Proposed:** 0037 | EN2, EN3, EN11 |
| **7. Recover** | Get in, and start again, when all else is down | Guacamole on a separate road, the seed, backups | 0023, 0034 | EN2, EN3, EN13 |

The runway's first and last enabler belong to all: EN1 asks whether the parts fit, and EN12 shows that the second barrier holds.

## Where the decisions still disagree

This is what stands between separate decisions and one architecture. Each must be settled before the part that it concerns is built.

| | Conflict | Proposal | Settle before |
| :-: | :-- | :-- | :-- |
| 1 | **Calls inside a cluster.** [ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md) let Cilium alone decide. ADR-0038 wants the called service to check an identity | **Settled** by [ADR-0039](../adr/0039-let-the-called-service-check-the-identity-of-its-caller.md): the service checks, and Cilium is the fallback | EN9 |
| 2 | **Zones.** [ADR-0015](../adr/0015-five-zones-with-default-deny-between-them.md) has five. The out-of-band road is an island outside them, and decoys stand inside them | **Settled** by [ADR-0034](../adr/0034-reach-consoles-out-of-band-with-guacamole-when-identity-services-are-down.md): the island is the only exception. Decoys are no zone | EN13 |
| 3 | **Runners.** [ADR-0012](../adr/0012-host-git-pipeline-and-registry-with-forgejo.md) has two groups, and a test showed that three are needed | Accept the third group from [ADR-0037](../adr/0037-treat-every-change-as-hostile-until-it-has-passed-the-gates.md) | EN3 |
| 4 | **One Keycloak for three realms.** The realms were separate, and the program and its database were not. That strained principle P4 | **Settled** by [ADR-0030](../adr/0030-separate-everyday-privileged-and-root-access-into-three-trust-chains.md): the privileged realm has a Keycloak of its own | EN4 |
| 5 | **Too many parts.** The proposals add at least four systems. [Quality goal 4](01-introduction-and-goals.md#14-quality-goals) says that a small team must be able to run it | Every ability has a smallest version. midPoint, the controller and decoys wait until people are at their limit doing it by hand | EN15 |
| 6 | **Principles.** The proposals ask for new ones: identity management apart from access management, and buying time. P2, P3 and P6 change | Change section 4.3 once, when the records are decided, and not record by record | EN2 |

## Now, next, later

The order follows the runway. Only one group is worked on at a time. A group is finished when its gates are open.

| | What | Why here | Finished when |
| :-- | :-- | :-- | :-- |
| **Now** | **Settle the design.** Decide ADR-0037, and conflicts 3 and 6. **Answer the open questions of EN1** on throwaway machines | Every later part rests on these. An error costs a page now, and a rebuilt platform later | No accepted decision contradicts another. EN1 has four answers, and the questions under ["Test these first"](07-runway.md#test-these-first-as-part-of-en1) have an answer or a date |
| **Next** | EN2, EN3, EN13, EN14, EN4 | A known beginning, signed delivery, a way to repair, and one way in | The platform rebuilds itself, and administrators have one way in and one emergency road |
| **Later** | EN5 to EN12 and EN15 to EN18, in the order of the runway | They need what comes before | Their gates |

**Two actions do not wait:** take management pages off the internet, and require a phishing-resistant sign-in for administrators ([why](07-runway.md#do-not-wait-for-the-runway)).

## From this page to work

- **This repository** says what is built, why, and in which order. It holds no list of tasks.
- **Each implementation repository** has its own issues. An issue names the enabler and the gate or requirement that it serves. An issue that serves none is a question for the architecture first.
- **What was built before this page** is judged in the same way: which ability does it serve, which requirement does it show, and is it its turn? It is then kept, paused, changed or ended.
