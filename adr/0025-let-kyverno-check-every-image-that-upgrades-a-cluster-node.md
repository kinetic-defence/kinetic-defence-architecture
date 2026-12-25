# 25. Let Kyverno check every image that upgrades a cluster node

Date: 2026-12-25

## Status

Accepted

## Context

[ADR-0009](0009-build-virtual-machine-hosts-from-immutable-kairos-images.md) builds hosts from signed Kairos images. It relies on Kairos' own signature check, and on the Kairos operator to upgrade cluster nodes. A test on throwaway machines on 24 December 2026 showed that these two do not work together as expected:

1. **Kairos' own check refused every image, also correctly signed ones.** Kairos 4.9.3 calls cosign, and cosign looked for an entry in a transparency log. Our signatures have none, because our pipeline keeps them private. The image that we built also had no cosign program in it.
2. **The Kairos operator skips that check.** It starts the new image as a container and copies the files from there. Without another control, it installed an unsigned image, and the node started from it.
3. **Kyverno sees that container before it starts.** With our signature rule, it refused an unsigned image and an image signed with the wrong key, and it let the signed one through.

## Decision

**In a cluster, Kyverno is the required check for host images. Kairos' own check is not counted as a barrier until a test shows that it accepts our signatures.**

1. **One rule.** Host images pass the same signature rule as application images, with a key of their own.
2. **No exemption.** The namespace of the Kairos operator is never exempt from admission control. [ADR-0016](0016-fail-closed-fail-static-or-fail-loud.md) exempts only what a cluster needs to start.
3. **Listed registries only.** A signature rule covers the registries that it names. A second rule refuses images from all others.
4. **Kyverno stays available during an upgrade.** The operator empties a node before it upgrades it. So a cluster has at least two nodes, and Kyverno runs on more than one.
5. **Machines outside a cluster** are replaced, not upgraded, as ADR-0009 says. The deploy job checks the signature before it creates the machine.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Kyverno checks host images | Already in the design. One rule for everything that runs. Worked in the test | Kyverno becomes critical to upgrades. One-node clusters need another way |
| Repair Kairos' own check | A check on the host itself, independent of the cluster | Needs cosign in the image and a changed call, which we would maintain. The operator still skips it |
| Record our signatures in a public log | May satisfy Kairos without changes. Not tested | Publishes when we build, and what. The operator still skips the check |
| Run our own transparency log | Keeps the records private | One more service to protect. Not tested. The operator still skips the check |

## Consequences

**Easier:** One signature rule for applications and hosts. A refusal is visible in one place.

**Harder:** Upgrades depend on Kyverno. On a cluster with one node, the operator removed Kyverno from the node first, and every upgrade was then refused, signed or not. After a refusal, the node stays closed to new work until a person opens it.

**What we give up:** a second, independent check on the host. Whoever controls the cluster can switch Kyverno off and install any host image. Trusted Boot would close this gap, and it is still a goal in ADR-0009.

**Adds to:** ADR-0009, point 5, and ADR-0016. It reverses neither.

## Verification

KRN-06 and KRN-12 in [Kernel](../layers/kernel.md#requirements).

The maintainer accepted this record on 2026-12-25, with tests still open.

Tested on one node, with the step that empties the node switched off: the operator with Kyverno refused an unsigned image and one with the wrong key, and installed the signed one.

**Not tested:** an upgrade in a cluster with two nodes, the rule for registries, and the check in the deploy job.

## Sources

- [What the first test showed](../arc42/08-integration.md#what-the-first-test-showed), 24 December 2026
- [Kairos: image sources, on cosign verification](https://kairos.io/docs/reference/image-sources/)
- [Kairos operator 0.5.0: source code](https://github.com/kairos-io/kairos-operator/tree/v0.5.0)
- [Kyverno 1.20: release announcement](https://kyverno.io/blog/2026/11/12/announcing-kyverno-release-1.20/)
