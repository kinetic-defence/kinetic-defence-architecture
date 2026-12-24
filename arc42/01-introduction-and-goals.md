---
type: architecture
scope: Architecture
subject: "arc42 section 1: what KINETIC is for, its quality goals and stakeholders"
artifact: arc42-01-introduction-and-goals
status: draft
owner: "@atterdag"
concepts: [arc42, goals]
tags: [architecture, kinetic, arc42]
sources:
  - "[FBI FLASH-20261113-001, ARTEX](https://www.ic3.gov/csa/2026/261113.pdf)"
date: 2026-12-24
---

# 1. Introduction and goals

Part of the [arc42 documentation](README.md).

KINETIC Defence is an open-source reference architecture for defence in depth. This section says which problem it addresses and what matters most in its design.

**Status:** first draft. ADRs 0006 to 0008 are accepted, and all other decisions are proposed. Nothing is built or tested.

## 1.1 The problem and the answer

- **Situation:** estates span clouds, clusters, on-premises and branch networks. There is no single perimeter to defend.
- **Complication:** attack frameworks run by AI agents automate intrusion. The FBI reports that some intrusions reached privileged access in under three hours.
- **Resolution:** give access by verified identity, deny by default, block harmful behaviour in the kernel, and change policy only through a tested pipeline.

**KINETIC** stands for its seven layers: Kernel, Identity, Network, Edge, Telemetry, Intent and Control. Each is designed on the assumption that another has failed.

## 1.2 Requirements overview

KINETIC has 39 numbered requirements, each with a way to verify it. They live in the [layer documents](../layers/README.md). In short, the architecture must:

1. limit what is reachable, and verify every user and request that enters;
2. give each workload a provable, short-lived identity;
3. allow only listed connections and listed calls;
4. stop harmful behaviour while software runs;
5. tell a person quickly when a layer fails, and make recovery possible;
6. change policy only through tests and approval.

## 1.3 Quality goals

When two goals conflict, the higher one wins. [Section 10](10-quality-requirements.md) turns them into checks. The order is a proposal.

| Rank | Goal | Meaning |
| :-- | :-- | :-- |
| 1 | Independence | One failed layer or stolen credential does not open a second layer |
| 2 | Verifiability | Every requirement can be shown to pass or fail |
| 3 | Continuity | Enforcement continues when the management plane is down |
| 4 | Operability | A small team can run the selected parts |

## 1.4 Stakeholders

| Who | What they need |
| :-- | :-- |
| Architect | Decisions with their reasons, and visible gaps |
| Engineer | One owner for each policy, and a tested way to change it |
| Approver | A clear view of what a change does before it is deployed |
| Security analyst | Alerts that name a recipient and an action |
| Contributor | Rules for code, projects and documents |
