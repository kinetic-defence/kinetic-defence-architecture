---
type: note
scope: Architecture
subject: "KINETIC layer 5, Kernel: workload and runtime"
artifact: layer
status: proposed
owner: "@atterdag"
concepts: [defence-in-depth, kernel]
tags: [architecture, kinetic]
sources:
  - "[Trivy: GHSA-69fq-xp46-6x23](https://github.com/aquasecurity/trivy/security/advisories/GHSA-69fq-xp46-6x23)"
  - "[Tetragon: enforcement](https://tetragon.io/docs/concepts/enforcement/)"
  - "[Tetragon: hook points](https://tetragon.io/docs/concepts/tracing-policy/hooks/)"
date: 2026-12-24
---

# K — Kernel

**Layer 5: Workload and runtime.** Should this run, and behave like this?

## Purpose

Refuse unsafe software before it starts, and stop harmful behaviour while it runs.

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
|  | [Gitleaks](https://github.com/gitleaks/gitleaks) | Finds secrets before merge | MIT | Initial |
| <a href="https://trivy.dev/"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/logos/trivy-dark.svg"><img src="../assets/logos/trivy.svg" alt="Trivy logo" height="32"></picture></a> | [Trivy](https://trivy.dev/) | Finds known vulnerabilities in images and dependencies | Apache-2.0 | Initial |
| <a href="https://www.sigstore.dev/"><img src="../assets/logos/cosign.svg" alt="cosign logo" height="32"></a> | [cosign](https://www.sigstore.dev/) | Signs images and verifies signatures | Apache-2.0 | To confirm |
| <a href="https://kyverno.io/"><img src="../assets/logos/kyverno.svg" alt="Kyverno logo" height="32"></a> | [Kyverno](https://kyverno.io/) | Refuses unsigned images and unsafe settings at admission | Apache-2.0 | To confirm |
| <a href="https://tetragon.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/logos/tetragon-dark.svg"><img src="../assets/logos/tetragon.svg" alt="Tetragon logo" height="32"></picture></a> | [Tetragon](https://tetragon.io/) | Ties processes, files and connections to a binary, and blocks through eBPF | Apache-2.0; its eBPF code is dual-licensed BSD-2-Clause or GPL-2.0 | Initial |

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| KRN-01 | A merge that adds a secret is refused | Push a test secret on a branch |
| KRN-02 | Only images signed by the pipeline start in the cluster | Deploy an unsigned image |
| KRN-03 | A network-facing service cannot start a shell | Start a shell from a test service |
| KRN-04 | Prevention uses `Override` or a denying LSM hook, not `Sigkill` alone | Confirm that the blocked file write leaves no data |
| KRN-05 | Every policy runs in observe mode before it blocks | Change history shows both steps |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| Tetragon agent stops | Confirm by test whether policy stays in force. Alert when the agent is absent |
| Kyverno is unavailable | Its webhook failure policy decides. Choose fail closed for production namespaces, with a tested way back |

## Limits

- `Sigkill` ends the process, but the call that triggered it may have completed.
- LSM hooks need `bpf` in `/sys/kernel/security/lsm`.
- A signature proves who built an image, not that it is harmless.
- A scanner is itself a supply-chain risk. Trivy's releases and GitHub Actions were compromised for some hours in March 2026. Pin it by digest or commit, and give its job no secrets.

## Open questions

- Which kernel versions are in scope?
- What do the agents cost in memory and CPU on the target hardware?
