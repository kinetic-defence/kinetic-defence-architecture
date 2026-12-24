---
type: architecture
scope: Architecture
subject: "arc42 section 7: where the components run, and the order in which they are built"
artifact: arc42-07-deployment-view
status: draft
owner: "@atterdag"
concepts: [arc42, deployment, roadmap]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 7. Deployment view

Part of the [arc42 documentation](README.md).

## 7.1 Where the components run

**Gap.** No target environment is chosen, so there is no deployment diagram. It needs the platforms, zones and kernel versions that are open questions in the [layer documents](../layers/README.md).

What the design already fixes:

- the service proxy and the SPIRE agent run beside each workload or on its node;
- virtual machines and cluster nodes start from an immutable Kairos image, if [ADR-0009](../adr/0009-build-virtual-machine-hosts-from-immutable-kairos-images.md) is accepted;
- Cilium and Tetragon run on every cluster node;
- runners that deploy are separate from runners that test ([ADR-0005](../adr/0005-ci-pipeline-not-awx.md));
- alerting on the platform's own health runs outside the platform.

## 7.2 Build order

| Phase | Work | Done when |
| :-- | :-- | :-- |
| 1. Close and count | Take consoles off the internet, require passkeys, remove secrets from Git. Install Nautobot; load sites, prefixes and devices | EDG-01, EDG-02, KRN-01 and INT-02 pass |
| 2. See | Kairos images for new hosts, so that later agents land on the final kernel. Hubble, Zeek and Tetragon in observe mode. Central logs, alerts, backups, Golden Config | TEL-01 to TEL-05, INT-05, KRN-07 and KRN-08 pass |
| 3. Prove identity | SPIRE, OpenBao and mutual TLS, then OPA where needed | IDN-01 to IDN-05 and CTL-01 to CTL-05 pass for the chosen services |
| 4. Enforce | WAF blocking, default deny, admission checks, Tetragon blocking | EDG-03 to EDG-05, NET-01 to NET-05 and KRN-02 to KRN-06 pass |
| 5. Automate | Firewall Models, webhooks, Batfish | INT-01, INT-03, INT-04 and INT-06 pass |

- Observe at least one full business cycle, including month-end jobs, before enforcing.
- Enforce one namespace or zone at a time, with a tested way back.
- No dates or effort are given, because the target environment is not chosen.

### Add only when needed

Nautobot, Git, OpenTofu and Ansible are the core of the Intent layer. Add these for a stated need:

| Component | Add it when |
| :-- | :-- |
| Service mesh | Many services need mutual TLS and single Envoy instances are hard to manage |
| OPA | Decisions depend on users or data |
| Batfish | Several supported firewalls or routers are in use |
| Zeek | Someone will act on what it finds |
| Wazuh | Grafana alerts do not cover the correlation needed |
