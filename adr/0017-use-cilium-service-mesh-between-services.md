# 17. Use Cilium Service Mesh between services

Date: 2026-12-24

## Status

Accepted

Supersedes [3. Cilium owns L3/L4 policy and Envoy owns L7 policy](0003-cilium-owns-l4-envoy-owns-l7.md)

Amended by [39. Let the called service check the identity of its caller](0039-let-the-called-service-check-the-identity-of-its-caller.md)

## Context

The maintainer rejected [ADR-0013](0013-run-envoy-without-a-service-mesh-first.md) and asked for Cilium Service Mesh rather than Istio. We read this as: use it from the start, not when a trigger is met.

Cilium is already on every node. Its mesh adds HTTP rules through one Envoy per node, so no proxy is needed in each pod. Three facts limit how far it can go today, in version 1.20.6:

1. **It has no finished mutual TLS.** The older feature, Mutual Authentication with SPIRE, is deprecated and will be removed in 1.21. Its successor uses *ztunnel*, a small proxy on each node, and is beta.
2. **The successor and HTTP rules are not documented to work together.** An open issue in the Cilium project asks for exactly this to be written down.
3. **HTTP rules match path, method, host and headers.** They do not validate a user's token.

ADR-0003 forbade HTTP rules in Cilium, so the maintainer's choice could not be carried out without replacing it.

## Decision

**Cilium carries and checks calls between services in the same cluster. Envoy with a SPIRE certificate stays where a call crosses a cluster border, or where a decision depends on a user or data.**

```mermaid
flowchart LR
    G["Edge gateway"] -- "mutual TLS" --> E["Envoy beside<br/>the web service"]
    E --> W["Web service"]
    E -. "asks" .-> O["OPA"]
    W -- "same cluster:<br/>Cilium rules" --> S["Stock service"]
    W -- "own Envoy,<br/>mutual TLS" --> X["Outbound proxy"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    class W,S n
    class G,E,O,X k
```

1. **Inside a cluster**, Cilium denies by default, allows listed callers, and applies HTTP rules where a service needs them. WireGuard, managed by Cilium, encrypts traffic between nodes.
2. **Envoy beside a service** remains for calls from the edge gateway, calls to the outbound proxy ([ADR-0010](0010-send-outbound-traffic-through-envoy.md)), and requests that need a token check or OPA. Envoy calls OPA only for decisions about users or data.
3. **One owner for each port.** The HTTP rules of a port are in Cilium or in the Envoy beside the service, never in both.
4. **Mutual TLS inside a cluster comes second.** Switch on ztunnel for one namespace at a time, when all of these are true: Cilium no longer calls it beta, its documentation confirms HTTP rules for enrolled namespaces, certificates come from our SPIRE and not from the built-in test authority, and a test shows that a plaintext call is refused.
5. **Until then**, a service that must see a certificate on every call keeps an Envoy beside it.
6. Mutual Authentication, the deprecated feature, is not used. Neither is Istio.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Cilium inside a cluster, Envoy at its borders (Apache-2.0, both) | No new product and far fewer proxies. Uses only features that are not beta | No certificate on calls inside a cluster until step 4. Two ways to write HTTP rules |
| Envoy beside every service, as in ADR-0013 | Mutual TLS on every call from the first day | One proxy per pod to configure. Rejected by the maintainer |
| Cilium with ztunnel now | Mutual TLS without proxies in pods | Beta. TCP only, not with Cluster Mesh, and HTTP rules undocumented |
| Istio, sidecar mode (Apache-2.0) | Mutual TLS, HTTP rules and a documented SPIRE integration today | One more critical system. The maintainer decided against it |

## Consequences

**Easier:** Adding an internal service, because it needs a policy and not a proxy. Finding out who called whom, because Hubble sees the calls that Cilium handles.

**Harder:** Explaining which of the two paths a call takes.

**What we give up for now:**

- **CTL-01 is not met inside a cluster until step 4.** Cilium knows the caller by the labels of its pod, not by a certificate. WireGuard proves the node, not the service, and does not encrypt traffic that stays on one node.
- **The Network and Control layers become less independent.** One product then decides about both connections and requests inside a cluster, so one flaw can open both. Kyverno and the Envoy at the borders are other products. Tetragon is a separate program, but from the same project. This weakens principle P4 on purpose.

**Changed with it:** CTL-01, CTL-03 and NET-02, a new NET-07 and risk R17, the Control and Network layers, sections 4 to 8 and the C4 model. Step 4 also touches [ADR-0014](0014-one-spiffe-trust-domain-per-environment.md), because ztunnel names a service `/ns/<namespace>/sa/<service account>`, without the cluster.

## Verification

Nothing has been tested.

1. An unlisted service in the same cluster is refused, by connection and by HTTP path.
2. NET-07 passes: a capture between two nodes shows only encrypted traffic.
3. CTL-02 to CTL-05 pass, and CTL-01 passes for calls that cross a cluster border.
4. Stop Cilium's Envoy on one node, and record what happens to services with HTTP rules. [ADR-0016](0016-fail-closed-fail-static-or-fail-loud.md) requires that requests are refused.

## Sources

Read on 2026-12-24, for Cilium 1.20.6.

- [Cilium: Mutual Authentication, with its deprecation notice](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/network/servicemesh/mutual-authentication/mutual-authentication.rst)
- [Cilium: ztunnel transparent encryption, beta, with its limits](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/security/network/encryption-ztunnel.rst)
- [Cilium issue 50142: clarify ztunnel policy support](https://github.com/cilium/cilium/issues/50142)
- [Cilium: Layer 7 policies](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/security/policy/layer7.rst)
- [Cilium: WireGuard encryption](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/security/network/encryption-wireguard.rst)
- [Cilium: SPIFFE names used with ztunnel](https://github.com/cilium/cilium/blob/v1.20.6/operator/pkg/ztunnel/config/config.go)
- [Istio: SPIRE integration](https://istio.io/latest/docs/ops/integrations/spire/)
- That the two paths can run side by side follows from this documentation. We have not found it described or tested as one design.
