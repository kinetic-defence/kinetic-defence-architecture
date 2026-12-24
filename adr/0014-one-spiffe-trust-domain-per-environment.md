# 14. Use one SPIFFE trust domain per environment, with short lifetimes

Date: 2026-12-24

## Status

Accepted

## Context

SPIRE gives each workload a name and a certificate. A **trust domain** is the set of names that one root of trust can issue. Three questions were open: how many trust domains, how a machine proves itself, and how long an identity lives.

A short lifetime limits what a stolen certificate is worth. It also limits how long the services keep working when SPIRE is down.

## Decision

**Each environment, such as test or production, is its own trust domain. A root server certifies one SPIRE server in each cluster.**

1. Test and production share no root. A test identity is worth nothing in production.
2. Inside an environment, SPIRE runs *nested*: the root server is in the platform zone, and each cluster has its own server. A cluster keeps issuing identities when the root cannot be reached.
3. Workload certificates live **4 hours**, and a cluster server's signing certificate **24 hours**. SPIRE's documentation advises a signing certificate of at least six times the workload lifetime. The values are starting points.
4. Cluster nodes prove themselves with a Kubernetes token bound to the node (`k8s_psat`). Virtual machines use their TPM (`tpm_devid`), or a certificate placed at creation (`x509pop`) where there is none.
5. Registrations are Kubernetes objects in Git. Flux applies them, and the SPIRE Controller Manager passes them to the server.
6. Names follow `spiffe://<environment>/<cluster>/<namespace>/<service account>`.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| One domain per environment, nested | Environments are separate, clusters survive loss of the root | More servers |
| One domain for everything | Simplest | A mistake in test can reach production |
| One domain per cluster, federated | Smallest damage from a stolen root | Trust between every pair of clusters must be managed |

## Consequences

**Easier:** Answering "which service was this?", and rebuilding a cluster without touching the others.

**Harder:** Repair must be faster than expiry. If a cluster's SPIRE server stays down, its services lose their certificates within 4 hours, and the first may do so earlier.

**Maturity:** SPIRE Controller Manager's own README describes it as pre-production. If it does not hold, registrations are applied by a pipeline job instead.

## Verification

IDN-02, IDN-03 and IDN-06 pass. Measure how long services run after the SPIRE server is stopped.

## Sources

Read on 2026-12-24.

- [SPIFFE: concepts](https://spiffe.io/docs/latest/spiffe-about/spiffe-concepts/)
- [SPIRE: nested topology](https://spiffe.io/docs/latest/architecture/nested/readme/) and [scaling](https://spiffe.io/docs/latest/planning/scaling_spire/)
- [SPIRE server: configuration and lifetimes](https://github.com/spiffe/spire/blob/main/doc/spire_server.md)
- [SPIRE Controller Manager: README](https://github.com/spiffe/spire-controller-manager#readme)
