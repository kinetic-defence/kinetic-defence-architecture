# 15. Divide the environment into five zones, with default deny between them

Date: 2026-12-24

## Status

Accepted

Amended by [34. Reach consoles out of band with Guacamole when identity services are down](0034-reach-consoles-out-of-band-with-guacamole-when-identity-services-are-down.md)

## Context

NET-01 denies traffic between zones unless it is listed, but no zones were defined. Without them there is no deployment view, no firewall rule and no answer to "what can an attacker reach from here?".

A zone is worth having when its contents share a purpose, a level of exposure and an owner, and when crossing its border should be a decision. Too many zones cost more rules than they give protection.

## Decision

**The reference environment has five zones. Nothing crosses a border unless it is in the [flow matrix](../arc42/07-deployment-view.md#73-who-may-talk-to-whom).**

| Zone | Holds | Why it is separate |
| :-- | :-- | :-- |
| Edge | Edge gateway, private access, outbound proxy | The only zone that the internet can reach |
| Application | Protected workloads and their proxies | Most software, so most vulnerabilities |
| Platform | Identity, secrets, sources of truth, registry | Controls every other zone |
| Deployment | Test runners and deploy runners, on separate hosts | The only zone that may change devices and clouds |
| Telemetry | Logs, metrics, alerts, backups | Must survive the loss of the others |

1. Edge, Application and Platform are separate Kubernetes clusters. Runners and Telemetry are virtual machines.
2. Telemetry receives, and starts connections only to deliver alerts. No other zone can delete what it holds.
3. Users' devices and other networks count as outside.
4. A very small estate may use one cluster with separate node pools. That is a weaker border, because one cluster administrator controls both sides. Record it as a risk.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Five zones | Each border answers a stated question | Three clusters and several virtual machines |
| Two zones, outside and inside | Simple | One stolen server reaches the platform |
| No zones, only rules for each workload | Fine-grained | Depends on Cilium alone, against P4 |

## Consequences

**Easier:** Explaining the environment, writing firewall rules, and limiting an intrusion to one zone.

**Harder:** Running more clusters. Each new flow between zones needs a rule, an owner and a reason.

## Verification

NET-01, NET-04 and NET-06 pass. Try one connection for each empty cell in the flow matrix.

## Sources

- [NIST SP 800-207, Zero Trust Architecture](https://csrc.nist.gov/pubs/sp/800/207/final): no trust from network location alone. Zones therefore limit reach here, and never grant access.
- The choice of five zones is our own assessment.
