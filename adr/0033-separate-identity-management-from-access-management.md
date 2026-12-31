# 33. Separate identity management from access management

Date: 2026-12-30

## Status

Accepted

## Context

Principle P2 says that identity counts, and not location. An address never grants access. This makes identity the perimeter: the line that an attacker must cross is no longer the edge of a network, but the proof of who is asking.

Whoever controls that line controls everything behind it. Two different questions meet there:

- **Identity management:** who or what *exists*, who is responsible for it, and what is it *entitled* to? This changes over days and months.
- **Access management:** is this really that identity, and may it do *this*, *now*? This is decided at every request.

If one system answers both, whoever takes it over can invent an identity and let it in. No other part would disagree. KINETIC separates decision from enforcement (P1), and does not yet say that these two must be separate. ADRs [0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md) to [0032](0032-give-end-user-devices-their-own-identity-starting-with-linux-administrator-workstations.md) all depend on it.

## Decision

**Identity is the perimeter. Identity management says who exists and what they are entitled to. Access management decides, at every request, whether they may act now. No product, credential or administrator does both.**

```mermaid
flowchart LR
    subgraph I["Identity management: who exists, entitled to what"]
        P["People and AI agents<br/>midPoint"]
        W["Workloads<br/>registrations in Git"]
        D["Machines and devices<br/>Nautobot"]
    end
    subgraph A["Access management: is it them, and may they now"]
        K["Prove<br/>Keycloak, SPIRE"] --> O["Decide<br/>OPA, allowlists,<br/>suspensions"] --> E["Enforce<br/>Envoy, Cilium"]
    end
    P --> K
    W --> K
    D --> K
    E --> R["Resource"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class P,W,D h
    class K,O,E k
    class R n
```

| | Identity management | Access management |
| :-- | :-- | :-- |
| **Answers** | Who exists, who owns it, which role, until when | Is it them, and may they do this now |
| **People, AI agents** | midPoint, and the account sources that it fills | Keycloak, OPA, Envoy |
| **Workloads** | Registrations in Git | SPIRE, Envoy, Cilium |
| **Machines, devices** | Nautobot | SPIRE, OPA, Envoy |
| **Ends trust by** | Closing the identity: it is no longer needed | Suspending it: it is not trusted now |
| **Gives it back by** | A new decision about entitlement | Reauthorisation |
| **When it is down** | Nothing new. Everybody keeps working | Requests are refused |

midPoint, suspension and the identity of devices are proposed in ADRs 0029, 0031 and 0032, and are not accepted with this record. The division holds whichever product does the work.

### Rules

1. **Both must say yes.** An entitlement without proof opens nothing, and neither does proof without an entitlement.
2. **Facts flow one way,** from identity management to access management. Back come only reports, such as when an account was last used.
3. **Access management invents nobody.** Keycloak has no self-registration and no accounts of its own, except the emergency account. SPIRE issues only what is registered.
4. **Identity management lets nobody in.** midPoint issues no token, and has no right to change a realm, a sign-in rule or a policy.
5. **Separate administrators.** Nobody holds a standing administrator role on both sides. A small team that cannot do this writes the exception down, and a second person approves each change.
6. **A suspension does not touch the identity, and a role does not lift a suspension.**
7. **It holds for every kind of identity,** and in each of the three chains of [ADR-0030](0030-separate-everyday-privileged-and-root-access-into-three-trust-chains.md).

### The network borders stay

"Identity is the perimeter" says what may *grant* access. It does not say that nothing else may *refuse* it. A stolen identity passes an identity check. The zones ([ADR-0015](0015-five-zones-with-default-deny-between-them.md)) and the limits in the kernel then still hold it back, as P4 asks.

### One exception

The out-of-band road ([ADR-0034](0034-reach-consoles-out-of-band-with-guacamole-when-identity-services-are-down.md)) keeps its own few accounts and checks them itself, because it must work when both sides are down.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **Separate, for every kind of identity** | An intruder needs both sides to invent somebody. Each can fail, change or be replaced alone | More systems, and a delay between them |
| One product for both, for example Keycloak alone | One system to run | One break-in opens the perimeter. Against P1 and P4 |
| Separate for people only | Less work | Workloads and AI agents are many, and act without a person watching |

## Consequences

**Easier:** Saying who is responsible for a wrong access: the entitlement or the decision. Suspending quickly without harming the record of who somebody is. Replacing Keycloak or midPoint without the other.

**Harder:**

- **Two groups of administrators,** where a small team would like one.
- **A delay.** A role that is taken away in midPoint counts only when Keycloak and OPA know it. The suspension list is the quick way.

**What it does not solve:**

- **Keycloak and SPIRE hold signing keys.** Whoever steals one can forge a proof for an identity that exists. Separation limits this only if OPA also compares the claim with the entitlement. Whether it should do so for privileged access is open.
- **The clients of AI agents.** midPoint would create them in Keycloak ([ADR-0031](0031-govern-the-identities-of-people-and-ai-agents-with-midpoint.md)). The right to manage clients may reach further than rule 4 allows. This must be tested, or go through a small service in between.
- **The hardware key of a person** is registered in Keycloak, although it belongs to the identity. For privileged accounts a second person must be present.

**Follows from this decision:** principle P2 names the perimeter, a new principle P10 names this separation, and sections 4, 5, 8 and 12 and the layers Identity, Edge, Control and Intent follow. None of these has been changed yet. The principles change once, together with those of the other records on identity.

## Verification

Nothing has been built or tested. Before this counts as working, show that:

1. an account that is made directly in Keycloak, with a valid sign-in, opens nothing and raises an alert;
2. midPoint's credentials can change no realm, sign-in rule or policy, and issue no token;
3. an identity with a role but no proof is refused, and so is one with proof but no role;
4. with identity management switched off, people who have access keep it;
5. a suspended identity is unchanged in midPoint, Git or Nautobot;
6. no person has a standing administrator role on both sides, read from the systems themselves.

Checks 1 to 4 and 6 still have to become numbered requirements.

## Sources

Read on 2026-12-30.

- [NIST SP 800-207, Zero Trust Architecture](https://csrc.nist.gov/pubs/sp/800/207/final): away from network perimeters, towards users, assets and resources
- [NIST SP 800-207A](https://csrc.nist.gov/pubs/sp/800/207/a/final): from network parameters to identities, for users and for services
- [Principles of KINETIC](../arc42/04-solution-strategy.md#43-principles)
- The division, the rules and the comparison of the options are our own assessment.
