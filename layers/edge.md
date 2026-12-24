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

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
| <a href="https://www.envoyproxy.io/"><img src="../assets/logos/envoy.svg" alt="Envoy logo" height="32"></a> | [Envoy](https://www.envoyproxy.io/) | Terminates TLS and limits request rates at the entrance | Apache-2.0 | Initial |
|  | [Coraza](https://coraza.io/) | Web application firewall inside Envoy, with the OWASP Core Rule Set | Apache-2.0 | Initial |
| <a href="https://www.keycloak.org/"><img src="../assets/logos/keycloak.svg" alt="Keycloak logo" height="32"></a> | [Keycloak](https://www.keycloak.org/) | Signs users in, with passkeys or other phishing-resistant methods | Apache-2.0 | Initial |
|  | [NetBird](https://netbird.io/) | The only access path to management interfaces, over WireGuard | BSD-3-Clause; AGPL-3.0 for the management, signal and relay services | To confirm |
|  | [FreeRADIUS](https://www.freeradius.org/) | Admits wired and wireless clients to the network | GPL-2.0 | Initial |

An **outbound proxy** is also needed, to allow named destinations only. The project is not chosen.

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented or tested yet.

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
| NetBird is down | Remote administration stops. Keep a local way in |

## Limits

- A WAF reduces known attack patterns. It does not fix a vulnerable application.

## Open questions

- Which product is the outbound proxy?
- Is network access control needed in the first version?
