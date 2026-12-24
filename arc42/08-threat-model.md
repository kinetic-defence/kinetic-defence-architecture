---
type: architecture
scope: Architecture
subject: "What KINETIC defends against, and which layer answers each technique"
artifact: arc42-08-threat-model
status: draft
owner: "@atterdag"
concepts: [arc42, threat-model, agentic-attacks]
tags: [architecture, kinetic, arc42]
sources:
  - "[FBI FLASH-20261113-001, ARTEX](https://www.ic3.gov/csa/2026/261113.pdf)"
  - "[Cyllex: ARTEX intrusions](https://cyllex.io/blog/posts/artex-agentic-intrusion-framework.html)"
date: 2026-12-24
---

# 8. Threat model

Part of the [arc42 documentation](README.md).

## The reference threat

An attacker who uses AI agents to scan, exploit and move at machine speed. ARTEX is the documented example. The FBI alert says that it:

- has been used maliciously since at least August 2026, across many sectors;
- is good at finding neglected systems, such as partner portals and legacy services;
- is noisy, but leaves little time to respond.

The design must not depend on recognising one tool, because copies and variants circulate.

## Techniques and layers

The techniques come from the FBI alert, except password spraying (Cyllex). The mapping to layers is our own assessment and has not been tested.

| Technique | First barrier | If that fails |
| :-- | :-- | :-- |
| Exploiting a public application | [Edge](../layers/edge.md) | [Kernel](../layers/kernel.md), [Network](../layers/network.md) |
| Web shell | [Kernel](../layers/kernel.md) | [Network](../layers/network.md), [Telemetry](../layers/telemetry.md) |
| Leaked or hard-coded credentials | [Kernel](../layers/kernel.md), before merge | [Identity](../layers/identity.md), [Edge](../layers/edge.md) |
| Password spraying | [Edge](../layers/edge.md) | [Telemetry](../layers/telemetry.md) |
| Cloud metadata abuse | [Network](../layers/network.md) | [Identity](../layers/identity.md) |
| Supply-chain compromise | [Kernel](../layers/kernel.md), at admission | [Network](../layers/network.md) |
| Pass-the-ticket, pass-the-hash | [Network](../layers/network.md) | [Telemetry](../layers/telemetry.md) |
| Forgotten or legacy systems | [Intent](../layers/intent.md) | [Network](../layers/network.md) |
| Misuse of a valid service identity | [Control](../layers/control.md) | [Telemetry](../layers/telemetry.md) |

The last row is our addition, not from the alert.

## Not covered yet

- An insider with approval rights in the pipeline.
- Attacks on the hardware or firmware.
- Denial of service larger than the internet connection.
- Windows endpoints and Active Directory hardening.
