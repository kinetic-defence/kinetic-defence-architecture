# 23. Start from a temporary seed, and rebuild from it

Date: 2026-12-24

## Status

Accepted

## Context

Accepted decisions make eight parts wait for each other. A host starts only from a signed image (ADR-0009). The image is built by runners that work for Forgejo and signed by OpenBao (ADR-0012). Both run in the Platform cluster, where Flux installs them (ADR-0011). Flux pulls from Forgejo, and the cluster runs on those hosts. [Section 8](../arc42/08-integration.md#what-must-start-first) draws the knot.

Something must therefore be trusted before the platform can check it. If nobody decides what, it becomes a laptop with a key that is never removed. The same question returns on the worst day: after an attack, when the platform must be rebuilt and nothing on it can be trusted.

SPIRE and OpenBao also need a first certificate, and no record says where the top of that chain is.

## Decision

**The first images come from a small temporary seed. The platform then rebuilds everything with its own key, and the seed is destroyed. The same seed is the way back after a disaster.**

```mermaid
flowchart LR
    A["1. Root key<br/>made offline"] --> B["2. Seed<br/>builds and signs<br/>the first images"] --> C["3. Platform<br/>starts from them"] --> D["4. Platform<br/>rebuilds all, with<br/>its own key"] --> E["5. Seed's key<br/>is refused,<br/>seed is destroyed"]
    E -. "after a disaster,<br/>and in a yearly rehearsal" .-> B
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A,D k
    class B,C n
    class E h
```

1. **Root key.** Each environment has one root key. Two people make it on a machine without a network, and store copies in two places. It signs two intermediate certificates, one for SPIRE's root server and one for OpenBao, and is locked away.
2. **Seed.** One machine outside the five zones, with Forgejo, a runner and OpenBao. It uses the same definitions in Git as the platform. It verifies what it downloads, builds the first images, and signs them with a key of its own.
3. **Start.** The hosts accept the seed's key. Cilium starts with the cluster, and Flux takes it over. Kyverno is the last to be switched to refusing.
4. **Handover.** Git moves to the platform with its history. The platform's OpenBao makes a *new* key. The key of the seed is never copied. The pipeline rebuilds and signs everything, and hosts and clusters move to it.
5. **End.** The seed's key is removed from every reader, and the seed is erased. Its description stays in Git, with a copy in the backup store and one offline.
6. **Rehearsal.** Once a year, and after a change to the start, the platform is rebuilt in isolation from the seed and the backups.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Temporary seed, then rebuild | No permanent extra system. The way in is also the way back | A key ceremony, a handover, and a rehearsal |
| A permanent management cluster | Common practice, and always ready | Who starts *that* one? It becomes one more root that can change every layer, against P4 |
| Forgejo and OpenBao outside the clusters, for good | Cuts most of the loops | Two critical systems without Flux, Kyverno and Cilium. Changes ADR-0015. Their hosts still need a first signed image |
| A hosted service such as GitHub for the start | Quick | An outside party holds the beginning of every layer. A later rebuild depends on it |
| Start by hand and write it down | Nothing to build | The notes are wrong by the time they are needed, and unsigned parts stay |

## Consequences

**Easier:** Rebuilding after an attack without trusting what was attacked. Showing where every running image came from. Creating the test environment and the closed range, because they start the same way.

**Harder:** For a short time, the seed is the most powerful machine there is. Two keys are accepted during the handover. The rehearsal costs time every year.

**Not solved:** harmful software that is already in a project we download. Signatures and scans at the seed lower that risk, and do not remove it.

**Adds to:** ADR-0009, ADR-0012 and ADR-0014. It reverses none of them. New: INT-13, and risk R20 in [section 11](../arc42/11-risks-and-technical-debt.md).

**Changed with it:** the Intent layer, sections 5 and 7, and the C4 model. The seed is temporary, so it is not in the reference environment.

## Verification

INT-13 passes: an image signed by the seed is refused after the handover, and a rehearsal rebuilds the platform from seed and backups. Record how long that takes. Nothing has been tested.

SPIRE documents [an upstream authority on disk](https://github.com/spiffe/spire/blob/main/doc/plugin_server_upstreamauthority_disk.md) that can join an existing chain. Test it together with nested servers, because we found no description of that combination.

## Sources

Read on 2026-12-24.

- [SPIRE: upstream authority from disk](https://github.com/spiffe/spire/blob/main/doc/plugin_server_upstreamauthority_disk.md)
- [OpenBao: certificates engine](https://openbao.org/docs/secrets/pki/)
- [Kubernetes: a cluster needs a network plug-in](https://kubernetes.io/docs/concepts/extend-kubernetes/compute-storage-net/network-plugins/)
- That a permanent management cluster is common practice is general knowledge, not checked for this record.
- The knot follows from the accepted records. The steps, and the judgement of the options, are our own.
