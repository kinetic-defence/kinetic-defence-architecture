# 11. Deploy to clusters with Flux

Date: 2026-12-24

## Status

Accepted

## Context

Policies for Cilium, Tetragon, Kyverno, Envoy, OPA and SPIRE must reach every cluster, and stay as approved. A pipeline that pushes to clusters needs a powerful credential for each. A controller inside the cluster that pulls needs none from outside. This way of working is called GitOps: the wanted state is declared, versioned, pulled automatically and continuously reconciled.

## Decision

**Each cluster runs its own Flux, which pulls signed policy bundles from the registry and corrects differences.**

1. The pipeline publishes an approved version as a signed bundle. Flux verifies the cosign signature before it applies anything.
2. Flux acts through a separate service account for each area, with only the rights that the area needs.
3. No system outside the cluster holds a credential that can change the cluster.
4. An emergency change by hand is possible for named people. Flux reports or reverts it, and the change goes back to Git.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Flux (Apache-2.0) | Verifies signatures of bundles, uses Kubernetes' own access control, and has no web interface to protect | People need command-line tools or dashboards to see its state |
| Argo CD (Apache-2.0) | Web interface that shows the state clearly | The interface, its accounts and its access control are one more thing to protect |
| The pipeline pushes | No extra component | The pipeline holds a key to every cluster, against P4. Drift is not corrected |

Both controllers are graduated CNCF projects. Argo CD is the better choice where many application teams need a shared view.

## Consequences

**Easier:** Rebuilding a cluster, and showing which version of a policy is in force.

**Harder:** Quick fixes, because a change by hand is undone. Flux becomes a target, because it can change the policy of its cluster.

## Verification

INT-03 and INT-07 pass. Offer Flux an unsigned bundle, and confirm that nothing changes.

## Sources

Read on 2026-12-24.

- [OpenGitOps: principles](https://opengitops.dev/)
- [Flux: OCI repositories and signature verification](https://fluxcd.io/flux/components/source/ocirepositories/)
- [Flux: security](https://fluxcd.io/flux/security/)
- [CNCF: Flux](https://www.cncf.io/projects/flux/) and [Argo](https://www.cncf.io/projects/argo/)
