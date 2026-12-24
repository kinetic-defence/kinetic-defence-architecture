---
type: architecture
scope: Architecture
subject: "arc42 section 7: where the components run, and the order in which they are built"
artifact: arc42-07-deployment-view
status: draft
owner: "@atterdag"
concepts: [arc42, deployment, roadmap]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 7. Deployment view

Part of the [arc42 documentation](README.md).

**You learn here:** where the parts run, which connections are allowed between them, and in which order to build.

This is a **reference environment**: an example that shows the rules. It is not a real one. **Gap:** sizes, cost and performance are unknown until something is built.

## 7.1 Five zones

A **zone** is an area with its own border. Things are in the same zone when they share a purpose, an exposure and an owner. [ADR-0015](../adr/0015-five-zones-with-default-deny-between-them.md) proposes five.

![The five zones and the main flows between them](../assets/diagrams/zones.svg)

Look at the direction of the arrows. The Platform zone holds the most valuable things, and pushes no change into the others: they come and fetch. An attacker in the Application zone finds no way *into* Platform except the few services that must answer there.

## 7.2 What runs where

### Zones that carry user traffic

<!-- c4:DeploymentWorkloads -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Deployment View: KINETIC - Reference"]
    style diagram fill:#ffffff,stroke:#ffffff

    subgraph 145 ["Edge zone"]
      style 145 fill:#ffffff,stroke:#444444,color:#162436

      146["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
      style 146 fill:#1d4ed8,stroke:#143697,color:#ffffff
      147["<div style='font-weight: bold'>Outbound proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Lets each workload reach its<br />own named destinations only.</div>"]
      style 147 fill:#1d4ed8,stroke:#143697,color:#ffffff
      148["<div style='font-weight: bold'>Private access</div><div style='font-size: 70%; margin-top: 0px'>[Container: NetBird]</div><div style='font-size: 80%; margin-top:10px'>The only path to management<br />interfaces.</div>"]
      style 148 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    subgraph 149 ["Application zone"]
      style 149 fill:#ffffff,stroke:#444444,color:#162436

      subgraph 150 ["Every node"]
        style 150 fill:#ffffff,stroke:#444444,color:#162436

        151["<div style='font-weight: bold'>Cluster network</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Default deny at L3/L4, and<br />encryption between nodes.</div>"]
        style 151 fill:#1d4ed8,stroke:#143697,color:#ffffff
        152["<div style='font-weight: bold'>Runtime enforcement</div><div style='font-size: 70%; margin-top: 0px'>[Container: Tetragon, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Watches and blocks processes,<br />files and connections.</div>"]
        style 152 fill:#1d4ed8,stroke:#143697,color:#ffffff
        153["<div style='font-weight: bold'>SPIRE agent</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Proves node and workload, and<br />delivers identities locally.</div>"]
        style 153 fill:#1d4ed8,stroke:#143697,color:#ffffff
        156["<div style='font-weight: bold'>Flow observer</div><div style='font-size: 70%; margin-top: 0px'>[Container: Hubble]</div><div style='font-size: 80%; margin-top:10px'>Records flows between<br />workloads.</div>"]
        style 156 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 158 ["Cluster services"]
        style 158 fill:#ffffff,stroke:#444444,color:#162436

        159["<div style='font-weight: bold'>Admission control</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kyverno]</div><div style='font-size: 80%; margin-top:10px'>Refuses unsigned images and<br />unsafe settings.</div>"]
        style 159 fill:#1d4ed8,stroke:#143697,color:#ffffff
        160["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 160 fill:#1d4ed8,stroke:#143697,color:#ffffff
        166["<div style='font-weight: bold'>SPIRE cluster server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE, Controller Manager]</div><div style='font-size: 80%; margin-top:10px'>Issues short-lived identities<br />in its own cluster.</div>"]
        style 166 fill:#1d4ed8,stroke:#143697,color:#ffffff
        169["<div style='font-weight: bold'>Metrics collector</div><div style='font-size: 70%; margin-top: 0px'>[Container: Prometheus, agent mode]</div><div style='font-size: 80%; margin-top:10px'>Collects metrics in each<br />cluster and sends them on.</div>"]
        style 169 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 172 ["Application pod"]
        style 172 fill:#ffffff,stroke:#444444,color:#162436

        173["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
        style 173 fill:#475569,stroke:#313b49,color:#ffffff
        177["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS and service<br />allowlist beside each<br />workload.</div>"]
        style 177 fill:#1d4ed8,stroke:#143697,color:#ffffff
        184["<div style='font-weight: bold'>Policy engine</div><div style='font-size: 70%; margin-top: 0px'>[Container: Open Policy Agent]</div><div style='font-size: 80%; margin-top:10px'>Decides requests that depend<br />on users or data.</div>"]
        style 184 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    146-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->153
    147-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->153
    156-. "<div>Reads flows from</div><div style='font-size: 70%'>[gRPC]</div>" .->151
    153-. "<div>Attests to and gets<br />identities from</div><div style='font-size: 70%'>[gRPC]</div>" .->166
    151-. "<div>Limits connections of</div><div style='font-size: 70%'>[eBPF]</div>" .->173
    152-. "<div>Watches and blocks processes<br />in</div><div style='font-size: 70%'>[eBPF]</div>" .->173
    159-. "<div>Admits or refuses</div><div style='font-size: 70%'>[Admission webhook]</div>" .->173
    146-. "<div>Forwards accepted requests to</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->177
    177-. "<div>Sends outbound calls through</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->147
    177-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->153
    177-. "<div>Passes allowed requests to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->173
    177-. "<div>Asks for a decision from</div><div style='font-size: 70%'>[gRPC, ext_authz]</div>" .->184

  end
```

<!-- /c4:DeploymentWorkloads -->

- **On every node** (a machine in a cluster) run the agents that enforce and observe. No program can avoid them by moving to another machine.
- **Once per cluster** run the services that decide what may start, and that issue identities. The edge and platform clusters have the same base.
- **In each pod** (the smallest unit that Kubernetes starts) the application has its own proxy and, where needed, its own OPA.
- Every node starts from an immutable Kairos image, if [ADR-0009](../adr/0009-build-virtual-machine-hosts-from-immutable-kairos-images.md) is accepted.

### Zones that govern and watch

<!-- c4:DeploymentManagement -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Deployment View: KINETIC - Reference"]
    style diagram fill:#ffffff,stroke:#ffffff

    subgraph 187 ["Platform zone"]
      style 187 fill:#ffffff,stroke:#444444,color:#162436

      188["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
      style 188 fill:#1d4ed8,stroke:#143697,color:#ffffff
      191["<div style='font-weight: bold'>Network access control</div><div style='font-size: 70%; margin-top: 0px'>[Container: FreeRADIUS]</div><div style='font-size: 80%; margin-top:10px'>Admits wired and wireless<br />clients.</div>"]
      style 191 fill:#1d4ed8,stroke:#143697,color:#ffffff
      192["<div style='font-weight: bold'>SPIRE root server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Holds the root of trust and<br />certifies one server per<br />cluster.</div>"]
      style 192 fill:#1d4ed8,stroke:#143697,color:#ffffff
      194["<div style='font-weight: bold'>Secrets store</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Holds secrets that an<br />identity cannot replace, and<br />signs images.</div>"]
      style 194 fill:#1d4ed8,stroke:#143697,color:#ffffff
      195[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
      style 195 fill:#162436,stroke:#0f1925,color:#ffffff
      198["<div style='font-weight: bold'>Intent exporter</div><div style='font-size: 70%; margin-top: 0px'>[Container: Rust, not written yet]</div><div style='font-size: 80%; margin-top:10px'>Turns saved network intent<br />into a reviewable, fixed<br />version.</div>"]
      style 198 fill:#0f766e,stroke:#0a524d,color:#ffffff
      201[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not, and<br />records approvals.</div>")]
      style 201 fill:#162436,stroke:#0f1925,color:#ffffff
      204["<div style='font-weight: bold'>Artefact registry</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo packages]</div><div style='font-size: 80%; margin-top:10px'>Holds signed images and<br />policy bundles.</div>"]
      style 204 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    subgraph 206 ["Deployment zone"]
      style 206 fill:#ffffff,stroke:#444444,color:#162436

      subgraph 207 ["Test hosts"]
        style 207 fill:#ffffff,stroke:#444444,color:#162436

        208["<div style='font-weight: bold'>Build and test runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Check proposed changes and<br />build artefacts. Cannot<br />deploy.</div>"]
        style 208 fill:#1d4ed8,stroke:#143697,color:#ffffff
        211["<div style='font-weight: bold'>Build checks</div><div style='font-size: 70%; margin-top: 0px'>[Container: Gitleaks, Trivy, cosign]</div><div style='font-size: 80%; margin-top:10px'>Find secrets and<br />vulnerabilities, and request<br />signatures.</div>"]
        style 211 fill:#1d4ed8,stroke:#143697,color:#ffffff
        214["<div style='font-weight: bold'>Network validation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Batfish]</div><div style='font-size: 80%; margin-top:10px'>Checks reachability and<br />shadowed rules before<br />deployment.</div>"]
        style 214 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 216 ["Deploy hosts"]
        style 216 fill:#ffffff,stroke:#444444,color:#162436

        217["<div style='font-weight: bold'>Deploy runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Apply approved versions to<br />devices and clouds. Run no<br />unreviewed code.</div>"]
        style 217 fill:#1d4ed8,stroke:#143697,color:#ffffff
        220["<div style='font-weight: bold'>Host and device deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Ansible]</div><div style='font-size: 80%; margin-top:10px'>Applies configuration to<br />devices, and to hosts without<br />Kairos.</div>"]
        style 220 fill:#1d4ed8,stroke:#143697,color:#ffffff
        222["<div style='font-weight: bold'>Cloud deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTofu]</div><div style='font-size: 80%; margin-top:10px'>Applies cloud networks,<br />security groups and virtual<br />machines.</div>"]
        style 222 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    subgraph 224 ["Telemetry zone"]
      style 224 fill:#ffffff,stroke:#444444,color:#162436

      225["<div style='font-weight: bold'>Network sensor</div><div style='font-size: 70%; margin-top: 0px'>[Container: Zeek]</div><div style='font-size: 80%; margin-top:10px'>Records metadata at zone<br />boundaries.</div>"]
      style 225 fill:#1d4ed8,stroke:#143697,color:#ffffff
      226["<div style='font-weight: bold'>Event correlation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Wazuh]</div><div style='font-size: 80%; margin-top:10px'>Stores and correlates logs<br />and events from all layers.</div>"]
      style 226 fill:#1d4ed8,stroke:#143697,color:#ffffff
      236["<div style='font-weight: bold'>Metrics and dashboards</div><div style='font-size: 70%; margin-top: 0px'>[Container: Prometheus, Grafana]</div><div style='font-size: 80%; margin-top:10px'>Stores metrics, draws<br />dashboards and raises alerts.</div>"]
      style 236 fill:#1d4ed8,stroke:#143697,color:#ffffff
      238["<div style='font-weight: bold'>Alert delivery</div><div style='font-size: 70%; margin-top: 0px'>[Container: Mattermost]</div><div style='font-size: 80%; margin-top:10px'>Brings alerts to people.</div>"]
      style 238 fill:#1d4ed8,stroke:#143697,color:#ffffff
      241["<div style='font-weight: bold'>Backup store</div><div style='font-size: 70%; margin-top: 0px'>[Container: restic, append-only]</div><div style='font-size: 80%; margin-top:10px'>Accepts new copies, and lets<br />no sender delete old ones.</div>"]
      style 241 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    195-. "<div>Reads device credentials at<br />run time from</div><div style='font-size: 70%'>[HTTPS]</div>" .->194
    195-. "<div>Notifies, when intent changes</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->198
    198-. "<div>Opens a pull request in</div><div style='font-size: 70%'>[HTTPS]</div>" .->201
    201-. "<div>Hands proposed changes to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->208
    208-. "<div>Stores signed artefacts in</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->204
    211-. "<div>Asks for signatures from</div><div style='font-size: 70%'>[HTTPS]</div>" .->194
    208-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->211
    208-. "<div>Tests rendered configuration<br />with</div><div style='font-size: 70%'>[API]</div>" .->214
    217-. "<div>Gets short-lived credentials<br />from</div><div style='font-size: 70%'>[HTTPS]</div>" .->194
    201-. "<div>Hands approved versions to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->217
    217-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->220
    217-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->222
    191-. "<div>Sends admission decisions to</div><div style='font-size: 70%'>[JSON]</div>" .->226
    225-. "<div>Sends metadata to</div><div style='font-size: 70%'>[JSON]</div>" .->226
    226-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->238
    236-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->238
    194-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->241
    195-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->241
    201-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->241

  end
```

<!-- /c4:DeploymentManagement -->

Test hosts are replaced after each job, because they run code that nobody has approved yet. Deploy hosts run approved versions only.

## 7.3 Who may talk to whom

Find the zone that *starts* the connection on the left, and the zone that receives it at the top. **An empty cell means refused.** Each entry becomes firewall rules with an owner and a reason.

| From ↓ to → | Edge | Application | Platform | Deployment | Telemetry | Devices, clouds | Internet |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| **Internet** | Web requests, WireGuard | | | | | | |
| **Edge** | | Accepted requests | Sign-in, administrators, policy, certificates | | Logs, analysts | | Outbound proxy only, to listed names |
| **Application** | Outbound calls | | Policy, images, certificates | | Logs, metrics | | |
| **Platform** | Listed downloads | | | | Logs, backups | Drift checks, read only | |
| **Deployment** | Listed downloads | | Jobs, credentials, artefacts | | Logs | Deploy runners only | |
| **Telemetry** | Alert messages out | | | | | | |
| **Devices, clouds** | | | Client admission (RADIUS) | | Logs, mirrored traffic | | |

Three things to notice:

1. The column "Application" has one entry. Nothing else opens a connection to where most software runs.
2. The column "Deployment" is empty. Runners ask for work, and nobody can call them.
3. The row "Telemetry" has one entry. A stolen log server cannot attack the rest.

An administrator who needs a management page goes through private access in the Edge zone, and signs in. There is no shortcut from an office network.

## 7.4 Smaller environments

| Size | Suggestion | What you give up |
| :-- | :-- | :-- |
| One team, few services | One cluster with a separate set of nodes for each zone. Telemetry stays outside it | One cluster administrator can cross every border |
| Several teams | The reference environment | – |
| Several sites or clouds | One Application zone per site, and one shared Platform zone | Sites depend on the connection for changes, not for enforcement |

The suggestions are our own assessment.

## 7.5 Build order

Do not build everything at once. Each phase is useful alone, and prepares the next.

![What each build phase adds](../assets/diagrams/build-phases.svg)

| Phase | Work | Done when |
| :-- | :-- | :-- |
| 1. Close and count | Take consoles off the internet, require passkeys, move code to Forgejo and remove secrets from it. Install Nautobot; load sites, prefixes and devices | EDG-01, EDG-02, KRN-01, INT-02 and INT-08 pass |
| 2. See | Kairos images for new hosts, so that later agents land on the final kernel. Flux. Hubble, Zeek and Tetragon in observe mode. Central logs, alerts, backups, Golden Config | TEL-02 to TEL-05, INT-05, INT-07, KRN-05, KRN-07 and KRN-08 pass |
| 3. Prove identity | SPIRE, OpenBao and mutual TLS, then OPA where needed | IDN-01 to IDN-06 and CTL-01 to CTL-05 pass for the chosen services |
| 4. Enforce | WAF blocking, default deny between zones and workloads, outbound proxy, admission checks, Tetragon blocking | EDG-03 to EDG-05, NET-01 to NET-04, NET-06, KRN-02 to KRN-04, KRN-06, KRN-09, TEL-01 and INT-09 pass |
| 5. Automate | Firewall Models, the intent exporter, Batfish | INT-01, INT-03, INT-04, INT-06 and NET-05 pass |

Why does "see" come before "enforce"? A rule that is written without knowing the real traffic stops something that is needed, and people learn to switch controls off.

- Observe at least one full business cycle, including month-end jobs, before enforcing.
- Enforce one namespace or zone at a time, with a tested way back.
- No dates or effort are given, because the target environment is not chosen.

### Add only when needed

| Component | Add it when |
| :-- | :-- |
| Service mesh | The trigger in [ADR-0013](../adr/0013-run-envoy-without-a-service-mesh-first.md) is met |
| OPA | Decisions depend on users or data |
| Batfish | Several supported firewalls or routers are in use |
| Zeek | Someone will act on what it finds |
| Wazuh | Grafana alerts do not cover the correlation needed |
| FreeRADIUS | Offices with wired or wireless clients are in scope |
