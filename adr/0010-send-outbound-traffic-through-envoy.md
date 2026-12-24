# 10. Send outbound traffic through Envoy as a separate outbound proxy

Date: 2026-12-24

## Status

Proposed

## Context

An attacker who controls a workload needs a way out, to fetch tools or send data away. EDG-05 therefore requires that outbound traffic goes only to named destinations. No project filled this role.

Firewalls and Cilium work with addresses and ports. A cloud service has many addresses that change, and shares them with others. A control that knows names, and knows which workload is asking, must sit in the path.

## Decision

**Workloads leave only through an outbound proxy: Envoy, in its own deployment, separate from the edge gateway.**

1. The proxy identifies the caller by its SPIFFE identity over mutual TLS, not by its address.
2. Each workload has a list of destination names in Git. Everything else is refused and reported.
3. **A different product closes the side doors.** Cilium and the firewalls let only the proxy leave the application zone. A workload that ignores the proxy is stopped by them.
4. Private, loopback, link-local and cloud metadata addresses are refused after the name is resolved. Envoy's documentation warns that a forward proxy that resolves names for others needs this.
5. New lists run in Envoy's shadow mode first, which logs what would be refused.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Envoy (Apache-2.0) | Already used twice here, and understands SPIFFE identities | A flaw in Envoy affects three places. Protection against private addresses must be configured by us |
| Smokescreen (MIT) | Built for this task: client identity, name lists, and private addresses blocked by default | One more product. Changing it means Go code, against [ADR-0007](0007-write-our-own-code-only-in-rust.md) |
| Squid (GPL-2.0) | Mature forward proxy | Caller identity from SPIFFE is not a documented feature that we found |
| Istio egress gateway | Fits if a mesh is added later | Needs the mesh. Istio itself says that it cannot securely enforce that all traffic uses the gateway |

Smokescreen is the strongest alternative. Compare again if the rules in decision 4 prove hard to test.

## Consequences

**Easier:** Seeing which service talks to whom outside, and stopping a stolen workload from calling home.

**Harder:** Adding a new external service, because it needs a listed name and an owner. The proxy becomes a part that must not fail, so run at least two.

**Accepted risk:** Envoy now serves at the edge, beside workloads and outbound. R13 in [section 11](../arc42/11-risks-and-technical-debt.md) covers it. Cilium and the firewalls are the independent layer behind it.

## Verification

EDG-05 and NET-06 pass. Include a test name that resolves to a private address.

## Sources

Read on 2026-12-24.

- [Envoy: dynamic forward proxy filter, with its security warning](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/dynamic_forward_proxy_filter)
- [Envoy: RBAC filter, with shadow mode](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/rbac_filter)
- [Smokescreen: README](https://github.com/stripe/smokescreen#readme)
- [Istio: egress gateways, security considerations](https://istio.io/latest/docs/tasks/traffic-management/egress/egress-gateway/)
