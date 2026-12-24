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

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
| <a href="https://spiffe.io/"><img src="../assets/logos/spire.svg" alt="SPIRE logo" height="32"></a> | [SPIRE](https://spiffe.io/) | Proves which workload is running and issues it a short-lived SPIFFE identity | Apache-2.0 | Initial |
| <a href="https://openbao.org/"><img src="../assets/logos/openbao.svg" alt="OpenBao logo" height="32"></a> | [OpenBao](https://openbao.org/) | Holds the secrets that a workload identity cannot replace | MPL-2.0 | To confirm |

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

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| SPIRE server is down | Issued identities work until they expire. Lifetime must exceed the accepted repair time |
| SPIRE agent is down | Envoy keeps its current certificates until they expire |
| OpenBao is sealed or down | Running services keep what they hold. New starts may fail |

## Limits

- SPIRE proves what a workload is, not that it is uncompromised.
- The SPIRE server and OpenBao are roots of trust. Losing either affects every layer.

## Open questions

- What is the trust domain name?
- Which node attestation suits each platform?
- One trust domain, or several with federation?
