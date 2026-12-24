---
type: architecture
scope: Architecture
subject: "arc42 section 11: risks of the design itself, and known shortcuts"
artifact: arc42-11-risks-and-technical-debt
status: draft
owner: "@atterdag"
concepts: [arc42, risk]
tags: [architecture, kinetic, arc42]
sources:
  - "[Trivy: GHSA-69fq-xp46-6x23](https://github.com/aquasecurity/trivy/security/advisories/GHSA-69fq-xp46-6x23)"
date: 2026-12-24
---

# 11. Risks and technical debt

Part of the [arc42 documentation](README.md).

## 11.1 Risks

Risks created by the design itself. Attacks from outside are in the [threat model](08-threat-model.md). Ratings are first estimates.

| ID | Risk | Likelihood | Impact | Response | Layer |
| :-- | :-- | :-- | :-- | :-- | :-- |
| R1 | Too many components for the team to operate | High | High | Build in phases, and add a component only for a stated need | [Intent](../layers/intent.md) |
| R2 | The deployment pipeline is compromised and changes every layer | Low | Critical | Separate runners, second approval, short-lived credentials | [Intent](../layers/intent.md) |
| R3 | Nautobot is read by an attacker and maps the estate | Medium | High | Private access path, SSO, object permissions, no credentials stored | [Intent](../layers/intent.md) |
| R4 | Nautobot data is wrong, so correct automation deploys wrong rules | Medium | High | Drift reports, comparison with scans, tests before deployment | [Intent](../layers/intent.md) |
| R5 | Loss of SPIRE or OpenBao stops services | Low | Critical | Redundancy, tested restore, lifetimes longer than repair time | [Identity](../layers/identity.md) |
| R6 | Enforcement blocks legitimate traffic | High | Medium | Observe a full business cycle, enforce one zone at a time | [Kernel](../layers/kernel.md), [Network](../layers/network.md) |
| R7 | Alerts are too many, or reach nobody | High | High | Each alert has a recipient and an action | [Telemetry](../layers/telemetry.md) |
| R8 | A firewall platform is not supported by Capirca or Batfish | Medium | Medium | Check platforms before ADR-0002 is accepted | [Intent](../layers/intent.md) |
| R9 | A component changes licence or stops being maintained | Medium | Medium | Principle P7, and a yearly review | All |
| R10 | A reused project is compromised upstream, as Trivy was in March 2026 | Medium | High | Pin by digest or commit, verify signatures, and give scanners no secrets | [Kernel](../layers/kernel.md) |
| R11 | A project cannot be connected from Rust | Medium | Medium | Test Batfish and Nautobot from Rust before ADR-0002 is accepted | [Intent](../layers/intent.md) |
| R12 | The key that signs host images is stolen or lost, so every host is exposed or cannot be upgraded | Low | Critical | Separate key from container images, hardware-backed storage, tested replacement | [Kernel](../layers/kernel.md) |

## 11.2 Technical debt

- Three roles have no project: the outbound proxy, the CI pipeline and the GitOps controller.
- Mattermost is open core, so it does not fully meet principle P7 ([Telemetry](../layers/telemetry.md#limits)).
- Kairos hosts depend on a kernel choice that is not made or tested ([Kernel](../layers/kernel.md#limits)).
- The mapping of threats to layers has not been tested.
