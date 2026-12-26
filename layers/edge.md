---
type: note
scope: Architecture
subject: "KINETIC layer 1, Edge: edge and access"
artifact: layer
status: proposed
owner: "@atterdag"
concepts: [defence-in-depth, edge]
tags: [architecture, kinetic]
sources: []
date: 2026-12-24
---

# E — Edge

**Layer 1: Edge and access.** Should this user or request get in?

## Purpose

Expose as little as possible, and verify every user and request that enters.

**New to this?** [The idea explained](../arc42/08-concepts-explained.md#layers-3-4-and-7-of-the-network). **In the design:** [the parts of this layer, drawn](../arc42/05-building-block-view.md#edge).

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
| <a href="https://www.envoyproxy.io/"><img src="../assets/logos/envoy.svg" alt="Envoy logo" height="32"></a> | [Envoy](https://www.envoyproxy.io/) | **Edge gateway:** terminates TLS and limits request rates. **Outbound proxy:** a separate deployment that lets each workload reach only its named destinations ([ADR-0010](../adr/0010-send-outbound-traffic-through-envoy.md)) | Apache-2.0 | Initial |
|  | [Coraza](https://coraza.io/) | Web application firewall inside Envoy, with the OWASP Core Rule Set | Apache-2.0 | Initial |
| <a href="https://www.keycloak.org/"><img src="../assets/logos/keycloak.svg" alt="Keycloak logo" height="32"></a> | [Keycloak](https://www.keycloak.org/) | Signs users in, with passkeys or other phishing-resistant methods | Apache-2.0 | Initial |
|  | [NetBird](https://netbird.io/) | The only access path to management interfaces, over WireGuard | BSD-3-Clause; AGPL-3.0 for the management, signal and relay services | Added |
|  | [FreeRADIUS](https://www.freeradius.org/) | Admits wired and wireless clients to the network | GPL-2.0 | Initial |

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented yet. EDG-03 was [tried on throwaway machines](../arc42/08-integration.md#what-the-first-test-showed).

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| EDG-01 | No management interface is reachable from the internet | Scan the public addresses from outside |
| EDG-02 | Every administrator signs in with a phishing-resistant method | Try to sign in with a password only |
| EDG-03 | The WAF blocks, not only logs | Send a harmless test request that matches a rule |
| EDG-04 | Sign-in and costly endpoints have rate limits | Exceed the limit with a test client |
| EDG-05 | Outbound traffic goes only to named destinations | Request a destination that is not listed |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| Edge gateway is down | Nothing gets in. Run at least two |
| Keycloak is down | New sign-ins stop. Keep a tested emergency account |
| Outbound proxy is down | Nothing gets out. Run at least two |
| NetBird is down | Remote administration stops. Keep a local way in |

## Limits

- Coraza's plug-in for Envoy has had no release that we found since July 2025, and its notes advise extensive testing. Our own light test passed ([finding 7](../arc42/08-integration.md#7-the-web-firewall-needs-a-trial)).
- A WAF reduces known attack patterns. It does not fix a vulnerable application.
- The outbound proxy knows names, not intentions. Data can still leave through a destination that is allowed.
- A proxy that resolves names must refuse private and metadata addresses after resolving. This is configuration that we must test.

## Open questions

- Is network access control needed in the first version?
