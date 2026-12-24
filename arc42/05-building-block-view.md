---
type: architecture
scope: Architecture
subject: "arc42 section 5: the components of KINETIC, grouped by layer"
artifact: arc42-05-building-block-view
status: draft
owner: "@atterdag"
concepts: [arc42, c4, components]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 5. Building block view

Part of the [arc42 documentation](README.md).

This section shows the parts of KINETIC. The [layer documents](../layers/README.md) hold the detail: projects, requirements, failures and limits.

## 5.1 All components

Each group is one layer, and each box is one component with the project that fills it. A grey box has no project yet, or is outside KINETIC.

<!-- c4:Containers -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:#ffffff

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    1["<div style='font-weight: bold'>User</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Uses the protected<br />applications.</div>"]
    style 1 fill:#1f3a5f,stroke:#152842,color:#ffffff
    2["<div style='font-weight: bold'>Engineer</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Proposes changes to policy<br />and network intent.</div>"]
    style 2 fill:#1f3a5f,stroke:#152842,color:#ffffff
    3["<div style='font-weight: bold'>Approver</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Reviews and approves changes.<br />Not the person who proposed<br />them.</div>"]
    style 3 fill:#1f3a5f,stroke:#152842,color:#ffffff
    4["<div style='font-weight: bold'>Security analyst</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Receives alerts and leads the<br />response.</div>"]
    style 4 fill:#1f3a5f,stroke:#152842,color:#ffffff
    5["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
    style 5 fill:#6b7280,stroke:#4a4f59,color:#ffffff
    6["<div style='font-weight: bold'>Firewalls and network devices</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Enforce the zone rules that<br />KINETIC deploys.</div>"]
    style 6 fill:#6b7280,stroke:#4a4f59,color:#ffffff
    7["<div style='font-weight: bold'>Cloud platforms</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Networks, security groups and<br />accounts that KINETIC<br />provisions.</div>"]
    style 7 fill:#6b7280,stroke:#4a4f59,color:#ffffff
    8["<div style='font-weight: bold'>External services</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Named destinations that<br />workloads may reach.</div>"]
    style 8 fill:#6b7280,stroke:#4a4f59,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#204160,color:#204160

      subgraph group1 ["1. Edge"]
        style group1 fill:#ffffff,stroke:#cccccc,color:#cccccc,stroke-dasharray:5

        10["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
        style 10 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        11["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
        style 11 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        12["<div style='font-weight: bold'>Private access</div><div style='font-size: 70%; margin-top: 0px'>[Container: NetBird]</div><div style='font-size: 80%; margin-top:10px'>The only path to management<br />interfaces.</div>"]
        style 12 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        13["<div style='font-weight: bold'>Outbound proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Product not chosen]</div><div style='font-size: 80%; margin-top:10px'>Allows named destinations<br />only.</div>"]
        style 13 fill:#8a94a3,stroke:#606772,color:#ffffff
        14["<div style='font-weight: bold'>Network access control</div><div style='font-size: 70%; margin-top: 0px'>[Container: FreeRADIUS]</div><div style='font-size: 80%; margin-top:10px'>Admits wired and wireless<br />clients.</div>"]
        style 14 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
      end

      subgraph group2 ["2. Identity"]
        style group2 fill:#ffffff,stroke:#cccccc,color:#cccccc,stroke-dasharray:5

        15["<div style='font-weight: bold'>SPIRE server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Holds registrations and<br />issues workload identities.</div>"]
        style 15 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        16["<div style='font-weight: bold'>SPIRE agent</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Proves node and workload, and<br />delivers identities locally.</div>"]
        style 16 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        17["<div style='font-weight: bold'>Secrets store</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Holds secrets that a workload<br />identity cannot replace.</div>"]
        style 17 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
      end

      subgraph group3 ["3. Control"]
        style group3 fill:#ffffff,stroke:#cccccc,color:#cccccc,stroke-dasharray:5

        18["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS and service<br />allowlist beside each<br />workload.</div>"]
        style 18 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        19["<div style='font-weight: bold'>Policy engine</div><div style='font-size: 70%; margin-top: 0px'>[Container: Open Policy Agent]</div><div style='font-size: 80%; margin-top:10px'>Decides requests that depend<br />on users or data.</div>"]
        style 19 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
      end

      subgraph group4 ["4. Network"]
        style group4 fill:#ffffff,stroke:#cccccc,color:#cccccc,stroke-dasharray:5

        20["<div style='font-weight: bold'>Cluster network</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Default deny at L3/L4, and<br />encryption between nodes.</div>"]
        style 20 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
      end

      subgraph group5 ["5. Kernel"]
        style group5 fill:#ffffff,stroke:#cccccc,color:#cccccc,stroke-dasharray:5

        21["<div style='font-weight: bold'>Build checks</div><div style='font-size: 70%; margin-top: 0px'>[Container: Gitleaks, Trivy, cosign]</div><div style='font-size: 80%; margin-top:10px'>Find secrets and<br />vulnerabilities, and sign<br />images.</div>"]
        style 21 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        22["<div style='font-weight: bold'>Admission control</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kyverno]</div><div style='font-size: 80%; margin-top:10px'>Refuses unsigned images and<br />unsafe settings.</div>"]
        style 22 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        23["<div style='font-weight: bold'>Runtime enforcement</div><div style='font-size: 70%; margin-top: 0px'>[Container: Tetragon, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Watches and blocks processes,<br />files and connections.</div>"]
        style 23 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        24["<div style='font-weight: bold'>Host image</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kairos]</div><div style='font-size: 80%; margin-top:10px'>Immutable operating system of<br />virtual machines and cluster<br />nodes. Replaced, not changed.</div>"]
        style 24 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
      end

      subgraph group6 ["6. Telemetry"]
        style group6 fill:#ffffff,stroke:#cccccc,color:#cccccc,stroke-dasharray:5

        25["<div style='font-weight: bold'>Network sensor</div><div style='font-size: 70%; margin-top: 0px'>[Container: Zeek]</div><div style='font-size: 80%; margin-top:10px'>Records metadata at zone<br />boundaries.</div>"]
        style 25 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        26["<div style='font-weight: bold'>Flow observer</div><div style='font-size: 70%; margin-top: 0px'>[Container: Hubble]</div><div style='font-size: 80%; margin-top:10px'>Records flows between<br />workloads.</div>"]
        style 26 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        27["<div style='font-weight: bold'>Metrics and dashboards</div><div style='font-size: 70%; margin-top: 0px'>[Container: Prometheus, Grafana]</div><div style='font-size: 80%; margin-top:10px'>Stores metrics, draws<br />dashboards and raises alerts.</div>"]
        style 27 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        28["<div style='font-weight: bold'>Event correlation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Wazuh]</div><div style='font-size: 80%; margin-top:10px'>Correlates logs and events<br />from all layers.</div>"]
        style 28 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        29["<div style='font-weight: bold'>Alert delivery</div><div style='font-size: 70%; margin-top: 0px'>[Container: Mattermost]</div><div style='font-size: 80%; margin-top:10px'>Brings alerts to people.</div>"]
        style 29 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        30["<div style='font-weight: bold'>Backup</div><div style='font-size: 70%; margin-top: 0px'>[Container: restic]</div><div style='font-size: 80%; margin-top:10px'>Keeps copies that production<br />credentials cannot delete.</div>"]
        style 30 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
      end

      subgraph group7 ["7. Intent"]
        style group7 fill:#ffffff,stroke:#cccccc,color:#cccccc,stroke-dasharray:5

        31[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
        style 31 fill:#1f3a5f,stroke:#152842,color:#ffffff
        32[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Git]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not.</div>")]
        style 32 fill:#1f3a5f,stroke:#152842,color:#ffffff
        33["<div style='font-weight: bold'>CI pipeline</div><div style='font-size: 70%; margin-top: 0px'>[Container: CI runners]</div><div style='font-size: 80%; margin-top:10px'>Renders, tests and deploys<br />approved changes.</div>"]
        style 33 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        34["<div style='font-weight: bold'>Network validation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Batfish]</div><div style='font-size: 80%; margin-top:10px'>Checks reachability and<br />shadowed rules before<br />deployment.</div>"]
        style 34 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        35["<div style='font-weight: bold'>Host and device deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Ansible]</div><div style='font-size: 80%; margin-top:10px'>Applies configuration to<br />devices, and to hosts without<br />Kairos.</div>"]
        style 35 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        36["<div style='font-weight: bold'>Cloud deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTofu]</div><div style='font-size: 80%; margin-top:10px'>Applies cloud networks,<br />security groups and virtual<br />machines.</div>"]
        style 36 fill:#3d7ab5,stroke:#2a557e,color:#ffffff
        37["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: GitOps controller, product not chosen]</div><div style='font-size: 80%; margin-top:10px'>Applies cluster policy from<br />Git.</div>"]
        style 37 fill:#8a94a3,stroke:#606772,color:#ffffff
      end

    end

    29-. "<div>Notifies</div><div style='font-size: 70%'>[HTTPS]</div>" .->4
    5-. "<div>Reach named destinations<br />through</div><div style='font-size: 70%'>[HTTPS]</div>" .->13
    25-. "<div>Receives mirrored traffic<br />from</div><div style='font-size: 70%'>[Port mirror]</div>" .->6
    10-. "<div>Validates sign-ins with</div><div style='font-size: 70%'>[OIDC]</div>" .->11
    10-. "<div>Forwards accepted requests to</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->18
    18-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->16
    16-. "<div>Attests to and gets<br />identities from</div><div style='font-size: 70%'>[gRPC]</div>" .->15
    18-. "<div>Asks for a decision from</div><div style='font-size: 70%'>[gRPC, ext_authz]</div>" .->19
    23-. "<div>Watches and blocks processes<br />in</div><div style='font-size: 70%'>[eBPF]</div>" .->5
    20-. "<div>Limits connections of</div><div style='font-size: 70%'>[eBPF]</div>" .->5
    22-. "<div>Admits or refuses</div><div style='font-size: 70%'>[Admission webhook]</div>" .->5
    18-. "<div>Passes allowed requests to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->5
    24-. "<div>Runs</div><div style='font-size: 70%'>[Linux]</div>" .->5
    13-. "<div>Forwards allowed traffic to</div><div style='font-size: 70%'>[HTTPS]</div>" .->8
    14-. "<div>Admits clients on</div><div style='font-size: 70%'>[RADIUS]</div>" .->6
    12-. "<div>Gives administrators access<br />to</div><div style='font-size: 70%'>[WireGuard]</div>" .->31
    12-. "<div>Verifies administrators with</div><div style='font-size: 70%'>[OIDC]</div>" .->11
    31-. "<div>Starts, when intent changes</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->33
    32-. "<div>Starts, on a merge request</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->33
    33-. "<div>Reads approved intent from</div><div style='font-size: 70%'>[REST or GraphQL]</div>" .->31
    33-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->21
    33-. "<div>Tests rendered configuration<br />with</div><div style='font-size: 70%'>[API]</div>" .->34
    33-. "<div>Gets short-lived credentials<br />from</div><div style='font-size: 70%'>[HTTPS]</div>" .->17
    31-. "<div>Reads device credentials at<br />run time from</div><div style='font-size: 70%'>[HTTPS]</div>" .->17
    33-. "<div>Applies registrations to</div><div style='font-size: 70%'>[gRPC]</div>" .->15
    33-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->35
    33-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->36
    33-. "<div>Builds and signs</div><div style='font-size: 70%'>[OCI image]</div>" .->24
    36-. "<div>Creates virtual machines from</div><div style='font-size: 70%'>[Cloud or hypervisor API]</div>" .->24
    37-. "<div>Upgrades cluster nodes to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->24
    35-. "<div>Configures</div><div style='font-size: 70%'>[SSH, NETCONF]</div>" .->6
    31-. "<div>Compares intended with actual<br />configuration of</div><div style='font-size: 70%'>[SSH, NETCONF]</div>" .->6
    36-. "<div>Provisions</div><div style='font-size: 70%'>[Cloud APIs]</div>" .->7
    37-. "<div>Reads policy from</div><div style='font-size: 70%'>[HTTPS]</div>" .->32
    37-. "<div>Applies network policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->20
    37-. "<div>Applies runtime policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->23
    37-. "<div>Applies admission policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->22
    37-. "<div>Applies WAF rules to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->10
    37-. "<div>Applies request policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->19
    26-. "<div>Reads flows from</div><div style='font-size: 70%'>[gRPC]</div>" .->20
    26-. "<div>Sends flows to</div><div style='font-size: 70%'>[JSON]</div>" .->28
    25-. "<div>Sends metadata to</div><div style='font-size: 70%'>[JSON]</div>" .->28
    23-. "<div>Sends events to</div><div style='font-size: 70%'>[JSON]</div>" .->28
    10-. "<div>Sends WAF events to</div><div style='font-size: 70%'>[JSON]</div>" .->28
    11-. "<div>Sends sign-in events to</div><div style='font-size: 70%'>[JSON]</div>" .->28
    19-. "<div>Sends decisions to</div><div style='font-size: 70%'>[JSON]</div>" .->28
    27-. "<div>Collects metrics from</div><div style='font-size: 70%'>[HTTP]</div>" .->23
    27-. "<div>Collects metrics from</div><div style='font-size: 70%'>[HTTP]</div>" .->20
    27-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->29
    28-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->29
    30-. "<div>Backs up</div><div style='font-size: 70%'>[Database dump]</div>" .->31
    30-. "<div>Backs up</div><div style='font-size: 70%'>[Snapshot]</div>" .->17
    30-. "<div>Backs up</div><div style='font-size: 70%'>[Repository copy]</div>" .->32
    1-. "<div>Uses applications through</div><div style='font-size: 70%'>[HTTPS]</div>" .->10
    2-. "<div>Connects through</div><div style='font-size: 70%'>[WireGuard]</div>" .->12
    2-. "<div>Changes network intent in</div><div style='font-size: 70%'>[HTTPS]</div>" .->31
    2-. "<div>Changes policy in</div><div style='font-size: 70%'>[Git, HTTPS]</div>" .->32
    3-. "<div>Approves deployments in</div><div style='font-size: 70%'>[HTTPS]</div>" .->33

  end
```

<!-- /c4:Containers -->

## 5.2 The layers

| Layer | Blocks, detects or governs | Detail |
| :-- | :-- | :-- |
| 1. Edge | Blocks | [Edge](../layers/edge.md) |
| 2. Identity | Blocks | [Identity](../layers/identity.md) |
| 3. Control | Blocks | [Control](../layers/control.md) |
| 4. Network | Blocks | [Network](../layers/network.md) |
| 5. Kernel | Blocks | [Kernel](../layers/kernel.md) |
| 6. Telemetry | Detects, and makes recovery possible | [Telemetry](../layers/telemetry.md) |
| 7. Intent | Governs the other six | [Intent](../layers/intent.md) |

## 5.3 Our own code

**Gap.** No glue code is designed or written. [Section 4.3](04-solution-strategy.md#43-reuse-and-connect-with-rust) lists candidates. The only code today is `xtask`, which checks this repository.
