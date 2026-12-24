---
type: note
scope: Architecture
subject: "KINETIC layer 3, Control: service authorisation"
artifact: layer
status: proposed
owner: "@atterdag"
concepts: [defence-in-depth, control]
tags: [architecture, kinetic]
sources:
  - "[Linkerd 2.15: mesh expansion and SPIFFE](https://linkerd.io/2024/02/21/announcing-linkerd-2.15/)"
  - "[Cilium: integration with Istio](https://docs.cilium.io/en/stable/network/servicemesh/istio/)"
date: 2026-12-24
---

# C — Control

**Layer 3: Service authorisation.** May this service or user do this?

## Purpose

Check every request between services, so that a valid identity can do only what it should.

**New to this?** [The idea explained](../arc42/08-concepts-explained.md#authentication-and-authorisation). **In the design:** [the parts of this layer, drawn](../arc42/05-building-block-view.md#control).

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
| <a href="https://www.envoyproxy.io/"><img src="../assets/logos/envoy.svg" alt="Envoy logo" height="32"></a> | [Envoy](https://www.envoyproxy.io/) | Mutual TLS and the service allowlist beside each workload. Asks OPA where needed. Configured from Git, without a mesh at first ([ADR-0013](../adr/0013-run-envoy-without-a-service-mesh-first.md)) | Apache-2.0 | Initial |
| <a href="https://www.openpolicyagent.org/"><img src="../assets/logos/open-policy-agent.svg" alt="Open Policy Agent (OPA) logo" height="32"></a> | [Open Policy Agent (OPA)](https://www.openpolicyagent.org/) | Decides requests that depend on users or data | Apache-2.0 | Initial |

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| CTL-01 | Every service-to-service call uses mutual TLS | Connect without a certificate |
| CTL-02 | A service accepts only listed callers | Call it with a valid identity that is not listed |
| CTL-03 | User tokens are validated at each service | Send an expired token |
| CTL-04 | If OPA does not answer, the request is refused | Stop OPA in a test environment |
| CTL-05 | Policies have automated tests | The pipeline fails on a broken policy |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| OPA is down | With `failure_mode_allow: false`, requests are refused. Run OPA locally and monitor it |
| Envoy is down | The service is unreachable. It must not be reachable around the proxy |

## Limits

- Linkerd is not a drop-in alternative, because it does not use Envoy.
- A plain service allowlist does not need OPA. Envoy's own rules are enough.

## Open questions

- Which services need decisions about users or data?
