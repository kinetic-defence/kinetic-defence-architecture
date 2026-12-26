---
type: architecture
scope: Architecture
subject: "arc42 section 9: how decisions are recorded, and where"
artifact: arc42-09-architecture-decisions
status: draft
owner: "@atterdag"
concepts: [arc42, adr]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 9. Architecture decisions

Part of the [arc42 documentation](README.md).

**You learn here:** which decisions exist, which are only proposed or were rejected, and which depend on each other.

Each important decision has an **architecture decision record** (ADR): a short note with the problem, the options, the choice and its consequences. It lets a newcomer ask "why?" years later and get an answer.

## 9.1 Records

| ADR | Decision | Status |
| :-- | :-- | :-- |
| [0001](../adr/0001-seven-layers-named-kinetic.md) | Defence in depth is organised as seven layers named KINETIC | Accepted |
| [0002](../adr/0002-nautobot-is-the-network-source-of-truth.md) | Nautobot is the source of truth for the network and L4 firewall intent, and Git for all other policy | Accepted |
| [0003](../adr/0003-cilium-owns-l4-envoy-owns-l7.md) | Cilium owns L3/L4 policy and Envoy owns L7 policy | Superseded |
| [0004](../adr/0004-opentofu-and-no-consul.md) | OpenTofu replaces Terraform, and Consul is left out | Accepted |
| [0005](../adr/0005-ci-pipeline-not-awx.md) | The CI pipeline runs deployments, not AWX | Accepted |
| [0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md) | Reuse open-source projects and write mainly glue code | Accepted |
| [0007](../adr/0007-write-our-own-code-only-in-rust.md) | Write our own code only in Rust | Accepted |
| [0008](../adr/0008-document-the-architecture-with-arc42-c4-and-adr-tools.md) | Document the architecture with arc42, C4 and adr-tools | Accepted |
| [0009](../adr/0009-build-virtual-machine-hosts-from-immutable-kairos-images.md) | Build virtual machine hosts from immutable Kairos images | Accepted |
| [0010](../adr/0010-send-outbound-traffic-through-envoy.md) | Send outbound traffic through Envoy as a separate outbound proxy | Accepted |
| [0011](../adr/0011-deploy-to-clusters-with-flux.md) | Deploy to clusters with Flux | Accepted |
| [0012](../adr/0012-host-git-pipeline-and-registry-with-forgejo.md) | Host Git, the pipeline and the registry with Forgejo | Accepted |
| [0013](../adr/0013-run-envoy-without-a-service-mesh-first.md) | Run Envoy without a service mesh first | Rejected |
| [0014](../adr/0014-one-spiffe-trust-domain-per-environment.md) | Use one SPIFFE trust domain per environment, with short lifetimes | Accepted |
| [0015](../adr/0015-five-zones-with-default-deny-between-them.md) | Divide the environment into five zones, with default deny between them | Accepted |
| [0016](../adr/0016-fail-closed-fail-static-or-fail-loud.md) | Decide for each kind of component how it fails | Accepted |
| [0017](../adr/0017-use-cilium-service-mesh-between-services.md) | Use Cilium Service Mesh between services | Accepted |
| [0018](../adr/0018-collect-telemetry-with-the-opentelemetry-collector.md) | Collect telemetry with the OpenTelemetry Collector | Accepted |
| [0019](../adr/0019-store-metrics-and-logs-with-victoriametrics-and-victorialogs.md) | Store metrics and logs with VictoriaMetrics and VictoriaLogs | Accepted |
| [0020](../adr/0020-allow-gitlab-in-place-of-forgejo.md) | Allow GitLab in place of Forgejo | Accepted |
| [0021](../adr/0021-leave-kogito-out-until-a-response-needs-a-workflow-engine.md) | Leave Kogito out until a response needs a workflow engine | Accepted |
| [0022](../adr/0022-test-every-layer-continuously-in-three-ways.md) | Test every layer continuously, in three ways | Accepted |
| [0023](../adr/0023-start-from-a-temporary-seed-and-rebuild-from-it.md) | Start from a temporary seed, and rebuild from it | Accepted |
| [0024](../adr/0024-put-envoy-on-the-telemetry-road.md) | Put Envoy on the telemetry road, and give the gateway its certificate at creation | Accepted |
| [0025](../adr/0025-let-kyverno-check-every-image-that-upgrades-a-cluster-node.md) | Let Kyverno check every image that upgrades a cluster node | Accepted |
| [0026](../adr/0026-confine-programs-with-selinux-or-apparmor.md) | Confine programs with SELinux or AppArmor, as the host's distribution does | Accepted |
| [0027](../adr/0027-show-telemetry-with-perses-and-alert-with-vmalert.md) | Show telemetry with Perses, and raise alerts with vmalert and Alertmanager | Accepted |
| [0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md) | Guard the zone borders with OPNsense, and look for known attacks there with Suricata | Accepted |

