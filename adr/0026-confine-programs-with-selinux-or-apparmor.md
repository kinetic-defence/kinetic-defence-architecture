# 26. Confine programs with SELinux or AppArmor, as the host's distribution does

Date: 2026-12-25

## Status

Accepted

## Context

The Kernel layer checks software before it starts, and Tetragon blocks what our own rules name while it runs. Between them is a gap: nothing in the design limits a program to what it needs when no rule names the harmful act. If the Tetragon agent or its policy is missing, nothing else in this layer watches a running program.

Linux has an answer: **mandatory access control** (MAC). The kernel compares each action of a program with a policy, and the program cannot change that policy, even as root. SELinux and AppArmor are the two common ones. The maintainer asked on 2026-12-25 to add both.

They do the same job in different ways, and they cannot simply be added together:

- **One per host.** In the mainline kernel both are marked *exclusive*: it starts the first and skips the second.
- **The distribution chooses.** Red Hat Enterprise Linux and new installations of openSUSE Leap 16 use SELinux. Debian and Ubuntu use AppArmor.
- **Kairos leaves it to us.** SELinux is off unless switched on at installation, and works on the Red Hat and SUSE families only. Its documentation, read on 2026-12-25, does not mention AppArmor.
- **It can be absent without an error.** containerd gives containers its AppArmor profile only if the program `apparmor_parser` is on the host. One Kairos test image that we built on Ubuntu had AppArmor switched on in the kernel, but not that program, and no profile was loaded. It confined nothing.

## Decision

**Every Linux host enforces exactly one of the two: the one that its distribution supports. It is a floor under Tetragon, not a replacement for it.**

| Base of the host image | Uses | What the image needs besides Kairos |
| :-- | :-- | :-- |
| Red Hat family, SUSE family | SELinux, enforcing | `install.selinux` switched on, and the policies for containers and for the Kubernetes distribution |
| Debian, Ubuntu | AppArmor, enforcing | The AppArmor tools, so that profiles are loaded at start |
| Hadron, Alpine | Neither | Not used as a base for hosts that run workloads |

1. **Start with the standard policy.** Hosts use the policy of the distribution, and containers the default of the container runtime: the type `container_t` with SELinux, or the profile `RuntimeDefault` with AppArmor. We write a profile of our own only for a service that faces the network, and only when a test shows that the standard one is too wide.
2. **Watch, then enforce** (KRN-05). SELinux calls the first step *permissive*, AppArmor *complain*.
3. **Nobody opts out unseen.** Kyverno refuses pods that are privileged, ask for `Unconfined`, or choose an SELinux type outside the Kubernetes baseline. Exceptions are listed in Git with a reason. Cilium and Tetragon are two: their standard settings run them unconfined.
4. **Tetragon keeps its task.** It blocks named behaviour, such as a shell in a web service, and says which workload did it. An action passes only if both allow it.
5. **The policy is part of the host image,** so it is signed and replaced with it (ADR-0009). Profiles of our own come from Git.
6. **Refusals are reported.** The Collector reads them from the audit log of the host (ADR-0018). A host that does not enforce raises an alert.

```mermaid
flowchart LR
    P["A program asks<br/>to open a file"] --> M{"SELinux or AppArmor:<br/>within its limits?"}
    M -- "no" --> X["Refused,<br/>and reported"]
    M -- "yes" --> T{"Tetragon:<br/>a behaviour that<br/>we forbid?"}
    T -- "yes" --> X
    T -- "no" --> O["Allowed"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class P,O n
    class M,T k
    class X d
```

The order differs between kernels. The result does not, because one refusal is enough.

This record does not choose the distribution. It adds a condition to that open choice.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **The one that the distribution supports** | Uses a policy that others maintain and test with that system. Leaves the choice of distribution open | Two systems to know, if we ever use two families of distributions |
| SELinux everywhere | One system. It labels files and processes, so another path to the same file changes nothing | Rules out Debian and Ubuntu as Kairos bases. Harder to learn |
| AppArmor everywhere | Profiles name paths and are easy to read | Not supported by Kairos on the Red Hat and SUSE families. SUSE Linux Enterprise 16 no longer has it |
| Tetragon alone | Nothing new to run | Refuses only what we thought of, and depends on one agent and one project |

"Harder to learn" and "easy to read" are our own judgement.

## Consequences

**Easier:** Surviving a mistake in our own Tetragon rules. Keeping a program that breaks out of its container away from the files of the host. Meeting hardening guides, which commonly ask for one of the two.

**Harder:** Building the host image, because the policy packages must be in it. Finding out why something is refused, because two controls can now say no. Changing to another family of distributions, because profiles of our own do not carry over.

**Not independent of everything.** Both controls live in the same kernel. An attacker who controls the kernel switches off both, so the other layers remain necessary. Privileged containers escape the confinement, which is why point 3 matters as much as point 1.

## Verification

KRN-10 and KRN-11 in [Kernel](../layers/kernel.md#requirements), and TEL-01 for the reports. The maintainer accepted this record on 2026-12-25, before any test. Only the one image described above has been looked at.

To be shown before this counts as working, on the chosen base:

- `/sys/kernel/security/lsm` lists the chosen system **and** `bpf`, which Tetragon needs for its LSM hooks.
- Kubernetes, Cilium and Tetragon run while it enforces. Kairos says that it does not test Kubernetes under SELinux, and that it leaves out the `k3s-selinux` package.
- With SELinux, Kairos starts every boot in permissive mode and changes to enforcing before normal operation. If labelling files fails, it **stays permissive**. The alert in point 6 must catch that.

## Sources

Read on 2026-12-25.

- [Linux kernel: how security modules are chosen](https://docs.kernel.org/admin-guide/LSM/index.html), and [the code that skips a second exclusive one](https://github.com/torvalds/linux/blob/a79543c10b2022bbe6bc557a4c2f945f3b959e9e/security/lsm_init.c)
- [Kairos: SELinux](https://github.com/kairos-io/kairos-docs/blob/7bd3530c3622b8bec80fbb246201a9090c28a3cf/docs/security/selinux.md), for supported bases, defaults and limitations
- [Kubernetes: kernel security constraints](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/), [AppArmor](https://kubernetes.io/docs/tutorials/security/apparmor/) and [Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/)
- [containerd: when AppArmor counts as supported](https://github.com/containerd/containerd/blob/bc4f664957bbc2de75bffbf226003862c2894d4d/pkg/apparmor/apparmor_linux.go)
- [K3s: SELinux](https://docs.k3s.io/advanced#selinux-support)
- [Tetragon: LSM hooks](https://tetragon.io/docs/concepts/tracing-policy/hooks/), and the standard settings of [Cilium](https://github.com/cilium/cilium/blob/7fd225f729ef079cc26a3eaf95c0da867edb0ab3/install/kubernetes/cilium/values.yaml) and [Tetragon](https://github.com/cilium/tetragon/blob/a084f421dbf7785e6d073b49f174b508c244d99b/install/kubernetes/tetragon/values.yaml)
- Defaults: [Red Hat Enterprise Linux 10](https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/10/html/upgrading_from_rhel_9_to_rhel_10/applying-security-policies), [openSUSE Leap 16.0](https://doc.opensuse.org/release-notes/x86_64/openSUSE/Leap/16.0/html/release-notes-leap-160/), [Debian since version 10](https://www.debian.org/releases/buster/amd64/release-notes), [Ubuntu](https://ubuntu.com/server/docs/how-to/security/apparmor/). The Red Hat page was read as a search excerpt only
