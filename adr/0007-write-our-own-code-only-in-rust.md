# 7. Write our own code only in Rust

Date: 2026-12-24

## Status

Proposed

## Context

Glue code runs with credentials for several layers, so a memory error or an unhandled case in it can undo the independence of those layers. One language also means one set of checks. The maintainer stated on 2026-12-24 that the project's code is written only in Rust.

The reused projects bring languages of their own: Rego for OPA, HCL for OpenTofu, YAML for Kubernetes policy, Python for Nautobot apps. "Only Rust" therefore needs a boundary.

## Decision

**All code that this project writes is in Rust. Policy and configuration use the language that the reused project requires.**

1. **Code** is anything we write that runs as a program, a service, a plug-in or a check, including tools in this repository. It is Rust.
2. **Policy and configuration** is what a project reads to do its own work: Rego, HCL, YAML playbooks, Kubernetes manifests, WAF rules, workflow files, `workspace.dsl`. It keeps its own language, and gets the tests of ADR-0005.
3. When a project can only be extended in another language, use what it ships, or connect to its API from Rust. Do not write the extension.
4. An exception needs its own ADR.
5. Workflow files call tools directly. Logic beyond a few commands moves into Rust.
6. `unsafe` code is forbidden by default. Every Rust repository runs the checks in [section 8](../arc42/08-crosscutting-concepts.md#checks-for-rust-code).

### Where this limits the chosen projects

| Project | Its own language | Effect, and how we treat it |
| :-- | :-- | :-- |
| Nautobot | Apps and Jobs are Python | **The largest limit.** We write no app, Job or SSoT adapter. Released apps are used as they are, and our code uses the REST or GraphQL API from outside |
| Batfish | The documented client, Pybatfish, is Python | **Open.** Test a Rust client against the Batfish service before ADR-0002 is accepted. If that fails, decide on an exception |
| Ansible | Modules may be in any language. Playbooks are YAML with Jinja templates | A module of ours is a Rust binary. No filter or inventory plug-ins, which are Python |
| Keycloak | Its server extensions (SPI) are Java | Configuration only |
| Zeek | Detections use Zeek's script language | Use released scripts. Our own detection reads Zeek's JSON logs from Rust |
| OPA | Rego | Policy, so allowed |
| OpenTofu | HCL. Providers are usually written in Go | HCL is configuration, so allowed. We write no provider |
| Envoy | Extensions through dynamic modules have a Rust SDK | Fits |

None of these removes a project from the list today. Batfish is the one that could be.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Rust for code, native languages for policy | One toolchain for our code, memory safety, and projects used as intended | Some extension points are closed to us |
| Rust for everything, policy included | One language | Would replace OPA, OpenTofu and Ansible, against ADR-0006 |
| The best-suited language for each project | All extension points open | Several toolchains, dependency sets and review skills |

## Consequences

**Easier:** Reviewing, scanning and building our own code. Shipping glue as one static binary.

**Harder:** Extending Nautobot, Keycloak and Zeek. Finding client libraries: some APIs have an official client only in Go or Python.

## Verification

The `notes` check fails when the repository contains a script or source file in another language.

## Sources

- [Nautobot: developing apps](https://docs.nautobot.com/projects/core/en/stable/development/apps/)
- [Nautobot: Jobs developer guide](https://docs.nautobot.com/projects/core/en/stable/development/jobs/)
- [Batfish: README, on Pybatfish](https://github.com/batfish/batfish#readme)
- [Ansible: module architecture, binary modules](https://docs.ansible.com/ansible/latest/dev_guide/developing_program_flow_modules.html)
- [Envoy: dynamic modules](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/advanced/dynamic_modules)
- [Keycloak: server developer guide](https://www.keycloak.org/docs/latest/server_development/index.html)
- [Zeek: scripting](https://docs.zeek.org/en/master/scripting/index.html)
- The entries for OpenTofu providers and Ansible plug-ins are general knowledge, not checked for this record.
