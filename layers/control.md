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
  - "[Cilium 1.20.6: Mutual Authentication, deprecated](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/network/servicemesh/mutual-authentication/mutual-authentication.rst)"
  - "[Cilium 1.20.6: ztunnel encryption, beta](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/security/network/encryption-ztunnel.rst)"
  - "[Cilium 1.20.6: Layer 7 policies](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/security/policy/layer7.rst)"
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
| <a href="https://www.envoyproxy.io/"><img src="../assets/logos/envoy.svg" alt="Envoy logo" height="32"></a> | [Envoy](https://www.envoyproxy.io/) | Mutual TLS, the service allowlist and token checks, beside a service that is called from another cluster or needs decisions about users. Asks OPA where needed. Configured from Git | Apache-2.0 | Initial |
| <a href="https://cilium.io/"><img src="../assets/logos/cilium.svg" alt="Cilium logo" height="32"></a> | [Cilium](https://cilium.io/) | Service mesh: listed callers and HTTP rules for calls inside a cluster, through one Envoy on each node ([ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md)). Also in [Network](network.md) | Apache-2.0 | Added |
| <a href="https://www.openpolicyagent.org/"><img src="../assets/logos/open-policy-agent.svg" alt="Open Policy Agent (OPA) logo" height="32"></a> | [Open Policy Agent (OPA)](https://www.openpolicyagent.org/) | Decides requests that depend on users or data | Apache-2.0 | Initial |

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| CTL-01 | Every call that crosses a cluster border uses mutual TLS. Calls inside a cluster follow when the conditions in ADR-0017 are met | Connect without a certificate |
| CTL-02 | A service accepts only listed callers | Call it with a valid identity that is not listed |
| CTL-03 | User tokens are validated at each service that receives one | Send an expired token |
| CTL-04 | If OPA does not answer, the request is refused | Stop OPA in a test environment |
| CTL-05 | Policies have automated tests | The pipeline fails on a broken policy |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| OPA is down | With `failure_mode_allow: false`, requests are refused. Run OPA locally and monitor it |
| Envoy is down | The service is unreachable. It must not be reachable around the proxy |
| Cilium's Envoy on a node is down | Calls to ports with HTTP rules should be refused. Not tested: check it before relying on it |

## Limits

- A plain service allowlist does not need OPA. The rules of Envoy or Cilium are enough.
- **Calls inside a cluster carry no certificate yet.** Cilium's older mutual authentication is deprecated, and its successor is beta. [ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md) names the conditions for switching it on.
- Cilium's HTTP rules match path, method, host and headers. They do not validate a user's token.
- Cilium now serves this layer and Network, so the two are less independent inside a cluster (R17 in [section 11](../arc42/11-risks-and-technical-debt.md)).
- The HTTP rules of a port are in Cilium or in Envoy, never in both.

## Open questions

- Which services need decisions about users or data?
