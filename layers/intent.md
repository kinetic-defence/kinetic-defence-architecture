---
type: note
scope: Architecture
subject: "KINETIC layer 7, Intent: source of truth and automation"
artifact: layer
status: proposed
owner: "@atterdag"
concepts: [defence-in-depth, intent]
tags: [architecture, kinetic]
sources:
  - "[Capirca: releases](https://github.com/google/capirca/releases)"
  - "[Nautobot Firewall Models: overview](https://docs.nautobot.com/projects/firewall-models/en/latest/user/app_overview/)"
  - "[Nautobot Firewall Models: Capirca](https://docs.nautobot.com/projects/firewall-models/en/latest/user/capirca/)"
  - "[Nautobot Golden Config: overview](https://docs.nautobot.com/projects/golden-config/en/latest/user/app_overview/)"
  - "[Nautobot: webhooks](https://docs.nautobot.com/projects/core/en/stable/user-guide/platform-functionality/webhook/)"
date: 2026-12-24
---

# I — Intent

**Layer 7: Source of truth and automation.** Is the policy right, and still in place?

## Purpose

Hold what should exist, change it only through tests and approval, and report any difference.

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
|  | [Nautobot](https://docs.nautobot.com/) | Source of truth for the network and L4 firewall intent. Reports drift | Apache-2.0, also for the apps Firewall Models, Golden Config and SSoT | Initial |
| <a href="https://git-scm.com/"><img src="../assets/logos/git.svg" alt="Git logo" height="32"></a> | [Git](https://git-scm.com/) | Source of truth for all other policy | GPL-2.0 | Initial |
|  | [Batfish](https://batfish.org/) | Checks reachability and shadowed rules before deployment, on supported platforms | Apache-2.0 | Initial |
|  | [Ansible](https://docs.ansible.com/) | Configures devices, and hosts that do not run Kairos | GPL-3.0 | Initial |
| <a href="https://opentofu.org/"><img src="../assets/logos/opentofu.svg" alt="OpenTofu logo" height="32"></a> | [OpenTofu](https://opentofu.org/) | Provisions cloud networks, security groups and virtual machines | MPL-2.0 | Initial |

Two parts have no project yet: the **CI pipeline** that renders, tests and deploys, and the **GitOps controller** that deploys to clusters.

The [project list](README.md) explains the columns and why some logos are missing.

## Ownership

| Domain | Source of truth | Deployed by |
| :-- | :-- | :-- |
| Sites, devices, prefixes, VLANs, addresses | Nautobot | Ansible inventory, OpenTofu data |
| L4 firewall rules, NAT, zones, address and service objects | Nautobot, Firewall Models | Ansible |
| Intended device configuration and compliance | Nautobot, Golden Config, with templates in Git | Ansible |
| Cloud security groups | OpenTofu code in Git, with prefixes from Nautobot | OpenTofu |
| Cilium, Tetragon and Kyverno policy | Git | GitOps controller |
| WAF rules and OPA policy | Git | GitOps controller or Ansible |
| Host operating system images | Image definitions in Git | CI pipeline builds, OpenTofu creates VMs, GitOps controller upgrades cluster nodes |
| Workload identities | SPIRE registrations in Git | CI pipeline |

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| INT-01 | Every item has exactly one source of truth | Review the ownership table above |
| INT-02 | Every known system is in Nautobot | Compare with a network scan |
| INT-03 | Policy reaches production only through the pipeline | Find changes with no matching pipeline run |
| INT-04 | The pipeline deploys only an approved, exported version of the intent | Save an unapproved change in Nautobot and confirm that nothing deploys |
| INT-05 | Drift is reported within a day | Change a test device by hand |
| INT-06 | Nautobot is reached only through the access path, and stores no device credentials | Search Nautobot for stored secrets |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| Nautobot is down | Changes stop. **Enforcement continues** |
| The pipeline is down | Changes stop. Keep a reviewed emergency procedure |
| Batfish does not support a platform | Test in a lab instead, and record the gap |

## Limits

- Firewall Models covers L4, NAT and zones. It does not push configuration to devices.
- Capirca does not support FQDN or IP-range objects, and supports zones only for Palo Alto and Juniper SRX.
- Importing existing rules from devices is listed as future development.
- Nautobot's webhook fires when a change is saved, before approval.
- Nautobot's apps and Jobs are Python, and Batfish's documented client is too. [ADR-0007](../adr/0007-write-our-own-code-only-in-rust.md) says how the Rust rule treats them.
- Capirca's latest release is from January 2023.

## Open questions

- Which firewall platforms must Capirca and Batfish support?
- How is approval recorded: in the pipeline, or in Nautobot?
- Which GitOps controller?
