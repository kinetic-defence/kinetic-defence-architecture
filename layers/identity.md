---
type: note
scope: Architecture
subject: "KINETIC layer 2, Identity: workload identity and secrets"
artifact: layer
status: proposed
owner: "@atterdag"
concepts: [defence-in-depth, identity]
tags: [architecture, kinetic]
sources: []
date: 2026-12-24
---

# I — Identity

**Layer 2: Workload identity and secrets.** Which service is this, provably?

## Purpose

Give each workload a short-lived, provable identity, so that no static key or address grants access.

**New to this?** [The idea explained](../arc42/08-concepts-explained.md#workload-identity). **In the design:** [the parts of this layer, drawn](../arc42/05-building-block-view.md#identity).

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
| <a href="https://spiffe.io/"><img src="../assets/logos/spire.svg" alt="SPIRE logo" height="32"></a> | [SPIRE](https://spiffe.io/) | Proves which workload is running and issues it a short-lived SPIFFE identity. One root server, and one server in each cluster ([ADR-0014](../adr/0014-one-spiffe-trust-domain-per-environment.md)) | Apache-2.0 | Initial |
| <a href="https://openbao.org/"><img src="../assets/logos/openbao.svg" alt="OpenBao logo" height="32"></a> | [OpenBao](https://openbao.org/) | Holds the secrets that a workload identity cannot replace, gives runners short-lived credentials, and signs images without showing the key | MPL-2.0 | Added |

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| IDN-01 | Service-to-service calls use SVIDs, not static keys | List the static credentials that remain, with owner and end date |
| IDN-02 | An SVID expires within a set, short time | Read the lifetime of an issued certificate |
| IDN-03 | Registrations are code in Git | Compare the server's entries with the repository |
| IDN-04 | A workload can read only its own secrets | Try to read another workload's path |
| IDN-05 | The signing key is backed up and its restore is tested | Restore in an isolated environment |
| IDN-06 | An identity from one environment is refused in another | Call a production service with a test identity |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| SPIRE root server is down | Each cluster server continues until its own certificate expires, at most 24 hours |
| SPIRE cluster server is down | Issued identities work until they expire, at most 4 hours. Repair must be faster |
| SPIRE agent is down | Envoy keeps its current certificates until they expire |
| OpenBao is sealed or down | Running services keep what they hold. New starts may fail. Each restart seals it, and by default people must unseal it |

## Limits

- SPIRE proves what a workload is, not that it is uncompromised.
- SPIRE Controller Manager, which applies registrations, is labelled pre-production by its own project.
- The SPIRE server and OpenBao are roots of trust. Losing either affects every layer.

## Open questions

- Are 4 and 24 hours the right lifetimes? They are starting points, and need a measurement.
- Where does the key live that lets OpenBao start without people? See [how the parts connect](../arc42/08-integration.md#5-a-restart-locks-openbao).
- Which virtual machine platforms offer a TPM for `tpm_devid`?
