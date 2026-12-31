# 29. Suspend a suspect identity until it is reauthorised

Date: 2026-12-30

## Status

Proposed

## Context

KINETIC refuses harmful actions by itself, and then tells a person ([section 6.7](../arc42/06-runtime-view.md#67-an-attack-that-is-stopped-and-seen)). It does not stop *trusting* whoever tried. An attacker who was refused once keeps the same identity, and can try the next thing until somebody acts. The [reference threat](../arc42/08-threat-model.md#the-reference-threat) needs less than three hours to reach privileged access.

Three kinds of identity can be suspect:

| Kind | Examples | Proves itself with |
| :-- | :-- | :-- |
| **Human** | An employee, an administrator | A sign-in at Keycloak |
| **Non-human** | A service, an AI agent | A SPIRE certificate, or a token of its own client |
| **Machine** | A cluster node, an administrator's computer | A TPM or node token, or the key of its private network address |

The usual answer is to *delete* something: the account, the registration, the device. That has two faults. It is hard to undo, so people hesitate and machines must not do it alone. And it is slow, because a certificate or token that was already issued stays valid until it expires, up to 4 hours for a workload ([ADR-0014](0014-one-spiffe-trust-domain-per-environment.md)).

## Decision

**A violation breaks the trust chain: the identity is marked as suspended, and every enforcer refuses it until it has been reauthorised. Nothing is deleted. How trust is established again depends on the violation.**

```mermaid
flowchart LR
    T["<b>Trusted</b>"] -- "violation" --> S["<b>Suspended</b><br/>refused at the<br/>next request"]
    S --> R1["<b>1. Renew</b><br/>prove it again"]
    S --> R2["<b>2. Review</b><br/>a second person<br/>decides"]
    S --> R3["<b>3. Rebuild</b><br/>new keys or a<br/>clean machine"]
    R1 --> T
    R2 --> R1
    R3 --> R2
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class T h
    class S d
    class R1,R2,R3 k
```

### How trust is established again

| Level | For a violation such as | Human | Non-human | Machine |
| :-- | :-- | :-- | :-- | :-- |
| **1. Renew** | Something unusual, with no sign that anybody else is in control: a sudden change of place, many refused requests | Signs in again with the key or passkey. An open session is not enough | Not available: it renews its certificate by itself, so that proves nothing new | Its user signs in again |
| **2. Review** | A harmful action that was refused: a shell in a web service, a call to an unlisted destination | A second person confirms, then level 1 | The owner explains, a second person approves, and it is started again from its signed image | The same, and the machine is checked |
| **3. Rebuild** | Signs that a key, a session or the machine is in other hands | New hardware key registered, then level 2 | New image or new credentials, then level 2 | Installed again from a signed image, attested again, then level 2 |

The alert rule names the level. A person can raise it at any time. To lower it takes a second person.

### How it works

```mermaid
flowchart LR
    subgraph TZ["Telemetry zone"]
        V["Alert state"]
    end
    subgraph P["Platform zone"]
        C["Suspension<br/>controller"] --> L["Signed list of<br/>suspended<br/>identities"]
        G["Git: approved<br/>reauthorisations"] --> C
    end
    subgraph EA["Edge, Application and Platform"]
        O["OPA"] --> E["Envoy<br/>refuses"]
    end
    C -- "asks, read only" --> V
    O -- "fetches every<br/>few seconds" --> L
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class V,O,E k
    class C,L h
    class G n
```

1. **One list, and only one program writes it.** An entry holds the identity, the time, the level and the alert. It holds no permission: the list can only take trust away.
2. **The controller has no key to any other system.** It cannot change SPIRE, Keycloak, NetBird or a policy. It reads alert state with a read-only account ([ADR-0027](0027-show-telemetry-with-perses-and-alert-with-vmalert.md)), and signs the list.
3. **OPA fetches the list, and Envoy asks OPA for each request.** So a suspension counts at the next request, although the certificate or token is still valid.
4. **Level 1 needs no person.** Keycloak writes the time of the last real sign-in into its tokens (`auth_time`). OPA accepts a token again when that time is later than the suspension. Renewing a token does not change it, so an open session does not help.
5. **Levels 2 and 3 end in Git.** The reauthorisation names the suspension, and is approved by a person who is neither the suspect nor the owner. The controller removes an entry only with such an approval.
6. **A suspension follows the chain.** By default it covers one identity in one realm ([ADR-0030](0030-separate-everyday-privileged-and-root-access-into-three-trust-chains.md)). From level 2 it covers all accounts of that person, and every AI agent that acts for them. [ADR-0031](0031-govern-the-identities-of-people-and-ai-agents-with-midpoint.md) proposes where that relation is kept.

### Where the chain can be closed

A trust chain passes several places, like a hole through [slices of cheese](../arc42/08-concepts-explained.md#the-picture-slices-of-cheese). It is closed when *one* of them closes. The list says who is suspended, and each place acts on it in its own way:

| Place | How it closes | Works on | When |
| :-- | :-- | :-- | :-- |
| **Gateway and service:** Envoy with OPA | Refuses the request | Every kind of identity | First. The basis of this decision |
| **Sign-in:** Keycloak | Ends the session, and gives no new token | Humans, AI agents | Next |
| **Private network:** NetBird | Moves the device to a group that reaches nothing | Devices | Next |
| **Inside a cluster:** Cilium | Refuses calls from the workload | Workloads | Later |
| **Proof of a machine:** SPIRE | Bans the node, so that it cannot prove itself again | Nodes, devices | Later, by a person |
| **End-user device** | Locks the session and closes the tunnel | Humans, devices | Later. A help, and never the only place |

- **One closed place stops the chains that pass it, and no others.** An attacker may have another way that goes around it. So a suspension closes *all* places that can act, and the nearest one to the resource counts most.
- **The device counts least.** Whoever controls it can move its slice back.
- **Each place reads the list itself.** Where a product cannot do that, a small helper does it, with the right to change that one place and nothing more. No program holds the keys to two (P4).
- **Closing is quick, and opening is careful.** Any place may close alone. All open again only after the reauthorisation above.

A suspension is a decision of access management. The identity itself, and what it is entitled to, stay as they are ([ADR-0033](0033-separate-identity-management-from-access-management.md)).

It is our own code, so it is written in Rust ([ADR-0007](0007-write-our-own-code-only-in-rust.md)). It belongs to the Telemetry layer, in the role of incident response.

### What it may do without a person

A suspension can be undone, so a program may start one. It can still stop work, so it has limits:

- **Two different sources** must report the same identity within 10 minutes, for example Tetragon and a service proxy. One source is enough only for level 1.
- **At most two automatic suspensions in an hour** at levels 2 and 3. After that it asks a person.
- **Each service has a setting in Git:** suspend, or ask first. All copies of a service share one name, so a suspension stops all of them.
- **Never closed as a whole automatically:** the emergency account, and the parts that all others need, such as Keycloak, the controller and the road to Telemetry. They are not trusted more than others. Their forbidden action is refused, and the copy that tried it is replaced ([ADR-0038](0038-trust-nothing-by-itself-and-act-when-anything-leaves-its-declared-role.md)).
- **It starts by watching.** For a full business cycle it only reports what it would have suspended.

### When it fails

| Failure | Effect |
| :-- | :-- |
| The controller stops | The last list stays in force, and no new entry is made. The alert still reaches a person, and the silence raises an alert of its own |
| OPA cannot fetch the list | It keeps the last one. A new copy of OPA that never had a list refuses |
| The controller is stolen | It can suspend healthy identities, or drop a suspension. It can never give an identity more than it had before |

This follows [ADR-0016](0016-fail-closed-fail-static-or-fail-loud.md).

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **A list of suspended identities that every enforcer asks** | One idea for humans, non-humans and machines. Works at the next request. Reversible | Reaches only what passes an Envoy with OPA. Own code |
| Delete the account, registration or device in each system | No new part. Also reaches systems without Envoy | One program with keys to all of them, against P4. Issued certificates and tokens live on. SPIRE Controller Manager creates entries to match what is declared, so we expect it to put a deleted one back |
| Remove only the administrator's device from NetBird | Small reach, quick | Says nothing about the identity, which can act from elsewhere. Does nothing for services and AI agents |
| Shorter lifetimes, and no suspension | Nothing to build | A SPIRE outage stops services sooner (R16), and a program that is still in place simply renews |
| Alerts only, as now | No new way to cause an outage | An intruder stays trusted until somebody wakes up |

## Consequences

**Easier:** Acting early, because a mistake costs a new sign-in or an approval and not a restored account. Saying what must happen before somebody is trusted again.

**Harder:**

- **OPA is needed in more places.** Today it runs only where a decision depends on users or data. Every entrance must now ask: the edge gateway, the outbound proxy, calls between clusters and management interfaces.
- **One new flow between zones:** Platform to Telemetry, to read the state of alerts. Fetching the list uses the flow that already carries policy.
- **Rules for each violation** must be written and practised.
- **One more program of our own** (risk R1), and a small helper for each further place.

**Not solved:**

- **Calls inside a cluster.** They go through Cilium, which does not ask OPA ([ADR-0017](0017-use-cilium-service-mesh-between-services.md)). [ADR-0039](0039-let-the-called-service-check-the-identity-of-its-caller.md) decides that the called service checks the identity itself, which closes this gap once it is built. Until then, a suspended service can still call its neighbours, and a person must refuse it with a rule in Git.
- **Cluster nodes.** Envoy sees the workload and not the machine below it. A person empties the node, and evicts it in SPIRE, so that it must attest again. SPIRE can also ban a node, which prevents that.
- **An administrator's computer** is known by its private network address. A router that hides addresses (*masquerade*) breaks that link. [ADR-0032](0032-give-end-user-devices-their-own-identity-starting-with-linux-administrator-workstations.md) proposes an identity for the device.
- **Programs with their own session,** such as Forgejo, and access without HTTP, such as SSH. An Envoy in front covers the first. For the second, closing the private network cuts the way there, and has not been tested.
- **Long connections.** Envoy asks when a request starts. A stream that is already open continues, so it needs a longest duration.
- **A new copy of a service while Platform is down** has no list, and refuses. A copy of the list in each cluster would solve it.

**Would change if accepted:** the Telemetry, Control and Edge layers, sections 5 to 8, the flow matrix, risks R1 and R7, a new risk for false suspensions, the runway (after EN8, EN9 and the governance of ADR-0031), and the C4 model. None of these has been changed yet.

## Verification

Nothing has been built or tested. Before this counts as working, show that:

1. a suspended human, service and AI agent are each refused while their token or certificate is still valid, and the time from event to refusal is measured;
2. at level 1, renewing a token does not help, and a new sign-in with a key does;
3. at levels 2 and 3, a new sign-in alone does not help, and the suspect cannot approve the reauthorisation;
4. the identity has the same access after reauthorisation as before, and no more;
5. the controller's own credentials change nothing in SPIRE, Keycloak, NetBird or Git;
6. a third automatic suspension at level 2 within an hour is not made, and a person is asked;
7. a list with a wrong signature is ignored, and with the controller stopped the last list still counts;
8. events of a suspended service still reach Telemetry;
9. closing each place alone stops a chain that passes it, and the credentials of one helper change nothing in another place;
10. each level has been practised once for each kind of identity, with the time written down.

Checks 1 to 5 become numbered requirements if this record is accepted.

## Sources

Read on 2026-12-30.

- [OPA: fetching, signing and keeping bundles](https://www.openpolicyagent.org/docs/management-bundles), and [OPA with Envoy](https://www.openpolicyagent.org/docs/envoy)
- [Envoy: external authorisation](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/ext_authz_filter)
- Keycloak: [`auth_time` in tokens](https://www.keycloak.org/docs/latest/upgrading/index.html), and [sessions and revocation](https://www.keycloak.org/docs/latest/server_admin/index.html)
- [SPIRE server: lifetimes, and evicting or banning a node](https://github.com/spiffe/spire/blob/main/doc/spire_server.md)
- [SPIRE Controller Manager: reconciliation](https://github.com/spiffe/spire-controller-manager#reconciliation)
- [NetBird: masquerade](https://docs.netbird.io/manage/network-routes/routing-traffic-to-private-networks)
- [J. Reason, *Human error: models and management*, BMJ 2000](https://pmc.ncbi.nlm.nih.gov/articles/PMC1117770/): the picture of the slices
- The three levels, the places, the limits and the comparison of the options are our own assessment. The numbers are starting points.
