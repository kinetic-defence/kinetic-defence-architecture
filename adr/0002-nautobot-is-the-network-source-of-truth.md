# 2. Nautobot is the source of truth for the network and L4 firewall intent, and Git for all other policy

Date: 2026-12-24

## Status

Accepted

## Context

Segmentation needs a reliable list of networks, devices and allowed flows. Spreadsheets and device configurations drift apart. Nautobot models all three, but covers only L4 and does not push to devices.

## Decision

**Nautobot owns network facts and L4 firewall intent. Git owns everything else.**

1. The ownership table in [Intent](../layers/intent.md) is binding: one item, one owner.
2. Apps: Firewall Models for rules, Golden Config for compliance, and SSoT where data must be synchronised.
3. A webhook tells the *intent exporter* that something changed. It writes a fixed version to Git as a pull request. A second person approves it there, and only that version is deployed. Nautobot stays the owner: the copy in Git is never edited by hand.
4. Nautobot stores no device credentials. Golden Config reads them from OpenBao when it runs.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Nautobot and Git, divided by domain | Inventory, rules and compliance in one place | Two sources need a clear boundary |
| Git only | One tool and simple review | No inventory, relations or address management |
| NetBox | Mature and widely used | Not evaluated here. Firewall policy and compliance would need plugins or our own code |

## Consequences

**Easier:** Impact analysis, drift detection, and rule ownership.

**Harder:** Keeping the data accurate, protecting a system that maps the whole estate, and the first load of existing rules.

## Verification

INT-01 to INT-06 pass. **Still open at acceptance, and needed before anything is built on it:** the list of firewall platforms, checked against Capirca and Batfish, and a test of Batfish from Rust ([ADR-0007](0007-write-our-own-code-only-in-rust.md)). Capirca's latest release is 2.0.8 of January 2023, so its maintenance needs a judgement too.

## Sources

- [Nautobot Firewall Models: overview](https://docs.nautobot.com/projects/firewall-models/en/latest/user/app_overview/)
- [Nautobot Firewall Models: Capirca](https://docs.nautobot.com/projects/firewall-models/en/latest/user/capirca/)
- [Nautobot Golden Config: overview](https://docs.nautobot.com/projects/golden-config/en/latest/user/app_overview/)
- [Nautobot: webhooks](https://docs.nautobot.com/projects/core/en/stable/user-guide/platform-functionality/webhook/)
