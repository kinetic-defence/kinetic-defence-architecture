---
type: architecture
scope: Architecture
subject: "arc42 section 8: concepts that apply to every layer"
artifact: arc42-08-crosscutting-concepts
status: draft
owner: "@atterdag"
concepts: [arc42, security, rust]
tags: [architecture, kinetic, arc42]
sources:
  - "[Trivy: GHSA-69fq-xp46-6x23](https://github.com/aquasecurity/trivy/security/advisories/GHSA-69fq-xp46-6x23)"
date: 2026-12-24
---

# 8. Crosscutting concepts

Part of the [arc42 documentation](README.md).

These concepts apply to more than one layer.

| Concept | Where |
| :-- | :-- |
| Threats, and which layer answers each | [Threat model](08-threat-model.md) |
| One source of truth for each item | [Ownership table](../layers/intent.md#ownership) |
| Policy as reviewed code | [ADR-0005](../adr/0005-ci-pipeline-not-awx.md) |
| Rust for our own code | [ADR-0007](../adr/0007-write-our-own-code-only-in-rust.md) |

## Checks for Rust code

Every repository with Rust code runs these checks on each pull request. The set is modelled on [Linux Hello's workflows](https://github.com/LinuxHello/linux-hello/tree/main/.github/workflows).

| Check | What it refuses |
| :-- | :-- |
| `fmt` | Code that `cargo fmt` would change |
| `clippy` | Any Clippy warning |
| `test` | A failing test |
| `cargo-deny` | A dependency with a licence, source or advisory that `deny.toml` does not allow |
| `cargo-audit` | A dependency with a known advisory in the RustSec database |
| `rustdoc` | Documentation that does not build without warnings |
| `dependency-review` | A pull request that adds a vulnerable dependency |
| `quality-gate` | Any of the first six not passing |

Three more follow when there is something to check: fuzzing for code that parses untrusted input, mutation testing for code that decides access, and signed releases with a software bill of materials.

Workflows use only GitHub's own actions, pinned to a full commit SHA. Rust comes from the runner's `rustup`, and `cargo-deny` and `cargo-audit` are built from crates.io at a fixed version. This keeps third-party actions out of the pipeline, which is what the Trivy incident of March 2026 abused.
