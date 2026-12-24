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

**You learn here:** whom we expect as an attacker, what they do, and which layer answers. A **threat model** is a list of what can go wrong, made before it does.

## The reference threat

An attacker who uses AI agents to scan, exploit and move at machine speed. ARTEX is the documented example. The FBI alert says that it:

- has been used maliciously since at least August 2026, across many sectors;
- is good at finding neglected systems, such as partner portals and legacy services;
- is noisy, but leaves little time to respond.

The design must not depend on recognising one tool, because copies and variants circulate.

## Techniques and layers

Read a row from left to right: who stops it first, who is next, and who sees it.

![Which layer answers which attack](../assets/diagrams/threats-by-layer.svg)

A row with only one "First" and one "Next" is where the design is thin.

| Technique | In plain words | First barrier | If that fails |
| :-- | :-- | :-- | :-- |
| Exploiting a public application | Using a flaw in something that faces the internet | [Edge](../layers/edge.md) | [Kernel](../layers/kernel.md), [Network](../layers/network.md) |
| [Web shell](https://attack.mitre.org/techniques/T1505/003/) | Leaving a small page on a web server that runs commands | [Kernel](../layers/kernel.md) | [Network](../layers/network.md), [Telemetry](../layers/telemetry.md) |
| Leaked or hard-coded credentials | Finding a password in source code | [Kernel](../layers/kernel.md), before merge | [Identity](../layers/identity.md), [Edge](../layers/edge.md) |
| [Password spraying](https://owasp.org/www-community/attacks/Password_Spraying_Attack) | Trying one common password on many accounts | [Edge](../layers/edge.md) | [Telemetry](../layers/telemetry.md) |
| [Cloud metadata abuse](https://attack.mitre.org/techniques/T1552/005/) | Asking the cloud's internal address for the machine's own credentials | [Network](../layers/network.md) | [Identity](../layers/identity.md) |
| Supply-chain compromise | Hiding harmful code in something we install | [Kernel](../layers/kernel.md), at admission | [Network](../layers/network.md) |
| [Pass-the-ticket, pass-the-hash](https://attack.mitre.org/techniques/T1550/) | Using a stolen proof of sign-in instead of the password | [Network](../layers/network.md) | [Telemetry](../layers/telemetry.md) |
| Forgotten or legacy systems | Entering through what nobody looks after | [Intent](../layers/intent.md) | [Network](../layers/network.md) |
| Misuse of a valid service identity | Asking for things in the name of a stolen service | [Control](../layers/control.md) | [Telemetry](../layers/telemetry.md) |
| Sending data out | Copying what was found to the attacker | [Edge](../layers/edge.md), outbound | [Network](../layers/network.md) |

The techniques come from the FBI alert, except password spraying (Cyllex) and the last two rows, which are our additions. The mapping to layers is our own assessment and has not been tested.

## Not covered yet

- An insider with approval rights in the pipeline.
- Attacks on the hardware or firmware.
- Denial of service larger than the internet connection.
- Windows endpoints and Active Directory hardening.
