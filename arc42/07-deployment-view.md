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

A **zone** is an area with its own border. Things are in the same zone when they share a purpose, an exposure and an owner. [ADR-0015](../adr/0015-five-zones-with-default-deny-between-them.md) sets five.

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

    subgraph 165 ["Edge zone"]
      style 165 fill:#ffffff,stroke:#444444,color:#162436

      166["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
      style 166 fill:#1d4ed8,stroke:#143697,color:#ffffff
      167["<div style='font-weight: bold'>Outbound proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Lets each workload reach its<br />own named destinations only.</div>"]
      style 167 fill:#1d4ed8,stroke:#143697,color:#ffffff
      168["<div style='font-weight: bold'>Private access</div><div style='font-size: 70%; margin-top: 0px'>[Container: NetBird]</div><div style='font-size: 80%; margin-top:10px'>The only path to management<br />interfaces.</div>"]
      style 168 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    subgraph 169 ["Application zone"]
      style 169 fill:#ffffff,stroke:#444444,color:#162436

      subgraph 170 ["Every node"]
        style 170 fill:#ffffff,stroke:#444444,color:#162436

        171["<div style='font-weight: bold'>Cluster network</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Default deny at L3/L4, and<br />encryption between nodes.</div>"]
        style 171 fill:#1d4ed8,stroke:#143697,color:#ffffff
        172["<div style='font-weight: bold'>Service mesh</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, Envoy]</div><div style='font-size: 80%; margin-top:10px'>Checks calls inside a<br />cluster, once on every node.</div>"]
        style 172 fill:#1d4ed8,stroke:#143697,color:#ffffff
        174["<div style='font-weight: bold'>Runtime enforcement</div><div style='font-size: 70%; margin-top: 0px'>[Container: Tetragon, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Watches and blocks processes,<br />files and connections.</div>"]
        style 174 fill:#1d4ed8,stroke:#143697,color:#ffffff
        175["<div style='font-weight: bold'>SPIRE agent</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Proves node and workload, and<br />delivers identities locally.</div>"]
        style 175 fill:#1d4ed8,stroke:#143697,color:#ffffff
        178["<div style='font-weight: bold'>Flow observer</div><div style='font-size: 70%; margin-top: 0px'>[Container: Hubble]</div><div style='font-size: 80%; margin-top:10px'>Records flows between<br />workloads.</div>"]
        style 178 fill:#1d4ed8,stroke:#143697,color:#ffffff
        180["<div style='font-weight: bold'>Telemetry collector</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTelemetry Collector]</div><div style='font-size: 80%; margin-top:10px'>Reads logs and metrics on<br />every node, removes secrets<br />and sends the rest on.</div>"]
        style 180 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 187 ["Cluster services"]
        style 187 fill:#ffffff,stroke:#444444,color:#162436

        188["<div style='font-weight: bold'>Admission control</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kyverno]</div><div style='font-size: 80%; margin-top:10px'>Refuses unsigned images and<br />unsafe settings.</div>"]
        style 188 fill:#1d4ed8,stroke:#143697,color:#ffffff
        189["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 189 fill:#1d4ed8,stroke:#143697,color:#ffffff
        197["<div style='font-weight: bold'>SPIRE cluster server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE, Controller Manager]</div><div style='font-size: 80%; margin-top:10px'>Issues short-lived identities<br />in its own cluster.</div>"]
        style 197 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 200 ["Application pod"]
        style 200 fill:#ffffff,stroke:#444444,color:#162436

        201["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
        style 201 fill:#475569,stroke:#313b49,color:#ffffff
        207["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS, tokens and<br />decisions, where a call<br />crosses a cluster border.</div>"]
        style 207 fill:#1d4ed8,stroke:#143697,color:#ffffff
        215["<div style='font-weight: bold'>Policy engine</div><div style='font-size: 70%; margin-top: 0px'>[Container: Open Policy Agent]</div><div style='font-size: 80%; margin-top:10px'>Decides requests that depend<br />on users or data.</div>"]
        style 215 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    171-. "<div>Hands calls with HTTP rules<br />to</div><div style='font-size: 70%'>[eBPF]</div>" .->172
    166-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->175
    167-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->175
    178-. "<div>Reads flows from</div><div style='font-size: 70%'>[gRPC]</div>" .->171
    174-. "<div>Writes events for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->180
    178-. "<div>Writes flows for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->180
    175-. "<div>Attests to and gets<br />identities from</div><div style='font-size: 70%'>[gRPC]</div>" .->197
    171-. "<div>Limits connections of</div><div style='font-size: 70%'>[eBPF]</div>" .->201
    201-. "<div>Call services in the same<br />cluster through</div><div style='font-size: 70%'>[HTTP]</div>" .->172
    172-. "<div>Passes allowed calls to</div><div style='font-size: 70%'>[HTTP]</div>" .->201
    174-. "<div>Watches and blocks processes<br />in</div><div style='font-size: 70%'>[eBPF]</div>" .->201
    188-. "<div>Admits or refuses</div><div style='font-size: 70%'>[Admission webhook]</div>" .->201
    166-. "<div>Forwards accepted requests to</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->207
    207-. "<div>Sends outbound calls through</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->167
    207-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->175
    207-. "<div>Writes refused calls for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->180
    207-. "<div>Passes allowed requests to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->201
    215-. "<div>Writes decisions for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->180
    207-. "<div>Asks for a decision from</div><div style='font-size: 70%'>[gRPC, ext_authz]</div>" .->215

  end
```

<!-- /c4:DeploymentWorkloads -->

- **On every node** (a machine in a cluster) run the agents that enforce and observe. No program can avoid them by moving to another machine.
- **Once per cluster** run the services that decide what may start, and that issue identities. The edge and platform clusters have the same base.
- **In each pod** (the smallest unit that Kubernetes starts) the application has its own Envoy and OPA only where it needs them: for calls that cross a cluster border, and for decisions about users. Calls inside the cluster go through Cilium's proxy, one on every node ([ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md)).
- Every node starts from an immutable Kairos image ([ADR-0009](../adr/0009-build-virtual-machine-hosts-from-immutable-kairos-images.md)).

### Zones that govern and watch

<!-- c4:DeploymentManagement -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Deployment View: KINETIC - Reference"]
    style diagram fill:#ffffff,stroke:#ffffff

    subgraph 219 ["Platform zone"]
      style 219 fill:#ffffff,stroke:#444444,color:#162436

      220["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
      style 220 fill:#1d4ed8,stroke:#143697,color:#ffffff
      224["<div style='font-weight: bold'>Network access control</div><div style='font-size: 70%; margin-top: 0px'>[Container: FreeRADIUS]</div><div style='font-size: 80%; margin-top:10px'>Admits wired and wireless<br />clients.</div>"]
      style 224 fill:#1d4ed8,stroke:#143697,color:#ffffff
      226["<div style='font-weight: bold'>SPIRE root server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Holds the root of trust and<br />certifies one server per<br />cluster.</div>"]
      style 226 fill:#1d4ed8,stroke:#143697,color:#ffffff
      228["<div style='font-weight: bold'>Secrets store</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Holds secrets that an<br />identity cannot replace, and<br />signs images.</div>"]
      style 228 fill:#1d4ed8,stroke:#143697,color:#ffffff
      229[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
      style 229 fill:#162436,stroke:#0f1925,color:#ffffff
      232["<div style='font-weight: bold'>Intent exporter</div><div style='font-size: 70%; margin-top: 0px'>[Container: Rust, not written yet]</div><div style='font-size: 80%; margin-top:10px'>Turns saved network intent<br />into a reviewable, fixed<br />version.</div>"]
      style 232 fill:#0f766e,stroke:#0a524d,color:#ffffff
      235[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not, and<br />records approvals.</div>")]
      style 235 fill:#162436,stroke:#0f1925,color:#ffffff
      238["<div style='font-weight: bold'>Artefact registry</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo packages]</div><div style='font-size: 80%; margin-top:10px'>Holds signed images and<br />policy bundles.</div>"]
      style 238 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    subgraph 240 ["Deployment zone"]
      style 240 fill:#ffffff,stroke:#444444,color:#162436

      subgraph 241 ["Test hosts"]
        style 241 fill:#ffffff,stroke:#444444,color:#162436

        242["<div style='font-weight: bold'>Build and test runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Check proposed changes and<br />build artefacts. Cannot<br />deploy.</div>"]
        style 242 fill:#1d4ed8,stroke:#143697,color:#ffffff
        245["<div style='font-weight: bold'>Build checks</div><div style='font-size: 70%; margin-top: 0px'>[Container: Gitleaks, Trivy, cosign]</div><div style='font-size: 80%; margin-top:10px'>Find secrets and<br />vulnerabilities, and request<br />signatures.</div>"]
        style 245 fill:#1d4ed8,stroke:#143697,color:#ffffff
        248["<div style='font-weight: bold'>Network validation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Batfish]</div><div style='font-size: 80%; margin-top:10px'>Checks reachability and<br />shadowed rules before<br />deployment.</div>"]
        style 248 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 250 ["Deploy hosts"]
        style 250 fill:#ffffff,stroke:#444444,color:#162436

        251["<div style='font-weight: bold'>Deploy runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Apply approved versions to<br />devices and clouds. Run no<br />unreviewed code.</div>"]
        style 251 fill:#1d4ed8,stroke:#143697,color:#ffffff
        254["<div style='font-weight: bold'>Host and device deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Ansible]</div><div style='font-size: 80%; margin-top:10px'>Applies configuration to<br />devices, and to hosts without<br />Kairos.</div>"]
        style 254 fill:#1d4ed8,stroke:#143697,color:#ffffff
        256["<div style='font-weight: bold'>Cloud deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTofu]</div><div style='font-size: 80%; margin-top:10px'>Applies cloud networks,<br />security groups and virtual<br />machines.</div>"]
        style 256 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    subgraph 258 ["Telemetry zone"]
      style 258 fill:#ffffff,stroke:#444444,color:#162436

      259["<div style='font-weight: bold'>Network sensor</div><div style='font-size: 70%; margin-top: 0px'>[Container: Zeek]</div><div style='font-size: 80%; margin-top:10px'>Records metadata at zone<br />boundaries.</div>"]
      style 259 fill:#1d4ed8,stroke:#143697,color:#ffffff
      260["<div style='font-weight: bold'>Telemetry gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTelemetry Collector]</div><div style='font-size: 80%; margin-top:10px'>Receives from listed senders<br />only, and passes on to the<br />stores.</div>"]
      style 260 fill:#1d4ed8,stroke:#143697,color:#ffffff
      263["<div style='font-weight: bold'>Metrics store</div><div style='font-size: 70%; margin-top: 0px'>[Container: VictoriaMetrics]</div><div style='font-size: 80%; margin-top:10px'>Keeps numbers over time.</div>"]
      style 263 fill:#1d4ed8,stroke:#143697,color:#ffffff
      265["<div style='font-weight: bold'>Log store</div><div style='font-size: 70%; margin-top: 0px'>[Container: VictoriaLogs]</div><div style='font-size: 80%; margin-top:10px'>Keeps every event, and lets<br />no sender or reader delete<br />one.</div>"]
      style 265 fill:#1d4ed8,stroke:#143697,color:#ffffff
      267["<div style='font-weight: bold'>Dashboards and alerts</div><div style='font-size: 70%; margin-top: 0px'>[Container: Grafana]</div><div style='font-size: 80%; margin-top:10px'>Reads both stores, draws<br />dashboards and raises alerts.</div>"]
      style 267 fill:#1d4ed8,stroke:#143697,color:#ffffff
      270["<div style='font-weight: bold'>Event correlation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Wazuh]</div><div style='font-size: 80%; margin-top:10px'>Joins security events into<br />one story, where needed.</div>"]
      style 270 fill:#1d4ed8,stroke:#143697,color:#ffffff
      272["<div style='font-weight: bold'>Alert delivery</div><div style='font-size: 70%; margin-top: 0px'>[Container: Mattermost]</div><div style='font-size: 80%; margin-top:10px'>Brings alerts to people.</div>"]
      style 272 fill:#1d4ed8,stroke:#143697,color:#ffffff
      275["<div style='font-weight: bold'>Backup store</div><div style='font-size: 70%; margin-top: 0px'>[Container: restic, append-only]</div><div style='font-size: 80%; margin-top:10px'>Accepts new copies, and lets<br />no sender delete old ones.</div>"]
      style 275 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    229-. "<div>Reads device credentials at<br />run time from</div><div style='font-size: 70%'>[HTTPS]</div>" .->228
    229-. "<div>Notifies, when intent changes</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->232
    232-. "<div>Opens a pull request in</div><div style='font-size: 70%'>[HTTPS]</div>" .->235
    235-. "<div>Hands proposed changes to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->242
    242-. "<div>Stores signed artefacts in</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->238
    245-. "<div>Asks for signatures from</div><div style='font-size: 70%'>[HTTPS]</div>" .->228
    242-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->245
    242-. "<div>Tests rendered configuration<br />with</div><div style='font-size: 70%'>[API]</div>" .->248
    251-. "<div>Gets short-lived credentials<br />from</div><div style='font-size: 70%'>[HTTPS]</div>" .->228
    235-. "<div>Hands approved versions to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->251
    251-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->254
    251-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->256
    259-. "<div>Writes metadata for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->260
    260-. "<div>Writes metrics to</div><div style='font-size: 70%'>[OTLP, HTTPS]</div>" .->263
    260-. "<div>Writes logs and events to</div><div style='font-size: 70%'>[OTLP, HTTPS]</div>" .->265
    267-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->263
    267-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->265
    260-. "<div>Hands security events to</div><div style='font-size: 70%'>[JSON, local file]</div>" .->270
    267-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->272
    270-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->272
    228-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->275
    229-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->275
    235-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->275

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
| **Application** | Outbound calls | | Policy, images, certificates, secrets, keys that check user tokens | | Logs, metrics | | |
| **Platform** | Listed downloads | | | | Logs, backups | Drift checks, read only | |
| **Deployment** | Listed downloads | | Jobs, credentials, artefacts, certificates | | Logs | Deploy runners only | |
| **Telemetry** | Alert messages out | | | | | | |
| **Devices, clouds** | | | Client admission (RADIUS) | | Logs, mirrored traffic | | |

Three things to notice:

1. The column "Application" has one entry. Nothing else opens a connection to where most software runs.
2. The column "Deployment" is empty. Runners ask for work, and nobody can call them.
3. The row "Telemetry" has one entry. A stolen log server cannot attack the rest. This also means that it cannot fetch a certificate: [ADR-0024](../adr/0024-put-envoy-on-the-telemetry-road.md) proposes how it gets one.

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

| Phase | Work | Runway | Done when |
| :-- | :-- | :-- | :-- |
| 0. Prepare | Test the doubtful joints. Start the platform from a temporary seed ([ADR-0023](../adr/0023-start-from-a-temporary-seed-and-rebuild-from-it.md), proposed): Kairos hosts, Cilium with encryption, Flux. Then Forgejo (or GitLab, see [ADR-0020](../adr/0020-allow-gitlab-in-place-of-forgejo.md)), OpenBao for signatures, and the first backups | EN1 to EN3 | KRN-01, KRN-06 to KRN-08, INT-07, INT-08, INT-13, NET-07, IDN-05 and TEL-04 pass |
| 1. Close and count | Keycloak and NetBird as the only way to management. Move code to Forgejo and remove secrets from it. Install Nautobot; load sites, prefixes and devices. Golden Config | EN4, EN7 | EDG-01, EDG-02, NET-04, INT-02, INT-05 and INT-06 pass |
| 2. See | SPIRE. OpenTelemetry Collector, VictoriaMetrics, VictoriaLogs and Grafana for central logs and alerts. Hubble, Zeek and Tetragon in observe mode, and the first known techniques with Atomic Red Team | EN5, EN6, EN8 | IDN-02 to IDN-04, IDN-06, TEL-02, TEL-03, TEL-05 to TEL-09 and KRN-05 pass |
| 3. Prove identity | Mutual TLS across cluster borders, user tokens, then OPA where needed | EN9 | IDN-01 and CTL-01 to CTL-05 pass for the chosen services |
| 4. Enforce | WAF blocking, default deny between zones and workloads, outbound proxy, admission checks, Tetragon blocking. Chaos Mesh in the test environment | EN10, EN12 | EDG-03 to EDG-05, NET-01 to NET-03, NET-06, KRN-02 to KRN-04, KRN-09, TEL-01, INT-09 and INT-10 pass |
| 5. Automate | Firewall Models, the intent exporter, Batfish | EN11 | INT-01, INT-03, INT-04 and NET-05 pass |

INT-11 and INT-12 pass before the first run of an autonomous attacker.

The [architectural runway](07-runway.md) splits the phases into twelve enablers, each with four questions that must be answered with "yes". Two actions need no phase: take consoles off the internet, and require a phishing-resistant sign-in for administrators. **Do them now, with what is already there.**

Why does "see" come before "enforce"? A rule that is written without knowing the real traffic stops something that is needed, and people learn to switch controls off.

- Observe at least one full business cycle, including month-end jobs, before enforcing.
- Enforce one namespace or zone at a time, with a tested way back.
- No dates or effort are given, because the target environment is not chosen.

### Add only when needed

| Component | Add it when |
| :-- | :-- |
| OPA | Decisions depend on users or data |
| Batfish | Several supported firewalls or routers are in use |
| Zeek | Someone will act on what it finds |
| Wazuh | Grafana alerts do not cover the correlation needed |
| ARTEX and Strix, in a closed range | INT-10 passes, and INT-11 and INT-12 were shown before the first run ([ADR-0022](../adr/0022-test-every-layer-continuously-in-three-ways.md)) |
| VictoriaTraces | Applications send traces, and someone uses them |
| Kogito, or another workflow engine | At least three response procedures are practised, and one failed on a missed step or deadline ([ADR-0021](../adr/0021-leave-kogito-out-until-a-response-needs-a-workflow-engine.md)) |
| FreeRADIUS | Offices with wired or wireless clients are in scope |

## 7.6 Where the tests run

The design is tested by attacking it ([why, and how](08-concepts-explained.md#testing-the-layers)). Three environments keep that away from real users. Each is built from the same Git repository, and has its own zones and its own root of trust.

```mermaid
flowchart LR
    G["Git<br/>one description"] --> P["<b>Production</b><br/>real data<br/><br/>Harmless checks only"]
    G --> T["<b>Test</b><br/>no real data<br/><br/>Known techniques,<br/>parts removed"]
    G --> R["<b>Closed range</b><br/>invented data<br/><br/>Autonomous attacker,<br/>and its language model"]
    P ~~~ T ~~~ R
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class G d
    class P,T k
    class R n
```

| | Production | Test | Closed range |
| :-- | :-- | :-- | :-- |
| Lifetime | Permanent | Permanent | Attack host destroyed after each run |
| Attack tools | None | Atomic Red Team, Chaos Mesh | ARTEX, Strix |
| Way to other environments | None | None | None |
| Way to the internet | Listed names | Listed names | None. A hosted language model is one listed name, and needs an approval |
| Who judges | Telemetry | Telemetry | Telemetry, with planted markers |

A **planted marker** is a harmless file or record with a unique text. If the attacker read it, the log store shows it. If the log store shows nothing, the attacker's claim does not count.

The **stop switch** of the range is its network: a person cuts it and stops the hosts, without asking the tool.
