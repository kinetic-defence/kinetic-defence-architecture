# 13. Run Envoy without a service mesh first

Date: 2026-12-24

## Status

Rejected

The maintainer rejected this record on 2026-12-24: use Cilium Service Mesh rather than Istio. [ADR-0017](0017-use-cilium-service-mesh-between-services.md) proposes how. The text below is kept as it was proposed.
## Context

Each protected service has an Envoy proxy beside it, for mutual TLS and the service allowlist. The proxies can read their configuration from files, or from a control plane that manages all of them. A control plane plus its proxies is called a service mesh. It removes repeated work, but it is a new critical system.

## Decision

**Start with Envoy sidecars configured from Git. Add Istio when a stated trigger is met.**

1. The configuration of each proxy is generated from templates in Git and applied by Flux.
2. Certificates come from the local SPIRE agent through Envoy's secret discovery service (SDS), so no certificate is stored in configuration.
3. The trigger for a mesh is any one of: more than about 20 protected services, a policy change that takes more than one working day to reach them all, or a need to shift traffic between versions. The numbers are our estimate, not a measured limit.
4. If a mesh is added, it is Istio with sidecars, because that combination has a documented SPIRE integration. It needs its own ADR.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Envoy from Git | Fewest parts, and enforcement does not depend on a control plane | Configuration grows with each service |
| Istio, sidecar mode (Apache-2.0) | Central management, documented SPIRE integration | One more critical system from the first day |
| Istio, ambient mode | No proxy in each pod | We found no upstream confirmation that it works with SPIRE |
| Cilium's own mesh | No extra product | Puts L4 and L7 in one product, against [ADR-0003](0003-cilium-owns-l4-envoy-owns-l7.md) |

## Consequences

**Easier:** Understanding and testing each proxy, and running the first phase with a small team.

**Harder:** Changing many proxies at once.

## Verification

CTL-01 to CTL-05 pass for the first services with no mesh installed. Review the trigger every half year.

## Sources

Read on 2026-12-24.

- [SPIFFE: Envoy with SPIRE](https://spiffe.io/docs/latest/microservices/envoy/)
- [Envoy: secret discovery service](https://www.envoyproxy.io/docs/envoy/latest/configuration/security/secret)
- [Istio: SPIRE integration](https://istio.io/latest/docs/ops/integrations/spire/)
