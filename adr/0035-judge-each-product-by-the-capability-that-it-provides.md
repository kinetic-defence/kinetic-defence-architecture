# 35. Judge each product by the capability that it provides

Date: 2026-12-30

## Status

Proposed

## Context

KINETIC names a product for almost every task. Each was chosen once, mostly from its documentation. The [runway](../arc42/07-runway.md) tests a product when it is built in. After that, nothing asks again whether it is still the right one.

Products change: a licence, a maintainer, a function that moves to a paid edition. Our needs change too. And a first test can already say no. This has happened: Kairos' own check of signatures failed its test, and Kyverno took over that task ([ADR-0025](0025-let-kyverno-check-every-image-that-upgrades-a-cluster-node.md)).

If the design is a list of products, each such change is a crisis. If it is a list of **capabilities**, it is an exchange of one part. A capability is something that the design must be able to do, such as "suspend an identity at its next request". It is described by requirements that can be tested, and not by the name of a product.

## Decision

**The design is a set of capabilities, each defined by requirements. A product holds its place only as long as dated evidence shows that it meets them.**

```mermaid
flowchart LR
    C["Candidate<br/>chosen on paper"] -- "tested alone" --> T["Trial<br/>on throwaway<br/>machines"]
    T -- "gate open" --> U["In use"]
    U -- "a test fails, or<br/>a signal from outside" --> W["Watch<br/>with an end date"]
    W -- "solved" --> U
    W -- "not solved" --> R["Replace"]
    T -- "fails" --> R
    R -- "next product" --> C
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class C,T k
    class U h
    class W n
    class R d
```

### One register, in Git

Each capability has one entry: its requirements, the product and version, the state, the date and link of the latest evidence, an owner, the next best product, and the enabler of the runway that builds it.

### When a product is judged

| When | What is asked | If the answer is no |
| :-- | :-- | :-- |
| **At a gate** of the runway | Does it meet the requirements of this enabler? | The gate stays shut. What depends on it waits |
| **At each new version** | Do the same tests still pass? | The old version stays |
| **Every week,** by the tests of [ADR-0022](0022-test-every-layer-continuously-in-three-ways.md) | Does the control still refuse what it must? | State *Watch*, and an alert |
| **Every three months** | Is the licence unchanged? Is it still maintained? Are known flaws fixed in time? | State *Watch* |
| **Every year** | Would we choose it again, compared with the next best? | A new ADR |

### Rules

1. **Requirements come before the product.** They are written without its name, and they do not change to fit it.
2. **Three can never be traded away:** the licence (P7), what happens when it fails ([ADR-0016](0016-fail-closed-fail-static-or-fail-loud.md)), and that it opens no second layer (P4).
3. **Evidence is a test with a date and a version.** Documentation makes a candidate and never more.
4. **Watch has an end,** at most 90 days. Then the product is either in order or replaced. Only an ADR can accept a requirement that is not met.
5. **Each entry names a way out:** the next best product, and how our data and policy leave this one.
6. **The owner of a product does not judge it alone.** A second person reads the evidence. This matters most where somebody has built the product themselves.

### The first entries: identity and access

All are **Candidate**. None has been tested.

| Capability | Product | Decisive test | Next best |
| :-- | :-- | :-- | :-- |
| Know who exists, with owner and end date | midPoint | Closes a person in both chains in one run | Apache Syncope |
| Hold privileged accounts | Internal directory, not chosen | midPoint can switch off, and not on | None yet |
| Prove a person | Keycloak | Three realms on two installations, and no token is accepted in two | Another OpenID Connect provider for one of the two |
| Prove a workload | SPIRE | A certificate from test is refused in production | None yet |
| Prove a device | SPIRE with the TPM | A normal browser shows person and device | A certificate in the TPM, without SPIRE |
| Decide on each request, and suspend | OPA with Envoy | Refuses at the next request, while the token is valid | None yet |
| Reach management interfaces | NetBird | Accepts no password | None yet |
| Repair when all of these are down | Guacamole on an island | Reaches a console with all of them switched off | An SSH jump host |

"None yet" is a finding. These are the products that would be hardest to leave.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **Capabilities with a register and set times** | A product can be exchanged without a new design. Weak choices show early | A register to keep, and tests that must stay independent of products |
| Judge once, in the ADR, as now | Less work | A choice grows old, and nobody notices |
| Judge only when something breaks | No routine | Then it is urgent, and no alternative is ready |
| A list of trends, such as a technology radar | Easy to read | Shows opinions, and not evidence |

## Consequences

**Easier:** Leaving a product in time. Answering "why do we still use this?". Turning the runway into a plan, because each capability has an owner, a test and a place in the order.

**Harder:** Writing requirements that name no product. Keeping an alternative known for each. One more routine for a small team.

**Would change if accepted:** the project tables of all layers get a state and a next best product, the register covers all seven layers, and `cargo xtask check` looks for entries without evidence, owner or date. None of this has been done yet.

## Verification

This works when:

1. every product of the design has an entry, and every entry has at least one requirement that can be tested;
2. no product is *In use* without evidence for the version that runs;
3. a test that fails on purpose moves its product to *Watch*, and raises an alert;
4. one product was exchanged in the test environment for its next best, with the time written down.

## Sources

- [Runway](../arc42/07-runway.md) and [what the first test showed](../arc42/08-integration.md#what-the-first-test-showed)
- The states, the times and the first entries are our own assessment. The times are starting points.
