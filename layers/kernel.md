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
  - "[Tetragon: required kernel options](https://tetragon.io/docs/installation/faq/)"
  - "[Kairos: immutable layout](https://kairos.io/docs/architecture/immutable/)"
  - "[Kairos: Trusted Boot](https://kairos.io/docs/installation/trustedboot/)"
  - "[Kairos: boot assessment](https://kairos.io/docs/upgrade/boot_assessment/)"
  - "[Hadron: kernel configurations](https://github.com/kairos-io/hadron/tree/93e1721ffebae782649b4ce6fd9ea78adc62aedf/files/kernel)"
  - "[Kairos: SELinux](https://kairos.io/docs/security/selinux/)"
  - "[Kubernetes: kernel security constraints](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/)"
date: 2026-12-25
---

# K — Kernel

**Layer 5: Workload and runtime.** Should this run, and behave like this?

## Purpose

Refuse unsafe software before it starts, and stop harmful behaviour while it runs. This includes the host: its operating system is a signed image that is replaced, not changed.

**New to this?** [The idea explained](../arc42/08-concepts-explained.md#ebpf-and-the-kernel). **In the design:** [the parts of this layer, drawn](../arc42/05-building-block-view.md#kernel).

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
|  | [Gitleaks](https://github.com/gitleaks/gitleaks) | Finds secrets before merge | MIT | Initial |
| <a href="https://trivy.dev/"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/logos/trivy-dark.svg"><img src="../assets/logos/trivy.svg" alt="Trivy logo" height="32"></picture></a> | [Trivy](https://trivy.dev/) | Finds known vulnerabilities in images and dependencies | Apache-2.0 | Initial |
| <a href="https://www.sigstore.dev/"><img src="../assets/logos/cosign.svg" alt="cosign logo" height="32"></a> | [cosign](https://www.sigstore.dev/) | Signs images with a key that stays in OpenBao, and verifies signatures | Apache-2.0 | Added |
| <a href="https://kyverno.io/"><img src="../assets/logos/kyverno.svg" alt="Kyverno logo" height="32"></a> | [Kyverno](https://kyverno.io/) | Refuses unsigned images and unsafe settings at admission | Apache-2.0 | Added |
| <a href="https://tetragon.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/logos/tetragon-dark.svg"><img src="../assets/logos/tetragon.svg" alt="Tetragon logo" height="32"></picture></a> | [Tetragon](https://tetragon.io/) | Ties processes, files and connections to a binary, and blocks through eBPF | Apache-2.0; its eBPF code is dual-licensed BSD-2-Clause or GPL-2.0 | Initial |
| <a href="https://kairos.io/"><img src="../assets/logos/kairos.svg" alt="Kairos logo" height="32"></a> | [Kairos](https://kairos.io/) | Builds the immutable operating system image for virtual machines and cluster nodes ([ADR-0009](../adr/0009-build-virtual-machine-hosts-from-immutable-kairos-images.md)) | Apache-2.0 | Added |
|  | [SELinux](https://github.com/SELinuxProject/selinux) | Limits every program on hosts of the Red Hat and SUSE families, by labels ([ADR-0026](../adr/0026-confine-programs-with-selinux-or-apparmor.md)) | Kernel part GPL-2.0. Tools GPL-2.0, LGPL-2.1 or public domain, by part | Added |
|  | [AppArmor](https://apparmor.net/) | The same on hosts with Debian or Ubuntu, by paths (ADR-0026) | GPL-2.0; LGPL-2.1 for its library | Added |

**SELinux or AppArmor, never both on one host.** The kernel starts only one of them.

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented yet. KRN-04, KRN-06 and KRN-13 were [tried on throwaway machines](../arc42/08-integration.md#what-the-first-test-showed).

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| KRN-01 | A merge that adds a secret is refused | Push a test secret on a branch |
| KRN-02 | Only images signed by the pipeline start in the cluster | Deploy an unsigned image |
| KRN-03 | A network-facing service cannot start a shell | Start a shell from a test service |
| KRN-04 | Prevention uses `Override` or a denying LSM hook, not `Sigkill` alone | Confirm that the blocked file write leaves no data |
| KRN-05 | Every policy runs in observe mode before it blocks | Change history shows both steps |
| KRN-06 | A host installs only an operating system image signed by the pipeline | Offer an unsigned image as an upgrade, through the operator and directly on the host. Then offer a signed one, which must be accepted |
| KRN-07 | A change to the operating system of a running host is gone after a reboot, except in listed paths | Change files inside and outside those paths, and reboot |
| KRN-08 | A host that cannot boot a new image returns to the previous one by itself | Deploy an image that fails to boot |
| KRN-09 | If admission control does not answer, nothing new starts in production namespaces | Stop Kyverno in a test cluster and deploy |
| KRN-10 | On every Linux host, SELinux or AppArmor enforces, and each container without a listed exception is confined by it | Read the mode on the host, and the label of a running container in `/proc/1/attr/current` |
| KRN-11 | A workload that asks to run without these limits is refused, unless it is listed | Deploy a privileged pod, and one that asks for `Unconfined` |
| KRN-12 | Only images from listed registries start in the cluster, host images included | Deploy a signed image from another registry |
| KRN-13 | A protected file cannot be changed through another name for it | Write through a hard link, a bind mount and a renamed folder |
| KRN-14 | An event from a process on the host itself, outside any container, reaches the log store | Trigger a refusal from a shell on a test host |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| Tetragon agent stops | In one test, the policy held for about 13 seconds after the agent was killed. Then writes succeeded for about 4 seconds, until the agent had restarted. Alert when the agent is absent |
| SELinux or AppArmor is off, or has no policy | **Nothing breaks, so nobody notices.** Tetragon continues. Alert on every host that does not enforce |
| Kyverno is unavailable | Fail closed in production namespaces: nothing new starts, and what runs continues. The namespaces that a cluster needs to recover are exempt ([ADR-0016](../adr/0016-fail-closed-fail-static-or-fail-loud.md)) |
| A new host image fails to boot | The host returns to the previous image. A failing application does not trigger this, so check health after each upgrade |
| The host image signing key is lost or stolen | With Trusted Boot, lost keys stop upgrades of installed hosts. Keep a tested offline copy, and a procedure to replace the key |

## Limits

- Kyverno checks signatures with `ImageValidatingPolicy`. The older `ClusterPolicy` [no longer runs since version 1.20](https://kyverno.io/blog/2026/11/12/announcing-kyverno-release-1.20/).
- `Sigkill` ends the process, but the call that triggered it may have completed.
- LSM hooks need `bpf` in `/sys/kernel/security/lsm`.
- A signature proves who built an image, not that it is harmless.
- A scanner is itself a supply-chain risk. Trivy's releases and GitHub Actions were compromised for some hours in March 2026. Pin it by digest or commit, and give its job no secrets.
- **An immutable host is not a clean host.** By default Kairos keeps paths such as `/etc/systemd`, `/etc/ssh`, `/root`, `/home` and `/opt` across reboots. Watch them with Tetragon.
- **Kairos can come with a kernel that does not fit Tetragon.** Its default base, Hadron, offers two. Read on 2026-12-24, the `cloud` kernel for VMs lacks options that Tetragon lists as required, among them `CONFIG_BPF_EVENTS` and `CONFIG_FTRACE_SYSCALLS`. The `default` kernel has those, and the BPF LSM, but not function error injection, so expect LSM hooks to work there and `Override` on kprobes not to. ADR-0009 therefore uses a general-purpose distribution that Kairos supports. Test its kernel too.
- **Kairos' own signature check does not accept our signatures.** Version 4.9.3 expects an entry in a transparency log. The Kairos operator skips the check, so Kyverno must do it ([ADR-0025](../adr/0025-let-kyverno-check-every-image-that-upgrades-a-cluster-node.md)).
- **A rule that names a file by its path can be bypassed.** In a test of Tetragon 1.8.0, a hard link, a bind mount and a renamed folder each got around it. A rule on the file's directory entry (type `dentry`), with `inode_link` and `path_rename` covered, stopped all three. The hook `path_link` did not stop the hard link, and we do not know why.
- **A file that is already open stays partly open.** After the rule was loaded, a write through an earlier handle was refused, but shortening the file and writing through mapped memory succeeded. Load the policy before the service starts. The hook `file_truncate` may close the first gap; we have not tested it.
- **Tetragon's Helm chart hides host events from its log file by default.** Its `export-denylist` leaves out processes outside a pod. Change it, or KRN-14 fails.
- **SELinux on Kairos is off by default, and Kubernetes on top of it is not tested by Kairos.** It works on the Red Hat and SUSE families only, starts every boot in permissive mode, and stays there if labelling files fails.
- **AppArmor can be on and still do nothing.** Without `apparmor_parser` on the host, containerd starts containers without a profile and reports no error. The Kairos documentation does not mention AppArmor.
- SELinux and AppArmor do not limit privileged containers. Cilium and Tetragon run unconfined in their standard settings, so protect these two most.
- The default AppArmor profile protects the host from the container. It does not stop a service from changing its own files. That is a task for Tetragon.
- Kairos is a CNCF Sandbox project, the earliest maturity level.

## Open questions

- Which kernel versions are in scope?
- Which of the distributions that Kairos supports is the base of the images? With [ADR-0026](../adr/0026-confine-programs-with-selinux-or-apparmor.md) this also decides between SELinux and AppArmor.
- Which target platforms offer a virtual TPM, and does Trusted Boot work there with a cloud image? The Kairos guide describes an installation from ISO.
- What do the agents cost in memory and CPU on the target hardware?
