---
type: architecture
scope: Architecture
subject: "arc42 section 12: the terms used in this repository"
artifact: arc42-12-glossary
status: draft
owner: "@atterdag"
concepts: [arc42, glossary]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 12. Glossary

Part of the [arc42 documentation](README.md).

| Term | Meaning here |
| :-- | :-- |
| ADR | Architecture decision record: a short note about one decision and its reasons |
| Admission control | The check a Kubernetes cluster makes before it accepts a new or changed object |
| C4 | A way to draw a system at four levels of detail: context, containers, components, code |
| Default deny | Everything is refused unless it is listed |
| Defence in depth | Several independent controls, so that the failure of one is not the failure of all |
| Drift | A difference between what should be configured and what is |
| eBPF | A Linux kernel feature that runs small, checked programs inside the kernel |
| Egress | Traffic that leaves a workload or a zone |
| Fail closed | When a control fails, requests are refused |
| GitOps | A controller applies what is in Git, and corrects differences |
| Glue code | Code that connects two projects without being a control itself |
| Immutable host image | An operating system that is read-only while it runs, and is replaced as a whole to change it |
| Intent | What should exist and be allowed, as opposed to what is configured now |
| L3/L4, L7 | Network layers. L3/L4 is about addresses and ports, L7 about the content of requests such as HTTP |
| LSM | Linux Security Modules: the kernel's hooks for refusing an action |
| Mutual TLS (mTLS) | An encrypted connection in which both sides prove their identity |
| OSI-approved licence | A licence that the Open Source Initiative recognises as open source |
| Policy decision and enforcement | Deciding whether something is allowed, and carrying out that decision. KINETIC keeps them apart |
| SPIFFE, SPIRE | SPIFFE is a standard for workload identity. SPIRE is a program that issues such identities |
| SVID | The short-lived identity document that SPIRE issues to a workload |
| WAF | Web application firewall: refuses requests that match known attack patterns |
| Workload | A running program or service that KINETIC protects |
