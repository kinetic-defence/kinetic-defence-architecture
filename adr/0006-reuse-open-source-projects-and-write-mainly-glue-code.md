# 6. Reuse open-source projects and write mainly glue code

Date: 2026-12-24

## Status

Accepted

## Context

Every layer needs controls that mature open-source projects already provide: a proxy, a policy engine, a secrets store, an eBPF agent. Writing our own versions would take years, and new security code is itself a risk. What the projects do not provide is the connection between them. Nautobot, for example, holds firewall intent but does not deploy it.

The maintainer set the direction on 2026-12-24: reuse existing free and open-source projects, and mainly write glue code. It was worded as a starting point, not as a final rule.

## Decision

**KINETIC reuses existing open-source projects for its controls, and writes code mainly to connect them.**

1. For each need, look in this order: a listed project's own feature, its configuration, another open-source project, then our own code.
2. Glue code moves, translates or checks data between projects. It does not make security decisions that a listed project can make.
3. No forks. A change that a project needs is offered to that project.
4. A control of our own, as opposed to glue, needs its own ADR that says which projects were examined and why none fits.
5. A new project has an OSI-approved licence (principle P7), belongs to one layer, and is listed in that layer's document with its purpose and licence.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Reuse, and write glue | Tested components, and a small code base to secure | We depend on many release cycles and interfaces |
| Build our own controls | Full control of the design | Large effort, and unproven security code |
| Adopt one integrated platform | Fewer interfaces | One supplier's failure reaches several layers, against principle P4 |

## Consequences

**Easier:** Starting, reviewing our own code, and replacing one project without redesigning the rest.

**Harder:** Following upstream changes, licences and incidents. An upstream compromise reaches us: Trivy, a project on the list, was compromised in March 2026. Pin versions and verify signatures.

## Verification

Each layer document lists its projects with purpose and licence. Every crate in this organisation names the projects that it connects.

## Sources

- [Trivy: ecosystem supply chain temporarily compromised, GHSA-69fq-xp46-6x23](https://github.com/aquasecurity/trivy/security/advisories/GHSA-69fq-xp46-6x23)
- [Nautobot Firewall Models: overview](https://docs.nautobot.com/projects/firewall-models/en/latest/user/app_overview/)