### How they depend on each other

An arrow means "makes sense only with". All of these are accepted. The superseded 0003 and the rejected 0013 are left out. If a decision changes, look at what points to it.

```mermaid
flowchart BT
    A17["0017<br/>Cilium Service Mesh"] --> A1["0001<br/>Seven layers"]
    A2["0002<br/>Nautobot and Git"] --> A1
    A15["0015<br/>Five zones"] --> A1
    A16["0016<br/>How parts fail"] --> A1
    A7["0007<br/>Rust"] --> A6["0006<br/>Reuse first"]
    A4["0004<br/>OpenTofu"] --> A6
    A10["0010<br/>Outbound proxy"] --> A17
    A10 --> A15
    A10 --> A14
    A17 --> A14["0014<br/>Trust domains"]
    A17 --> A16
    A5["0005<br/>Pipeline, not AWX"] --> A2
    A12["0012<br/>Forgejo"] --> A5
    A11["0011<br/>Flux"] --> A12
    A9["0009<br/>Kairos hosts"] --> A11
    A14 --> A11
    A8["0008<br/>arc42, C4, ADRs"]
    A18["0018<br/>OpenTelemetry Collector"] --> A16
    A18 --> A15
    A19["0019<br/>VictoriaMetrics, VictoriaLogs"] --> A18
    A20["0020<br/>GitLab as alternative"] --> A12
    A21["0021<br/>Kogito not yet"] --> A6
    A22["0022<br/>Three kinds of test"] --> A15
    A22 --> A14
    A22 --> A16
    A22 --> A18
    A23["0023<br/>Temporary seed"] --> A9
    A23 --> A12
    A23 --> A14
    A24["0024<br/>Envoy for telemetry"] --> A18
    A24 --> A15
    A24 --> A23
    A25["0025<br/>Kyverno checks<br/>host images"] --> A9
    A25 --> A16
    A26["0026<br/>SELinux or AppArmor"] --> A9
    A26 --> A18
    A27["0027<br/>Perses, vmalert,<br/>Alertmanager, ntfy"] --> A19
    A27 --> A15
    A28["0028<br/>OPNsense, Suricata"] --> A15
    A28 --> A2
    A28 --> A16
    A28 --> A24
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A1,A2,A4,A5,A6,A7,A8,A9,A10,A11,A12,A14,A15,A16,A17,A18,A19,A20,A21,A22,A23,A24,A25,A26,A27,A28 h
```

None is left to decide. 0028 answers the question of 0002 about firewall platforms. 0027 changes one point of 0019: who shows, and who warns. The [runway](07-runway.md#decisions-that-the-runway-waits-for) lists other choices that it still waits for. 0017 takes the place of both 0003 and 0013.

0002, 0009, 0012, 0017 to 0020 and 0022 to 0028 were accepted with tests still open. Each record names them under Verification.

## 9.2 What a status means

| Status | Meaning |
| :-- | :-- |
| Proposed | Open for review. Not binding |
| Accepted | Decided by the maintainer. Documents and code follow it |
| Rejected | Decided against by the maintainer. Kept, so that the reason is not lost |
| Superseded | Replaced by a later record, which it names |

An accepted record is not rewritten. A new record replaces it.

## 9.3 Working with adr-tools

The records use the format of [adr-tools](https://github.com/npryce/adr-tools), and `.adr-dir` points it at `adr/`.

```bash
adr new "Title of the decision"
```

The [template](../adr/templates/template.md) starts a record as Proposed. Add the new record to the table in 9.1; the `notes` check fails until you do. When a record supersedes an earlier one, `adr new -s NUMBER "Title"` links the two, and you change the earlier status by hand.

Keep other Markdown files out of `adr/`: Structurizr's ADR import fails on any file without a number.
