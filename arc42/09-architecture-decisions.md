---
type: architecture
scope: Architecture
subject: "arc42 section 9: how decisions are recorded, and where"
artifact: arc42-09-architecture-decisions
status: draft
owner: "@atterdag"
concepts: [arc42, adr]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 9. Architecture decisions

Part of the [arc42 documentation](README.md).

Each important decision has an architecture decision record (ADR): a short note with the problem, the options, the choice and its consequences.

## 9.1 Records

| ADR | Decision | Status |
| :-- | :-- | :-- |
| [0001](../adr/0001-seven-layers-named-kinetic.md) | Defence in depth is organised as seven layers named KINETIC | Proposed |
| [0002](../adr/0002-nautobot-is-the-network-source-of-truth.md) | Nautobot is the source of truth for the network and L4 firewall intent, and Git for all other policy | Proposed |
| [0003](../adr/0003-cilium-owns-l4-envoy-owns-l7.md) | Cilium owns L3/L4 policy and Envoy owns L7 policy | Proposed |
| [0004](../adr/0004-opentofu-and-no-consul.md) | OpenTofu replaces Terraform, and Consul is left out | Proposed |
| [0005](../adr/0005-ci-pipeline-not-awx.md) | The CI pipeline runs deployments, not AWX | Proposed |
| [0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md) | Reuse open-source projects and write mainly glue code | Accepted |
| [0007](../adr/0007-write-our-own-code-only-in-rust.md) | Write our own code only in Rust | Accepted |
| [0008](../adr/0008-document-the-architecture-with-arc42-c4-and-adr-tools.md) | Document the architecture with arc42, C4 and adr-tools | Accepted |
| [0009](../adr/0009-build-virtual-machine-hosts-from-immutable-kairos-images.md) | Build virtual machine hosts from immutable Kairos images | Proposed |

## 9.2 What a status means

| Status | Meaning |
| :-- | :-- |
| Proposed | Open for review. Not binding |
| Accepted | Decided by the maintainer. Documents and code follow it |
| Superseded | Replaced by a later record, which it names |

An accepted record is not rewritten. A new record replaces it.

## 9.3 Working with adr-tools

The records use the format of [adr-tools](https://github.com/npryce/adr-tools), and `.adr-dir` points it at `adr/`.

```bash
adr new "Title of the decision"
```

The [template](../adr/templates/template.md) starts a record as Proposed. Add the new record to the table in 9.1; the `notes` check fails until you do. When a record supersedes an earlier one, `adr new -s NUMBER "Title"` links the two, and you change the earlier status by hand.

Keep other Markdown files out of `adr/`: Structurizr's ADR import fails on any file without a number.
