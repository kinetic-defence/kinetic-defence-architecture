# 3. Cilium owns L3/L4 policy and Envoy owns L7 policy

Date: 2026-12-24

## Status

Superseded by [17. Use Cilium Service Mesh between services](0017-use-cilium-service-mesh-between-services.md)

## Context

Both can enforce HTTP rules. Cilium's documentation advises against using Cilium and Istio HTTP policy together. Cilium also cannot read traffic that the mesh has encrypted.

## Decision

**Cilium decides which workloads may connect. Envoy decides which requests are allowed.**

1. No L7 rules in Cilium policies.
2. Envoy calls OPA only for decisions about users or data.
3. The same split applies to traffic that leaves: Cilium lets only the outbound proxy out, and Envoy decides which names it may reach ([ADR-0010](0010-send-outbound-traffic-through-envoy.md)).

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Cilium L3/L4, Envoy L7 | One owner per rule, and works with mutual TLS | Two policy languages |
| Cilium for both | One tool | No HTTP rules on traffic encrypted by the mesh |
| Envoy for both | One policy model | Does not see traffic that bypasses the proxy |

## Consequences

**Easier:** Finding which rule blocked a request.

**Harder:** Writing a complete policy for one service, because it has two parts.

## Verification

NET-02, CTL-01 and CTL-02 pass.

## Sources

- [Cilium: integration with Istio](https://docs.cilium.io/en/stable/network/servicemesh/istio/)
