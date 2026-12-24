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

**You learn here:** the ideas that belong to no single layer, and where each is explained.

```mermaid
flowchart TB
    subgraph S8["Section 8"]
        A["The ideas,<br/>explained"]
        B["Threat model"]
        D["How the<br/>parts connect"]
        C["Checks for<br/>our own code"]
    end
    A -- "what the words mean" --> L["The seven<br/>layer documents"]
    B -- "what they must resist" --> L
    D -- "what joins them" --> L
    C -- "how we keep our part clean" --> X["The intent exporter,<br/>and xtask"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A,B,C,D k
    class L,X n
```

| Concept | Where |
| :-- | :-- |
| Zero trust, workload identity, mutual TLS, eBPF and the other ideas, from the beginning | [The ideas, explained](08-concepts-explained.md) |
| Threats, and which layer answers each | [Threat model](08-threat-model.md) |
| Which product talks to which, and how sure we are | [How the parts connect](08-integration.md) |
| One source of truth for each item | [Ownership table](../layers/intent.md#ownership) |
| Policy as reviewed code | [Explanation](08-concepts-explained.md#policy-as-code-and-gitops), [ADR-0005](../adr/0005-ci-pipeline-not-awx.md), [ADR-0011](../adr/0011-deploy-to-clusters-with-flux.md) |
| How each part fails | [Section 6.8](06-runtime-view.md#68-when-a-part-stops), [ADR-0016](../adr/0016-fail-closed-fail-static-or-fail-loud.md) |
| Tests that each layer holds, and the next one after it | [Explanation](08-concepts-explained.md#testing-the-layers), [threat model](08-threat-model.md#how-each-row-is-tested), [ADR-0022](../adr/0022-test-every-layer-continuously-in-three-ways.md) |
| Rust for our own code | [ADR-0007](../adr/0007-write-our-own-code-only-in-rust.md) |

## Checks for Rust code

Our own code can have flaws too, and it connects important systems. Every repository with Rust code therefore runs these checks on each pull request. The set is modelled on [Linux Hello's workflows](https://github.com/LinuxHello/linux-hello/tree/main/.github/workflows).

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
