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

This is a **reference environment**: an example that shows the rules. It is not a real one. **Gap:** sizes, cost and performance are unknown until the prototype has been measured.

## 7.1 Five zones

A **zone** is an area with its own border. Things are in the same zone when they share a purpose, an exposure and an owner. [ADR-0015](../adr/0015-five-zones-with-default-deny-between-them.md) sets five.

![The five zones and the main flows between them](../assets/diagrams/zones.svg)

Every border between two zones is a pair of OPNsense firewalls. Suricata runs on them and checks chosen traffic for known attacks ([ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md), proposed).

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

    subgraph 195 ["Edge zone"]
      style 195 fill:#ffffff,stroke:#444444,color:#162436

      196["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
      style 196 fill:#1d4ed8,stroke:#143697,color:#ffffff
      197["<div style='font-weight: bold'>Outbound proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Lets each workload reach its<br />own named destinations only.</div>"]
      style 197 fill:#1d4ed8,stroke:#143697,color:#ffffff
      198["<div style='font-weight: bold'>Private access</div><div style='font-size: 70%; margin-top: 0px'>[Container: NetBird]</div><div style='font-size: 80%; margin-top:10px'>The only path to management<br />interfaces.</div>"]
      style 198 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    subgraph 199 ["Zone borders"]
      style 199 fill:#ffffff,stroke:#444444,color:#162436

      200["<div style='font-weight: bold'>Zone firewall</div><div style='font-size: 70%; margin-top: 0px'>[Container: OPNsense]</div><div style='font-size: 80%; margin-top:10px'>Refuses every connection<br />between zones that is not<br />listed.</div>"]
      style 200 fill:#1d4ed8,stroke:#143697,color:#ffffff
      202["<div style='font-weight: bold'>Attack detection</div><div style='font-size: 70%; margin-top: 0px'>[Container: Suricata, on the firewall]</div><div style='font-size: 80%; margin-top:10px'>Compares chosen traffic at<br />the zone borders with known<br />attack patterns.</div>"]
      style 202 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    subgraph 204 ["Application zone"]
      style 204 fill:#ffffff,stroke:#444444,color:#162436

      subgraph 205 ["Every node"]
        style 205 fill:#ffffff,stroke:#444444,color:#162436

        206["<div style='font-weight: bold'>Cluster network</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Default deny at L3/L4, and<br />encryption between nodes.</div>"]
        style 206 fill:#1d4ed8,stroke:#143697,color:#ffffff
        207["<div style='font-weight: bold'>Service mesh</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, Envoy]</div><div style='font-size: 80%; margin-top:10px'>Checks calls inside a<br />cluster, once on every node.</div>"]
        style 207 fill:#1d4ed8,stroke:#143697,color:#ffffff
        209["<div style='font-weight: bold'>Runtime enforcement</div><div style='font-size: 70%; margin-top: 0px'>[Container: Tetragon, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Watches and blocks processes,<br />files and connections.</div>"]
        style 209 fill:#1d4ed8,stroke:#143697,color:#ffffff
        210["<div style='font-weight: bold'>SPIRE agent</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Proves node and workload, and<br />delivers identities locally.</div>"]
        style 210 fill:#1d4ed8,stroke:#143697,color:#ffffff
        213["<div style='font-weight: bold'>Flow observer</div><div style='font-size: 70%; margin-top: 0px'>[Container: Hubble]</div><div style='font-size: 80%; margin-top:10px'>Records flows between<br />workloads.</div>"]
        style 213 fill:#1d4ed8,stroke:#143697,color:#ffffff
        215["<div style='font-weight: bold'>Telemetry collector</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTelemetry Collector]</div><div style='font-size: 80%; margin-top:10px'>Reads logs and metrics on<br />every node, removes secrets<br />and sends the rest on.</div>"]
        style 215 fill:#1d4ed8,stroke:#143697,color:#ffffff
        222["<div style='font-weight: bold'>Telemetry sender</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Proves to the Telemetry zone<br />which node is calling.</div>"]
        style 222 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 225 ["Cluster services"]
        style 225 fill:#ffffff,stroke:#444444,color:#162436

        226["<div style='font-weight: bold'>Admission control</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kyverno]</div><div style='font-size: 80%; margin-top:10px'>Refuses unsigned images and<br />unsafe settings.</div>"]
        style 226 fill:#1d4ed8,stroke:#143697,color:#ffffff
        227["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 227 fill:#1d4ed8,stroke:#143697,color:#ffffff
        236["<div style='font-weight: bold'>SPIRE cluster server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE, Controller Manager]</div><div style='font-size: 80%; margin-top:10px'>Issues short-lived identities<br />in its own cluster.</div>"]
        style 236 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 239 ["Application pod"]
        style 239 fill:#ffffff,stroke:#444444,color:#162436

        240["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
        style 240 fill:#475569,stroke:#313b49,color:#ffffff
        246["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS, tokens and<br />decisions, where a call<br />crosses a cluster border.</div>"]
        style 246 fill:#1d4ed8,stroke:#143697,color:#ffffff
        254["<div style='font-weight: bold'>Policy engine</div><div style='font-size: 70%; margin-top: 0px'>[Container: Open Policy Agent]</div><div style='font-size: 80%; margin-top:10px'>Decides requests that depend<br />on users or data.</div>"]
        style 254 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    200-. "<div>Gets updates and attack<br />patterns through</div><div style='font-size: 70%'>[HTTPS]</div>" .->197
    200-. "<div>Sends chosen traffic through</div><div style='font-size: 70%'>[Divert socket, local]</div>" .->202
    206-. "<div>Hands calls with HTTP rules<br />to</div><div style='font-size: 70%'>[eBPF]</div>" .->207
    196-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->210
    197-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->210
    213-. "<div>Reads flows from</div><div style='font-size: 70%'>[gRPC]</div>" .->206
    209-. "<div>Writes events for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->215
    213-. "<div>Writes flows for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->215
    222-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->210
    210-. "<div>Attests to and gets<br />identities from</div><div style='font-size: 70%'>[gRPC]</div>" .->236
    206-. "<div>Limits connections of</div><div style='font-size: 70%'>[eBPF]</div>" .->240
    240-. "<div>Call services in the same<br />cluster through</div><div style='font-size: 70%'>[HTTP]</div>" .->207
    207-. "<div>Passes allowed calls to</div><div style='font-size: 70%'>[HTTP]</div>" .->240
    209-. "<div>Watches and blocks processes<br />in</div><div style='font-size: 70%'>[eBPF]</div>" .->240
    226-. "<div>Admits or refuses</div><div style='font-size: 70%'>[Admission webhook]</div>" .->240
    196-. "<div>Forwards accepted requests to</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->246
    246-. "<div>Sends outbound calls through</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->197
    246-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->210
    246-. "<div>Writes refused calls for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->215
    246-. "<div>Passes allowed requests to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->240
    254-. "<div>Writes decisions for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->215
    246-. "<div>Asks for a decision from</div><div style='font-size: 70%'>[gRPC, ext_authz]</div>" .->254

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

    subgraph 258 ["Platform zone"]
      style 258 fill:#ffffff,stroke:#444444,color:#162436

      259["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
      style 259 fill:#1d4ed8,stroke:#143697,color:#ffffff
      264["<div style='font-weight: bold'>Network access control</div><div style='font-size: 70%; margin-top: 0px'>[Container: FreeRADIUS]</div><div style='font-size: 80%; margin-top:10px'>Admits wired and wireless<br />clients.</div>"]
      style 264 fill:#1d4ed8,stroke:#143697,color:#ffffff
      266["<div style='font-weight: bold'>SPIRE root server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Holds the root of trust and<br />certifies one server per<br />cluster.</div>"]
      style 266 fill:#1d4ed8,stroke:#143697,color:#ffffff
      268["<div style='font-weight: bold'>Secrets store</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Holds secrets that an<br />identity cannot replace, and<br />signs images.</div>"]
      style 268 fill:#1d4ed8,stroke:#143697,color:#ffffff
      270[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
      style 270 fill:#162436,stroke:#0f1925,color:#ffffff
      273["<div style='font-weight: bold'>Intent exporter</div><div style='font-size: 70%; margin-top: 0px'>[Container: Rust, not written yet]</div><div style='font-size: 80%; margin-top:10px'>Turns saved network intent<br />into a reviewable, fixed<br />version.</div>"]
      style 273 fill:#0f766e,stroke:#0a524d,color:#ffffff
      276[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not, and<br />records approvals.</div>")]
      style 276 fill:#162436,stroke:#0f1925,color:#ffffff
      279["<div style='font-weight: bold'>Artefact registry</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo packages]</div><div style='font-size: 80%; margin-top:10px'>Holds signed images and<br />policy bundles.</div>"]
      style 279 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    subgraph 281 ["Deployment zone"]
      style 281 fill:#ffffff,stroke:#444444,color:#162436

      subgraph 282 ["Test hosts"]
        style 282 fill:#ffffff,stroke:#444444,color:#162436

        283["<div style='font-weight: bold'>Build and test runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Check proposed changes and<br />build artefacts. Cannot<br />deploy.</div>"]
        style 283 fill:#1d4ed8,stroke:#143697,color:#ffffff
        286["<div style='font-weight: bold'>Build checks</div><div style='font-size: 70%; margin-top: 0px'>[Container: Gitleaks, Trivy, cosign]</div><div style='font-size: 80%; margin-top:10px'>Find secrets and<br />vulnerabilities, and request<br />signatures.</div>"]
        style 286 fill:#1d4ed8,stroke:#143697,color:#ffffff
        289["<div style='font-weight: bold'>Network validation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Batfish]</div><div style='font-size: 80%; margin-top:10px'>Checks reachability and<br />shadowed rules before<br />deployment.</div>"]
        style 289 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph 291 ["Deploy hosts"]
        style 291 fill:#ffffff,stroke:#444444,color:#162436

        292["<div style='font-weight: bold'>Deploy runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Apply approved versions to<br />devices and clouds. Run no<br />unreviewed code.</div>"]
        style 292 fill:#1d4ed8,stroke:#143697,color:#ffffff
        295["<div style='font-weight: bold'>Host and device deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Ansible]</div><div style='font-size: 80%; margin-top:10px'>Applies configuration to<br />devices, and to hosts without<br />Kairos.</div>"]
        style 295 fill:#1d4ed8,stroke:#143697,color:#ffffff
        299["<div style='font-weight: bold'>Cloud deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTofu]</div><div style='font-size: 80%; margin-top:10px'>Applies cloud networks,<br />security groups and virtual<br />machines.</div>"]
        style 299 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    subgraph 301 ["Telemetry zone"]
      style 301 fill:#ffffff,stroke:#444444,color:#162436

      302["<div style='font-weight: bold'>Network sensor</div><div style='font-size: 70%; margin-top: 0px'>[Container: Zeek]</div><div style='font-size: 80%; margin-top:10px'>Records metadata at zone<br />boundaries.</div>"]
      style 302 fill:#1d4ed8,stroke:#143697,color:#ffffff
      303["<div style='font-weight: bold'>Telemetry entrance</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Accepts listed senders only,<br />and records refusals.</div>"]
      style 303 fill:#1d4ed8,stroke:#143697,color:#ffffff
      308["<div style='font-weight: bold'>Telemetry gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTelemetry Collector]</div><div style='font-size: 80%; margin-top:10px'>Receives accepted events, and<br />passes them on to the stores.</div>"]
      style 308 fill:#1d4ed8,stroke:#143697,color:#ffffff
      311["<div style='font-weight: bold'>Metrics store</div><div style='font-size: 70%; margin-top: 0px'>[Container: VictoriaMetrics]</div><div style='font-size: 80%; margin-top:10px'>Keeps numbers over time.</div>"]
      style 311 fill:#1d4ed8,stroke:#143697,color:#ffffff
      313["<div style='font-weight: bold'>Log store</div><div style='font-size: 70%; margin-top: 0px'>[Container: VictoriaLogs]</div><div style='font-size: 80%; margin-top:10px'>Keeps every event, and lets<br />no sender or reader delete<br />one.</div>"]
      style 313 fill:#1d4ed8,stroke:#143697,color:#ffffff
      315["<div style='font-weight: bold'>Alert rules</div><div style='font-size: 70%; margin-top: 0px'>[Container: vmalert]</div><div style='font-size: 80%; margin-top:10px'>Asks both stores the<br />questions in the alert rules,<br />and reports what is wrong.</div>"]
      style 315 fill:#1d4ed8,stroke:#143697,color:#ffffff
      318["<div style='font-weight: bold'>Alert routing</div><div style='font-size: 70%; margin-top: 0px'>[Container: Alertmanager]</div><div style='font-size: 80%; margin-top:10px'>Groups alerts, drops repeats<br />and chooses who is told.</div>"]
      style 318 fill:#1d4ed8,stroke:#143697,color:#ffffff
      320["<div style='font-weight: bold'>Dashboards</div><div style='font-size: 70%; margin-top: 0px'>[Container: Perses]</div><div style='font-size: 80%; margin-top:10px'>Reads both stores and draws<br />dashboards. Raises no alerts.</div>"]
      style 320 fill:#1d4ed8,stroke:#143697,color:#ffffff
      323["<div style='font-weight: bold'>Event correlation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Wazuh]</div><div style='font-size: 80%; margin-top:10px'>Joins security events into<br />one story, where needed.</div>"]
      style 323 fill:#1d4ed8,stroke:#143697,color:#ffffff
      325["<div style='font-weight: bold'>Alert push</div><div style='font-size: 70%; margin-top: 0px'>[Container: ntfy, own server]</div><div style='font-size: 80%; margin-top:10px'>Shows alerts on the phones of<br />people.</div>"]
      style 325 fill:#1d4ed8,stroke:#143697,color:#ffffff
      328["<div style='font-weight: bold'>Team messages</div><div style='font-size: 70%; margin-top: 0px'>[Container: Mattermost]</div><div style='font-size: 80%; margin-top:10px'>Brings correlated alerts and<br />approvals to people.</div>"]
      style 328 fill:#1d4ed8,stroke:#143697,color:#ffffff
      330["<div style='font-weight: bold'>Backup store</div><div style='font-size: 70%; margin-top: 0px'>[Container: restic, append-only]</div><div style='font-size: 80%; margin-top:10px'>Accepts new copies, and lets<br />no sender delete old ones.</div>"]
      style 330 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    270-. "<div>Reads device credentials at<br />run time from</div><div style='font-size: 70%'>[HTTPS]</div>" .->268
    270-. "<div>Notifies, when intent changes</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->273
    273-. "<div>Opens a pull request in</div><div style='font-size: 70%'>[HTTPS]</div>" .->276
    276-. "<div>Hands proposed changes to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->283
    283-. "<div>Stores signed artefacts in</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->279
    286-. "<div>Asks for signatures from</div><div style='font-size: 70%'>[HTTPS]</div>" .->268
    283-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->286
    283-. "<div>Tests rendered configuration<br />with</div><div style='font-size: 70%'>[API]</div>" .->289
    292-. "<div>Gets short-lived credentials<br />from</div><div style='font-size: 70%'>[HTTPS]</div>" .->268
    276-. "<div>Hands approved versions to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->292
    292-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->295
    292-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->299
    299-. "<div>Creates the machine and<br />places the certificate of</div><div style='font-size: 70%'>[Cloud or hypervisor API]</div>" .->303
    302-. "<div>Writes metadata for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->308
    303-. "<div>Passes accepted events to</div><div style='font-size: 70%'>[OTLP, local]</div>" .->308
    308-. "<div>Writes metrics to</div><div style='font-size: 70%'>[OTLP, HTTPS]</div>" .->311
    308-. "<div>Writes logs and events to</div><div style='font-size: 70%'>[OTLP, HTTPS]</div>" .->313
    315-. "<div>Queries, and keeps the state<br />of alerts in</div><div style='font-size: 70%'>[HTTPS]</div>" .->311
    315-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->313
    315-. "<div>Reports alerts to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->318
    320-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->311
    320-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->313
    308-. "<div>Hands security events to</div><div style='font-size: 70%'>[JSON, local file]</div>" .->323
    318-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->325
    323-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->328
    268-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->330
    270-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->330
    276-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->330

  end
```

<!-- /c4:DeploymentManagement -->

Test hosts are replaced after each job, because they run code that nobody has approved yet. Deploy hosts run approved versions only.

## 7.3 Who may talk to whom

Find the zone that *starts* the connection on the left, and the zone that receives it at the top. **An empty cell means refused.** Each entry becomes firewall rules with an owner and a reason.

| From ↓ to → | Edge | Application | Platform | Deployment | Telemetry | Devices, clouds | Internet |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| **Internet** | Web requests, WireGuard | | | | | | |
| **Edge** | | Accepted requests | Sign-in, administrators, policy, certificates | | Logs, analysts and their phones | | Outbound proxy only, to listed names |
| **Application** | Outbound calls | | Policy, images, certificates, secrets, keys that check user tokens | | Logs, metrics | | |
| **Platform** | Listed downloads | | | | Logs, backups | Drift checks, read only | |
| **Deployment** | Listed downloads | | Jobs, credentials, artefacts, certificates | | Logs | Deploy runners only | |
| **Telemetry** | Alert messages out, wake-up calls for iPhones | | | | | | |
| **Devices, clouds** | Listed downloads, for the firewalls only | | Client admission (RADIUS) | | Logs, alerts of Suricata, mirrored traffic | | |

Three things to notice:

1. The column "Application" has one entry. Nothing else opens a connection to where most software runs.
2. The column "Deployment" is empty. Runners ask for work, and nobody can call them.
3. The row "Telemetry" has one entry. A stolen log server cannot attack the rest. This also means that it cannot fetch a certificate: it gets one when its machine is created ([ADR-0024](../adr/0024-put-envoy-on-the-telemetry-road.md)).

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
| 0. Prepare | Test the doubtful joints. Start the platform from a temporary seed ([ADR-0023](../adr/0023-start-from-a-temporary-seed-and-rebuild-from-it.md)): Kairos hosts, OPNsense between the zones, Cilium with encryption, Flux. Then Forgejo (or GitLab, see [ADR-0020](../adr/0020-allow-gitlab-in-place-of-forgejo.md)), OpenBao for signatures, and the first backups | EN1 to EN3 | KRN-01, KRN-06 to KRN-08, INT-07, INT-08, INT-13, NET-07, IDN-05 and TEL-04 pass |
| 1. Close and count | Keycloak and NetBird as the only way to management. Move code to Forgejo and remove secrets from it. Install Nautobot; load sites, prefixes and devices. Golden Config | EN4, EN7 | EDG-01, EDG-02, NET-04, INT-02, INT-05 and INT-06 pass |
| 2. See | SPIRE. OpenTelemetry Collector, VictoriaMetrics and VictoriaLogs for central logs, vmalert, Alertmanager and ntfy for alerts, Perses for dashboards. Hubble, Zeek, Suricata and Tetragon in observe mode, and the first known techniques with Atomic Red Team | EN5, EN6, EN8 | IDN-02 to IDN-04, IDN-06, TEL-02, TEL-03, TEL-05 to TEL-09, KRN-05 and KRN-14 pass |
| 3. Prove identity | Mutual TLS across cluster borders, user tokens, then OPA where needed | EN9 | IDN-01 and CTL-01 to CTL-05 pass for the chosen services |
| 4. Enforce | WAF blocking, default deny between zones and workloads, outbound proxy, admission checks, Tetragon and Suricata blocking, SELinux or AppArmor enforcing. Chaos Mesh in the test environment | EN10, EN12 | EDG-03 to EDG-05, NET-01 to NET-03, NET-06, NET-08, NET-09, KRN-02 to KRN-04, KRN-09 to KRN-13, TEL-01, INT-09 and INT-10 pass |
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
| Suricata | Someone looks after its patterns, alerts and exceptions. OPNsense works without it |
| Wazuh | Alert rules do not cover the correlation needed |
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
