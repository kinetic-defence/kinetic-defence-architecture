# 38. Trust nothing by itself, and act when anything leaves its declared role

Date: 2026-12-30

## Status

Accepted

Amended by [39. Let the called service check the identity of its caller](0039-let-the-called-service-check-the-identity-of-its-caller.md)

## Context

KINETIC follows zero trust for everybody who *asks* for something. It is less clear about the parts that *answer*. Keycloak, SPIRE, OPA and the pipeline decide about all others, and nobody asks whether they still do only what they are for. An attacker knows this, and goes for them.

NIST does not make that difference: "No asset is inherently trusted" ([SP 800-207](https://csrc.nist.gov/pubs/sp/800/207/final)). It also describes a constant cycle, in which trust is evaluated again and again.

Today the [flow matrix](../arc42/07-deployment-view.md#73-who-may-talk-to-whom) says what a *zone* may do. It does not say what one *part* may do. Tetragon and Cilium can enforce such rules, and nothing yet says what they should contain.

## Decision

**Nothing is trusted by itself: no person, device, program, code or part of KINETIC. Each has a declared role. It is verified again and again, and whatever leaves its role loses its trust until it has proven itself anew.**

```mermaid
flowchart LR
    R["<b>Declared role</b><br/>in Git"] --> V["<b>Verify</b><br/>at every request,<br/>again and again"]
    V -- "inside its role" --> G["May do<br/>this, now"] --> V
    V -- "outside its role" --> N["<b>Refused and seen</b>"]
    N --> B["<b>Chain broken</b>"]
    B --> P["<b>Prove anew</b><br/>person: reauthorise<br/>program: start clean<br/>machine: attest"]
    P --> V
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class V,P k
    class R n
    class G h
    class N,B d
```

### A declared role

For each part, Git says in one place: who may call it, whom it may call, which programs it runs, which files it writes, and which rights it holds. The rules for Cilium, Tetragon, Envoy and OPA follow from it. What is not declared is refused.

| Part | Its role | A sign that it has left it |
| :-- | :-- | :-- |
| **Keycloak** | Answers sign-in requests. Calls its database, the directory and, through the outbound proxy, the everyday sign-in service | Any other connection, a shell, a new administrator, a changed realm without a change in Git |
| **SPIRE server** | Issues what is registered | A certificate without a registration in Git |
| **OPA** | Answers yes or no. Fetches rules and the list of suspensions | Any other connection, a rule with a wrong signature |
| **midPoint** | Prepares and closes accounts | An attempt to open a privileged one |
| **Suspension controller** | Reads alerts, signs one list | A call to any system it does not read |
| **Runner** | One job, one target | A second target, a connection after the job |
| **Workstation** | Shows management interfaces to its owner | Silence of Tetragon, a changed SPIRE agent |
| **Administrator** | Works in the listed systems, from a listed device | A role that nobody approved, two places at once |

### Where implicit trust ends: at the edge of a C4 container

A container, in the sense of the [C4 model](https://c4model.com/abstractions/container), is a program or a data store that runs on its own. It is not the same as a container in Kubernetes.

| Level in C4 | Trust | Why |
| :-- | :-- | :-- |
| **Code and components,** inside one container | Implicit | They share one process and its memory. A check between them would be made by the same program that it should check |
| **Container to container,** also inside one system | Verified at each call | Here one program ends and another begins |
| **System to system, person to system** | Verified at each call | The same |

Implicit trust inside has a price: **whatever is in a container has all its rights,** each library included. Three things follow. A container has one task and few rights. What goes into it passes the gates of [ADR-0037](0037-treat-every-change-as-hostile-until-it-has-passed-the-gates.md). And its limits are set from the outside, by the kernel.

### A call carries its identity, and the service decides

```mermaid
flowchart LR
    A["Calling service"] -- "1. may I connect?" --> N["Cilium<br/><b>fallback</b>"]
    N -- "2. here is who I am,<br/>and for whom I ask" --> S["Called service<br/><b>front door</b>"]
    S -- "3. is the proof genuine,<br/>meant for me, not suspended?" --> C["Trust chain<br/>SPIRE, Keycloak"]
    S -- "4. what may they do here?" --> O["OPA"]
    S --> F["This function,<br/>this data, <b>no more</b>"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A,F n
    class N,C,O k
    class S h
```

1. **Preferred: an identity that travels with the call.** It says which service calls, and, if there is one, for which person or AI agent. Both must be allowed. Otherwise a service with many rights could be used by somebody with few.
2. **The called service has the last word.** The network and the gateway can say no. Only the service, with its own rules, says yes, and to what: this function, this data.
3. **Fallback: micro-segmentation.** Cilium says who may connect at all. It stays everywhere, as a slice of its own. Alone it is enough only for a program that cannot check an identity. Each such case is listed, with an owner and an end date.
4. **The service trusts the chain, and not the caller.** It checks the signature against the public keys of SPIRE or Keycloak, that the token is meant for *this* service, that it has not expired, and that the identity is not suspended.
5. **A bearer token works for whoever holds it,** a thief included. So it lives for minutes and is valid for one service only. Where it can be done, the caller also proves that it holds a key, with mutual TLS.
6. **A data store is a container too.** Each service has an account of its own there.

**This changes an earlier decision.** [ADR-0017](0017-use-cilium-service-mesh-between-services.md) lets Cilium alone check calls inside a cluster. It knows the caller by the labels of its pod, and no proof travels with the call. Three ways lead further:

| Way | For | Against |
| :-- | :-- | :-- |
| **The caller sends a short-lived token from SPIRE (JWT-SVID), and the service checks it. Cilium stays below** | Possible now, without a proxy in each pod. Uses parts that we have | Each service needs a library or a local check. It is a bearer token |
| An Envoy beside every service | No change to the services. Mutual TLS | The maintainer rejected this in [ADR-0013](0013-run-envoy-without-a-service-mesh-first.md) |
| Wait for mutual TLS in Cilium (ztunnel) | Nothing to build | Beta, with no known date. Proves the caller, and does not decide about functions and data |

The first is the way to go, beginning with services that hold sensitive data or can change others. [ADR-0039](0039-let-the-called-service-check-the-identity-of-its-caller.md) says how, what changes in ADR-0017, and why a token between services lives for three hours and not for minutes.

### Verified again and again

| How often | What is proven anew |
| :-- | :-- |
| **Each request** | Identity, entitlement and suspension, at Envoy and OPA |
| **Each action in the kernel** | The declared role, by Tetragon and Cilium |
| **Every few hours** | Programs, by a new certificate. People, by a new sign-in |
| **Each start** | The image, by its signature and origin. The machine, by its attestation |
| **Each day** | That what runs is what Git declares |

### The consequence

It is the same for all, with the levels of [ADR-0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md): refused at once, seen at once, and the chain is broken. What differs is how a part comes back.

**Parts that many others need** cannot simply be stopped. If one wrong connection of Keycloak ended all sign-ins, an attacker would only have to cause that connection. So for them:

1. the action is refused, always and at once;
2. the *copy* that did it is cut off, kept for study, and replaced by a clean one from its signed image. The other copies go on;
3. if a second copy does the same, a person decides within minutes: go on, or close the service and use the [out-of-band road](0034-reach-consoles-out-of-band-with-guacamole-when-identity-services-are-down.md);
4. if its keys may be stolen, they are exchanged, and everything that they signed must be proven anew.

A clean copy of the same image has the same flaw. If it leaves its role again, starting it a third time is no answer.

### Where verification must begin

Somebody has to check the first proof. "Nothing is trusted" therefore means a short, known list of beginnings, and not an empty one. Each is kept offline or in hardware where possible, and is checked by something that does not depend on it.

| Beginning | Checked by |
| :-- | :-- |
| The key that signs images, in OpenBao | Hosts and clusters look for signatures without a matching run of the pipeline |
| The root of SPIRE | Certificates are compared with the registrations in Git |
| The TPM, and its manufacturer | Nothing of ours. We accept this |
| The kernel, under Tetragon and Cilium | A signed image, a new start, and the firewalls between the zones, which are another product |
| Two people who approve | The record in Git, and Telemetry |

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **A declared role for each part, our own included** | An unknown attack is seen too, because it leaves the role. No list of attacks is needed | Each role must be written, watched and kept up to date |
| Zero trust for those who ask, as now | Less work | The most powerful parts are the least watched |
| Verify between components as well | No implicit trust at all | They share memory, so the check proves nothing. A part that needs its own trust becomes a container of its own |
| Learn normal behaviour by statistics | Nothing to write | Learns an intruder as normal, and cannot say why it raised an alarm |

## Consequences

**Easier:** Seeing an attack that nobody has described before. Answering "what may this do?" for every part. Using the same consequence everywhere.

**Harder:**

- **Roles must be right.** Each new version may do something new. It is watched in the test environment first, and the role changes together with the version.
- **Services must check identities.** Bought software often cannot, and stays on the fallback or gets an Envoy in front.
- **More false alarms at the start.** Every role begins in observe mode (KRN-05).

**Not solved:**

- **Misuse inside the role.** A stolen Keycloak that issues a wrong token does what it always does. Only a second look helps, for example at OPA ([ADR-0033](0033-separate-identity-management-from-access-management.md)).
- **An attacker in the kernel** can hide from Tetragon and Cilium on that machine.

**Follows from this decision:** principles P2 and P3 (they hold for KINETIC's own parts as well), ADR-0017 (calls inside a cluster), CTL-01 to CTL-03, a page with the roles, the Kernel, Network and Control layers, sections 5 to 8, risk R5, the gates of EN8 and EN10, and the C4 model. None of these has been changed yet. The principles change once, together with the other decisions on identity.

## Verification

Nothing has been built or tested. Before this counts as working, show that:

1. every part in the building block view has a declared role, and one without it does not start;
2. an undeclared connection from Keycloak is refused, reaches a person, and the copy is replaced while others can still sign in;
3. ten such connections in a row, caused on purpose, do not stop all sign-ins;
4. a certificate from SPIRE without a registration in Git raises an alert;
5. a program that left its role gets no new certificate before it was started clean;
6. the same holds for the suspension controller itself;
7. inside a cluster, a call that Cilium allows is refused by the service without a valid identity, and with a token that was meant for another service;
8. a service that may read one kind of data gets no other, and a person with few rights gets no more through a service with many;
9. the list of programs on the fallback is complete, compared with the calls that Hubble sees.

Checks 1, 2 and 4 to 8 still have to become numbered requirements.

## Sources

Read on 2026-12-30.

- [NIST SP 800-207, Zero Trust Architecture](https://csrc.nist.gov/pubs/sp/800/207/final), section 2.1 on its tenets, and section 5.1 on attacks against the decision itself
- [Keycloak: the requests that it sends by itself](https://www.keycloak.org/server/outgoinghttp)
- [C4 model: what a container is](https://c4model.com/abstractions/container)
- [SPIFFE: JWT-SVID](https://github.com/spiffe/spiffe/blob/main/standards/JWT-SVID.md), and [RFC 9700: tokens for one audience, and bound to their sender](https://www.rfc-editor.org/rfc/rfc9700)
- The roles, the times and the comparison of the options are our own assessment.
