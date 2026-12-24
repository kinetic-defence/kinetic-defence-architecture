# 9. Build virtual machine hosts from immutable Kairos images

Date: 2026-12-24

## Status

Accepted

## Context

The first draft protects containers and assumes a host below them. It does not say what that host runs, how it is built or how it is changed. A host that is patched and configured in place drifts, and an attacker with root on it can change it permanently. Every agent of the Kernel, Identity and Network layers depends on that host.

The maintainer asked on 2026-12-24 for [Kairos](https://kairos.io/) to deploy immutable virtual machines (VMs). Kairos turns a Linux distribution into a bootable image that is built like a container image. The root file system is read-only, and an upgrade replaces the whole image and keeps the previous one.

## Decision

**Virtual machines, including cluster nodes, start from Kairos images that the CI pipeline builds and signs. A change is a new image, not a change on the host.**

1. **One layer.** Kairos belongs to Kernel (layer 5), because the host image decides what may run and which kernel controls exist. Intent governs it, as it governs every layer: definitions are in Git, and changes go through the pipeline.
2. **Build.** The pipeline builds the image from a pinned base, scans it with Trivy and signs it with cosign.
3. **Create.** OpenTofu creates VMs from the image.
4. **Upgrade.** Cluster nodes are upgraded by the Kairos operator, from a version in Git that Flux applies. A VM outside a cluster is replaced by a new one, with its data on a separate disk.
5. **Verify.** Signature verification is switched on in the Kairos configuration, with our public key. It is off unless configured.
6. **Base and kernel.** The base is a general-purpose Linux distribution that Kairos supports, with a kernel that has what Tetragon needs. The `cloud` kernel of Hadron, the default Kairos base, does not have it today.
7. **Ansible** keeps network devices and hosts that cannot run Kairos. It does not configure Kairos hosts.
8. **Trusted Boot** (Secure Boot, measured boot and disk encryption) is the goal where the platform offers a virtual TPM. It is not required until it has been tested on a target platform.

Image definitions and cloud-config files are configuration under [ADR-0007](0007-write-our-own-code-only-in-rust.md), not our own code.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Kairos (Apache-2.0) | Works with several distributions, with or without Kubernetes. Built and signed with the tools we already list | CNCF Sandbox, the earliest maturity level. Many paths stay writable |
| Talos Linux (MPL-2.0) | No shell or console, and managed only through an API with mutual TLS. Smaller attack surface | Its own system instead of a distribution of choice, and services must run as containers |
| General-purpose Linux with Ansible | Known to most teams, and runs everything | Drift, and changes by an attacker survive a reboot |

Talos is the strongest alternative. Compare again if every host turns out to be a cluster node.

## Consequences

**Easier:** Rebuilding a host, going back to the previous version, and showing exactly what a host runs.

**Harder:** Small changes, because each needs an image and a reboot. The signing keys become critical: with Trusted Boot, losing them means that installed hosts cannot be upgraded. Software that expects to install packages on the host needs a new image.

**Immutable has limits.** By default, paths such as `/etc/systemd`, `/etc/ssh`, `/root`, `/home` and `/opt` survive a reboot, so an attacker with root can still persist there. Telemetry and Tetragon must watch them. An automatic return to the previous image covers a failed boot, not a failed application.

## Verification

KRN-06, KRN-07 and KRN-08 in [Kernel](../layers/kernel.md#requirements). The maintainer accepted this record on 2026-12-24, stating that supported Linux distributions have already been proved to work as the base. This repository holds no test record of its own.

Still to be shown here, on one VM: that Tetragon blocks on the chosen kernel, and that an unsigned upgrade is refused.

## Sources

Read on 2026-12-24.

- [Kairos: licence](https://github.com/kairos-io/kairos/blob/master/LICENSE)
- [CNCF: Kairos, Sandbox since April 2024](https://www.cncf.io/projects/kairos/)
- [Kairos: immutable layout and persistent paths](https://kairos.io/docs/architecture/immutable/)
- [Kairos: Trusted Boot requirements and keys](https://kairos.io/docs/installation/trustedboot/)
- [Kairos: boot assessment](https://kairos.io/docs/upgrade/boot_assessment/)
- [Kairos: image sources, on cosign verification](https://kairos.io/docs/reference/image-sources/), and the `cosign` and `cosign-key` settings in [its configuration code](https://github.com/kairos-io/kairos/blob/master/sdk/types/config/config.go)
- [Kairos: base distributions and their features](https://kairos.io/docs/reference/featuresets/)
- [Hadron: `cloud` kernel configuration](https://github.com/kairos-io/hadron/blob/93e1721ffebae782649b4ce6fd9ea78adc62aedf/files/kernel/cloud.config) and [Tetragon: required kernel options](https://tetragon.io/docs/installation/faq/)
- [Talos Linux: README](https://github.com/siderolabs/talos#readme)
- The disadvantages of the general-purpose option are general knowledge, not checked for this record.
