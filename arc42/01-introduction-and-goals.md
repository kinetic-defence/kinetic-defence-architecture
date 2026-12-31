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

**You learn here:** which problem KINETIC addresses, its answer on one page, and what matters most when two wishes conflict.

**Status:** first draft of a target design. The maintainer has decided on ADRs 0001 to 0028, 0030, 0033, 0034, 0038 and 0039: 31 are accepted, 0003 is superseded and 0013 is rejected. ADRs 0029, 0031, 0032 and 0035 to 0037 are proposed. Only the runway shows where they would fit. A prototype is being built and tested in a test lab, and cannot demonstrate the architecture yet ([status and ambition](../README.md#status-and-ambition)). Some connections were [tried on throwaway machines](08-integration.md#what-the-first-test-showed).

## 1.1 The problem

An organisation's systems used to be in one building, behind one entrance. Now they are spread over clouds, branch offices and suppliers. There is no single entrance to guard.

At the same time, attackers work faster. The FBI reports on ARTEX, an attack tool that uses AI agents: some intrusions reached privileged access in under three hours. A person who reads an alert the next morning is too late.

A break-in rarely is one step. It is a chain, and each link needs the one before:

```mermaid
flowchart LR
    A["Find an<br/>open door"] --> B["Run own<br/>program"] --> C["Take a<br/>password"] --> D["Move to the<br/>next system"] --> E["Copy data out,<br/>or destroy it"]
    A1["Edge"] -.-> A
    B1["Kernel"] -.-> B
    C1["Identity"] -.-> C
    D1["Network, Control"] -.-> D
    E1["Edge, Telemetry"] -.-> E
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A,B,C,D,E d
    class A1,B1,C1,D1,E1 k
```

That is good news for the defender: breaking *one* link is enough. The dark boxes are the attacker's steps, and the blue ones the KINETIC layer that works against each.

## 1.2 The answer on one page

KINETIC Defence is an open-source reference architecture for **defence in depth**: several independent controls, designed so that the failure of one is not the failure of all. It assumes that every layer will fail one day.

![KINETIC on one page](../assets/diagrams/one-page-overview.svg)

The name stands for the seven layers: **K**ernel, **I**dentity, **N**etwork, **E**dge, **T**elemetry, **I**ntent and **C**ontrol. In four sentences:

1. Access follows a proven identity, never an address.
2. What is not listed is refused, on the way in and on the way out.
3. Harmful behaviour is stopped where programs run.
4. Rules change only through a test and a second person.

Are some words new? [The ideas, explained](08-concepts-explained.md) builds them up from the beginning.

## 1.3 Requirements overview

KINETIC has 57 numbered requirements, each with a way to verify it. They live in the [layer documents](../layers/README.md). In short, the architecture must:

1. limit what is reachable, and verify every user and request that enters;
2. give each workload (a running program) a provable, short-lived identity;
3. allow only listed connections and listed calls;
4. stop harmful behaviour while software runs;
5. tell a person quickly when a layer fails, and make recovery possible;
6. change policy only through tests and approval;
7. show by regular tests that a second layer holds when the first one fails.

## 1.4 Quality goals

When two goals conflict, the higher one wins. [Section 10](10-quality-requirements.md) turns them into checks. The order is a proposal.

| Rank | Goal | Meaning | What it costs |
| :-- | :-- | :-- | :-- |
| 1 | Independence | One failed layer or stolen credential does not open a second layer | More products, and separate credentials |
| 2 | Verifiability | Every requirement can be shown to pass or fail | Tests must be written and run |
| 3 | Continuity | Enforcement continues when the management systems are down | Quick changes are harder |
| 4 | Operability | A small team can run the selected parts | Some useful parts are left out |

## 1.5 Stakeholders

| Who | What they need | Start with |
| :-- | :-- | :-- |
| Newcomer | The ideas, without prior knowledge | [The ideas, explained](08-concepts-explained.md) |
| Architect | Decisions with their reasons, and visible gaps | [Section 4](04-solution-strategy.md), [section 9](09-architecture-decisions.md) |
| Engineer | One owner for each policy, a tested way to change it, and an order to build in | [Section 5](05-building-block-view.md), [Intent](../layers/intent.md), [the runway](07-runway.md) |
| Approver | A clear view of what a change does before it is deployed | [Section 6.5](06-runtime-view.md#65-a-firewall-change) |
| Security analyst | Alerts that name a recipient and an action | [Section 6.7](06-runtime-view.md#67-an-attack-that-is-stopped-and-seen) |
| Contributor | Rules for code, projects and documents | [AGENTS.md](../AGENTS.md) |
