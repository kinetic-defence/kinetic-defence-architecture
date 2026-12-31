# 39. Let the called service check the identity of its caller

Date: 2026-12-30

## Status

Accepted

Amends [17. Use Cilium Service Mesh between services](0017-use-cilium-service-mesh-between-services.md)

Amends [38. Trust nothing by itself, and act when anything leaves its declared role](0038-trust-nothing-by-itself-and-act-when-anything-leaves-its-declared-role.md), in one point: how long a token between services lives

## Context

[ADR-0038](0038-trust-nothing-by-itself-and-act-when-anything-leaves-its-declared-role.md) decided that trust ends at the edge of a C4 container. A call carries an identity, and the called service has the last word. Micro-segmentation is the fallback.

[ADR-0017](0017-use-cilium-service-mesh-between-services.md) said otherwise for calls inside a cluster: there, Cilium alone decides. It knows the caller by the labels of its pod. So whoever can start a pod with the right labels is the caller, and a suspended service can still call its neighbours ([ADR-0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md)).

One fact limits the solution. A short-lived token is only as available as its issuer. SPIRE's agent renews a token when about half of its life is over. With SPIRE's default of 5 minutes, calls would fail two to three minutes after the SPIRE server stops. Our goal is that it can stop for an hour, and no call fails ([section 10.2](../arc42/10-quality-requirements.md#102-scenarios)).

## Decision

**Every service checks who calls it, also inside a cluster, and decides what that caller may do. The proof comes from SPIRE. Cilium stays below as the fallback, and never replaces the check.**

```mermaid
flowchart LR
    A["Calling<br/>service"] -- "token for B,<br/>and for whom" --> N["Cilium<br/><b>may connect?</b>"]
    N --> B["Service B<br/><b>checks the proof,<br/>decides the action</b>"]
    N --> E["Envoy<br/><b>checks the proof</b>"] --> L["Bought service<br/>that cannot<br/>check"]
    S["SPIRE<br/>agent"] -. "token, public keys" .-> A
    S -. "public keys" .-> B
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A,L n
    class N,S,E k
    class B h
```

### Which proof, for which service

| Called service | Proof of the caller | Checked by |
| :-- | :-- | :-- |
| **Our own, normal case** | A token from SPIRE (JWT-SVID), valid for this one service | The service, with a library |
| **Our own, that holds sensitive data or can change others** | Mutual TLS with a certificate from SPIRE. The caller proves that it holds a key, so a stolen copy is of no use | The service, with a library |
| **Bought, cannot check** | One of the two above | An Envoy beside it, as ADR-0017 already allows |
| **Neither is possible** | None: the fallback, Cilium alone | On a list, with a reason, an owner and an end date |

### Rules

1. **What is checked:** the signature, that the token is meant for this service, its time, and that the caller is not suspended. The public keys are kept locally, so the check needs no call.
2. **Then the service decides:** this function, this data. Simple rules are in the service or its Envoy, and OPA is asked when users or data matter.
3. **For whom:** if the call is made for a person or an AI agent, their own token comes along, issued for *this* service. Both must be allowed. A token that was meant for the first service is not passed on.
4. **Life of a token: three hours,** and one hour is not enough. When the server stops, a token in use has at least 45% of its life left. Three hours leave about 80 minutes. The same holds for certificates.
5. **No proof, no call.** A service that gets none refuses, and does not go back to Cilium alone.
6. **Cilium keeps its rules:** listed callers only, and WireGuard between nodes. With mutual TLS it cannot read HTTP, so there the service alone decides about paths.
7. **Tokens are never logged,** and travel only inside an encrypted connection.
8. **In steps:** first the services that can change others, then those with sensitive data, then the rest. Each checks and reports for a while, before it refuses.

**Three hours instead of minutes.** ADR-0038 says that a bearer token lives for minutes. For tokens *between services* this record says three hours, because an outage of SPIRE would otherwise stop everything. Three things limit the risk: the token opens one service only, Cilium lets only listed callers reach that service, and a suspension works at the next call. User tokens still live for minutes.

### What this changes in ADR-0017

| ADR-0017 | Now |
| :-- | :-- |
| 1. Cilium allows listed callers inside a cluster | Stays, as the fallback |
| 2. Envoy where a token or OPA is needed | Stays. A service that can check by itself needs none inside a cluster |
| 3. One owner for the HTTP rules of a port | Stays |
| 4. Mutual TLS comes with ztunnel | No longer waited for. If ztunnel comes, it adds a proof below, and the service still checks |
| 5. A service that must see a certificate keeps an Envoy | Or checks the certificate by itself |
| 6. No Istio, no deprecated Mutual Authentication | Stays |

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **Token as the normal case, mutual TLS for the most valuable** | Works with parts that we have. Effort goes where the damage would be greatest | Two ways to learn. The token can be stolen and used |
| Mutual TLS everywhere, in the service | Always proof of a key | Harder in each service. Cilium no longer sees HTTP anywhere |
| Envoy beside every service | No change to services | Rejected by the maintainer in [ADR-0013](0013-run-envoy-without-a-service-mesh-first.md) |
| Tokens that are bound to a key (WIT-SVID) | Joins both: a token, and the proof of a key | The standard is marked *incubating*, and SPIRE has it switched off by default. **Look again when that changes:** it could replace both ways |
| Wait for ztunnel, as ADR-0017 | Nothing to build | Beta. It proves the caller, and does not decide about functions |

## Consequences

**Easier:** Suspending a service, because its neighbours refuse it at once. Seeing in the log of a service who called, and for whom. Moving a service to another cluster, because its proof goes along.

**Harder:**

- **Every service must do its part.** Each language needs a library that is kept up to date, and each mistake in it is a hole.
- **SPIRE becomes more important.** It is now needed for calls inside a cluster too. An outage longer than about 80 minutes stops them.
- **A call to a service that was not called before** fails during an outage, because no token for it is at hand.

**Not solved:**

- A stolen token works for up to three hours, from a caller that Cilium allows, until the identity is suspended.
- The list of the fallback tends to grow. Its end dates must be looked at.

**Follows from this decision:** CTL-01 to CTL-03 and new requirements for the checks below, IDN-02 (three hours), the Control, Identity and Network layers, sections 4 to 8, risk R17 (smaller) and the shared risk of SPIRE (larger), the gates of EN5 and EN9, technical debt about ztunnel, and the C4 model. None of these has been changed yet, so they still describe calls inside a cluster as ADR-0017 did.

## Verification

Nothing has been built or tested. Before this counts as working, show that:

1. a call that Cilium allows is refused by the service without a proof, with an expired one, and with one for another service;
2. a pod with the labels of a listed caller, and without its registration in SPIRE, is refused;
3. a suspended service is refused at its next call;
4. the SPIRE server is stopped for an hour, and no call between services that already talk fails;
5. a person with few rights gets no more through a service with many;
6. Envoy checks a SPIRE token for a service that cannot;
7. the list of the fallback is the same as the calls without proof that Hubble and the services see.

**Test first:** 4, and whether Keycloak can issue a token for the next service on behalf of the same person. Both can overturn a rule above.

## Sources

Read on 2026-12-30.

- [SPIFFE: JWT-SVID, on replay and audience](https://github.com/spiffe/spiffe/blob/main/standards/JWT-SVID.md), and [WIT-SVID, incubating](https://github.com/spiffe/spiffe/blob/main/standards/WIT-SVID.md)
- [SPIRE server: default lifetimes and switches](https://github.com/spiffe/spire/blob/main/doc/spire_server.md)
- SPIRE agent, source code: [renewal at half of the life, plus or minus 10%](https://github.com/spiffe/spire/blob/main/pkg/common/rotationutil/rotationutil.go), and [use of a kept token when the server does not answer](https://github.com/spiffe/spire/blob/main/pkg/agent/manager/manager.go)
- [Envoy: checking tokens](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/jwt_authn_filter), and [SPIRE's public keys for others](https://github.com/spiffe/spire/blob/main/support/oidc-discovery-provider/README.md)
- [Rust library for SPIFFE](https://github.com/maxlambrecht/rust-spiffe)
- [Cilium: ztunnel, beta](https://docs.cilium.io/en/stable/security/network/encryption-ztunnel/)
- The three hours, and the choice of proof for each kind of service, are our own assessment.
