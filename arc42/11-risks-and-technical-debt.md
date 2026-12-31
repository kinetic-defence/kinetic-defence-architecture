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

**You learn here:** what can go wrong *because of* this design, and which shortcuts we know about. A list like this is a sign of care, not of a bad design.

## 11.1 Risks at a glance

![The risks by likelihood and impact](../assets/diagrams/risk-matrix.svg)

The two in the darkest filled cell, R1 and R7, have the same cause: too much at once. The [build order](07-deployment-view.md#75-build-order) is the main answer.

## 11.2 Risk register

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
| R8 | A firewall platform is not supported by Capirca or Batfish. OPNsense is listed by neither | High | Medium | The exporter writes data for Ansible, and a test copy of the firewall stands in for Batfish ([ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md)) | [Intent](../layers/intent.md) |
| R9 | A component changes licence or stops being maintained | Medium | Medium | Principle P7, and a yearly review | All |
| R10 | A reused project is compromised upstream, as Trivy was in March 2026 | Medium | High | Pin by digest or commit, verify signatures, and give scanners no secrets | [Kernel](../layers/kernel.md) |
| R11 | A project cannot be connected from Rust | Medium | Medium | Test Batfish and Nautobot from Rust before layer 7 is built | [Intent](../layers/intent.md) |
| R12 | The key that signs host images is stolen or lost, so every host is exposed or cannot be upgraded | Low | Critical | Separate key from container images, hardware-backed storage, tested replacement | [Kernel](../layers/kernel.md) |
| R13 | A flaw in Envoy affects the edge, the services and the way out together | Medium | High | Cilium and firewalls as other products behind it, fast updates, separate deployments. Calls inside a cluster no longer need it, but the telemetry road now does ([ADR-0024](../adr/0024-put-envoy-on-the-telemetry-road.md)) | [Edge](../layers/edge.md), [Control](../layers/control.md) |
| R14 | Forgejo or its administrator account is taken over, and unapproved changes look approved | Low | Critical | Signing keys only in OpenBao, few administrators, audit trail in Telemetry, separate deploy runners | [Intent](../layers/intent.md) |
| R15 | The outbound proxy resolves a name to an internal address, and becomes a way in | Low | High | Refuse private and metadata addresses after resolving, and test it | [Edge](../layers/edge.md) |
| R16 | Certificates expire during a long outage of a SPIRE server, and healthy services stop calling each other | Medium | High | One server in each cluster with replicas, alert at once, measure the real time | [Identity](../layers/identity.md) |
| R17 | A flaw in Cilium opens connections and requests inside a cluster together, and may hide it from Hubble | Medium | High | Envoy at the cluster borders, firewalls between zones, Kyverno, fast updates. Accepted in [ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md) | [Network](../layers/network.md), [Control](../layers/control.md) |
| R18 | The Collector on a node is stopped or altered, and everything that node reports vanishes or is falsified together | Medium | High | Alert on silence, configuration only from Git, Zeek as a separate witness at the zone borders. Accepted with [ADR-0018](../adr/0018-collect-telemetry-with-the-opentelemetry-collector.md) | [Telemetry](../layers/telemetry.md) |
| R19 | An attack tool used for tests is itself harmful, or an autonomous attacker leaves its targets | Low | High | Closed range with invented data, no route out, build from a reviewed commit, stop switch outside the tool. Accepted in [ADR-0022](../adr/0022-test-every-layer-continuously-in-three-ways.md) | [Intent](../layers/intent.md) |
| R20 | The seed that starts the platform is attacked, or its key is still trusted afterwards | Low | Critical | Short life, verified downloads, a new key in the platform, and a test that the old one is refused (INT-13). Accepted in [ADR-0023](../adr/0023-start-from-a-temporary-seed-and-rebuild-from-it.md) | [Intent](../layers/intent.md) |
| R21 | The check of signed software has a gap. Kairos' own check refused our signatures in a test, and its operator installs unsigned images unless Kyverno stops them | Medium | High | Kyverno checks host images ([ADR-0025](../adr/0025-let-kyverno-check-every-image-that-upgrades-a-cluster-node.md)), and its rules cover every registry | [Kernel](../layers/kernel.md), [Intent](../layers/intent.md) |
| R22 | Suricata reads hostile traffic on the machine that keeps the zones apart. A flaw in it, or in OPNsense, opens or stops every border | Medium | High | Fast updates, management only through private access, only chosen traffic, two machines, Cilium behind it, Zeek as a witness. Accepted in [ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md) | [Network](../layers/network.md) |

## 11.3 Technical debt

Debt is something we know is not right yet, and must pay back.

- The projects for the outbound proxy, Git hosting and cluster deployment are chosen from documentation, not from a trial.
- ADRs 0002, 0009, 0012 and 0017 were accepted before the tests that they name were done here.
- Seven joints between products still need a test before anything is built on them. [How the parts connect](08-integration.md) lists them, and the [runway](07-runway.md) says when.
- ADRs 0023, 0024 and 0026 to 0028 were accepted from documentation. Neither the seed nor the telemetry road has been tried, nor Perses with vmalert, Alertmanager and ntfy, nor SELinux or AppArmor with Kubernetes, Cilium and Tetragon, nor OPNsense with Suricata.
- ADRs 0030, 0033, 0034, 0038 and 0039 were accepted from documentation. Whether NetBird can be closed for its own passwords is not tested. Whether midPoint can create the client of an AI agent in Keycloak, without rights over other clients, is not tested. Whether SPIRE can stop for an hour, and whether Keycloak can issue a token for the next service, is not tested.
- The deployment view, the flow matrix and the C4 model do not show the second Keycloak of ADR-0030 or the island of ADR-0034 yet.
- The layers, requirements, flows and the C4 model still describe calls inside a cluster as ADR-0017 did, before [ADR-0039](../adr/0039-let-the-called-service-check-the-identity-of-its-caller.md) changed it.
- Calls inside a cluster carry no proof of the caller until ADR-0039 is built.
- When ztunnel is switched on, its names differ from the ones in ADR-0014, and one of the two must change.
- SPIRE Controller Manager is labelled pre-production by its own project ([ADR-0014](../adr/0014-one-spiffe-trust-domain-per-environment.md)).
- The handover of events from the Collector to Wazuh 5 is not verified ([ADR-0018](../adr/0018-collect-telemetry-with-the-opentelemetry-collector.md#verification)).
- VictoriaMetrics and VictoriaLogs keep long-term support releases and mutual TLS for their paid edition ([ADR-0019](../adr/0019-store-metrics-and-logs-with-victoriametrics-and-victorialogs.md)).
- Perses is young, and its sign-in does not fit the rules of the Telemetry zone yet ([ADR-0027](../adr/0027-show-telemetry-with-perses-and-alert-with-vmalert.md)).
- ntfy cannot confirm that somebody read an alert, which TEL-09 needs.
- No tool checks OPNsense rules before they are deployed ([ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md)).
- Stored logs have no protected copy yet.
- Mattermost is open core, so it does not fully meet principle P7 ([Telemetry](../layers/telemetry.md#limits)).
- The distribution and kernel for the Kairos hosts are not named yet, and Tetragon has not been tested on them here ([Kernel](../layers/kernel.md#limits)). The same choice decides between SELinux and AppArmor, and Kairos does not test Kubernetes under SELinux ([ADR-0026](../adr/0026-confine-programs-with-selinux-or-apparmor.md)).
- The mapping of threats to layers has not been tested. [ADR-0022](../adr/0022-test-every-layer-continuously-in-three-ways.md) says how it will be.
- We found no independent review of the ARTEX fork, and have not reviewed its code ourselves.
- The runner of Atomic Red Team last changed in September 2025.
