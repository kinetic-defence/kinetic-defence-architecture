---
type: architecture
scope: Architecture
subject: "arc42 section 6: how a request and a policy change pass through KINETIC"
artifact: arc42-06-runtime-view
status: draft
owner: "@atterdag"
concepts: [arc42, c4, scenarios]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 6. Runtime view

Part of the [arc42 documentation](README.md).

**You learn here:** what really happens, step by step, when a user clicks, a service starts, a rule changes, an attack comes, or a part stops.

## 6.1 How to read these diagrams

Time runs from top to bottom. Each column is a person or a program. An arrow is one step, with the protocol in brackets. The diagrams show the normal course, and the text says what happens when a step is refused.

## 6.2 A user request

Anna opens an application in her browser.

<!-- c4:Request -->

```mermaid
sequenceDiagram

  actor 1 as User<br />[Person]
  participant 10 as Edge gateway<br />[Container: Envoy, Coraza]
  participant 11 as Identity provider<br />[Container: Keycloak]
  participant 19 as Service proxy<br />[Container: Envoy]
  participant 26 as Policy engine<br />[Container: Open Policy Agent]
  participant 5 as Protected workloads<br />[Software System]

  1->>10: Opens the application<br />[HTTPS]
  10->>11: Passes the sign-in on<br />[OIDC]
  10->>19: Forwards the request over mutual TLS<br />[HTTPS, mTLS]
  19->>26: Asks whether this user may do this<br />[gRPC, ext_authz]
  19->>5: Passes the allowed request<br />[HTTP, local]
```

<!-- /c4:Request -->

| Step | What is checked | If the answer is no |
| :-- | :-- | :-- |
| 1. The browser reaches the edge gateway | Does the request look like a known attack? Are there too many? | Refused, and recorded |
| 2. The sign-in goes to Keycloak | Does Anna's device hold her passkey? | No session |
| 3. The gateway forwards the request over mutual TLS | Is the caller really the gateway? Is Anna's token valid? | Refused by the service proxy |
| 4. The proxy asks OPA | May Anna do this, to this item? | Refused, with a reason in the log |
| 5. The application answers | – | – |

Four more controls act **without being asked**, so they are not in the diagram. Cilium lets only listed callers connect to this service. Tetragon watches what the application does. SELinux or AppArmor keeps it within fixed limits. Kyverno checked its image before it started.

### When that service calls another one

The web service needs the stock level, from a service in the same cluster.

<!-- c4:InternalCall -->

```mermaid
sequenceDiagram

  participant 61 as Cluster deployment<br />[Container: Flux]
  participant 25 as Service mesh<br />[Container: Cilium, Envoy]
  participant 5 as Protected workloads<br />[Software System]

  61->>25: Applied the list of callers and paths earlier<br />[Kubernetes API]
  5->>25: The web service asks for the stock level<br />[HTTP]
  25->>5: Passes the call to the stock service, if it is listed<br />[HTTP]
```

<!-- /c4:InternalCall -->

Neither program notices the mesh. Cilium knows the caller by its identity in the cluster, and checks the list, the path and the method. There is no certificate on this call yet, because Cilium's mutual TLS is not ready ([ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md)). A service that needs one keeps its own proxy.

## 6.3 A service gets its identity

A service starts. It has no password, and still must prove who it is. [Workload identity](08-concepts-explained.md#workload-identity) explains the idea.

<!-- c4:IdentityIssue -->

```mermaid
sequenceDiagram

  participant 16 as SPIRE cluster server<br />[Container: SPIRE, Controller Manager]
  participant 15 as SPIRE root server<br />[Container: SPIRE]
  participant 61 as Cluster deployment<br />[Container: Flux]
  participant 19 as Service proxy<br />[Container: Envoy]
  participant 17 as SPIRE agent<br />[Container: SPIRE]

  16->>15: Gets a signing certificate for this cluster<br />[gRPC]
  61->>16: Registers which workload gets which name<br />[Kubernetes API]
  19->>17: Asks who am I<br />[SDS, Unix socket]
  17->>16: Proves the node, and requests the identity<br />[gRPC]
  19->>17: Receives a certificate that expires in hours<br />[SDS, Unix socket]
```

<!-- /c4:IdentityIssue -->

The proof has two halves. The machine proves itself to the server first. Then the agent on that machine asks the kernel and Kubernetes which program is asking. A program that lies about its name gets nothing, because nobody listens to what it says.

The certificate lives for four hours and is renewed long before. The values are in [ADR-0014](../adr/0014-one-spiffe-trust-domain-per-environment.md).

## 6.4 A call to the outside

The shop needs a payment provider on the internet.

<!-- c4:OutboundCall -->

```mermaid
sequenceDiagram

  participant 5 as Protected workloads<br />[Software System]
  participant 19 as Service proxy<br />[Container: Envoy]
  participant 13 as Outbound proxy<br />[Container: Envoy]
  participant 8 as External services<br />[Software System]
  participant 36 as Telemetry collector<br />[Container: OpenTelemetry Collector]

  5->>19: Calls an outside service<br />[HTTP, local]
  19->>13: Forwards the call over mutual TLS<br />[HTTPS, mTLS]
  13->>8: Connects, if this service may use this destination<br />[HTTPS]
  13->>36: Reports a refused destination<br />[JSON, local file]
```

<!-- /c4:OutboundCall -->

What if the shop is taken over, and tries to skip the proxy? The two controls complement each other:

```mermaid
flowchart LR
    S["Shop service"] -- "listed name,<br/>through the proxy" --> P["Outbound proxy"] --> OK["Payment provider"]
    S -- "unlisted name,<br/>through the proxy" --> P2["Outbound proxy"] --> X1["Refused:<br/>not on its list"]
    S -- "directly,<br/>around the proxy" --> C["Cilium and<br/>the firewall"] --> X2["Refused: only the<br/>proxy may leave"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class S n
    class P,P2,C k
    class OK h
    class X1,X2 d
```

## 6.5 A firewall change

An engineer needs a new rule between two zones. No person ever types it into a firewall.

**First half: propose and approve.** Nothing has touched a device yet.

<!-- c4:FirewallPropose -->

```mermaid
sequenceDiagram

  actor 2 as Engineer<br />[Person]
  participant 49 as Network source of truth<br />[Container: Nautobot, Firewall Models, Golden Config]
  participant 50 as Intent exporter<br />[Container: Rust, not written yet]
  participant 54 as Policy source of truth<br />[Container: Forgejo]
  participant 56 as Build and test runners<br />[Container: Forgejo Runner]
  participant 58 as Network validation<br />[Container: Batfish]
  actor 3 as Approver<br />[Person]

  2->>49: Saves a new rule<br />[HTTPS]
  49->>50: Notifies<br />[Webhook, HTTPS]
  50->>49: Reads the intent<br />[REST or GraphQL]
  50->>54: Opens a pull request with a fixed version<br />[HTTPS]
  54->>56: Starts the checks<br />[HTTPS, polled by the runner]
  56->>58: Tests the rendered rules<br />[API]
  3->>54: Approves that version<br />[HTTPS]
```

<!-- /c4:FirewallPropose -->

**Second half: deploy and check.**

<!-- c4:FirewallDeploy -->

```mermaid
sequenceDiagram

  participant 54 as Policy source of truth<br />[Container: Forgejo]
  participant 57 as Deploy runners<br />[Container: Forgejo Runner]
  participant 18 as Secrets store<br />[Container: OpenBao]
  participant 59 as Host and device deployment<br />[Container: Ansible]
  participant 28 as Zone firewall<br />[Container: OPNsense]

  54->>57: Starts the deployment of that version<br />[HTTPS, polled by the runner]
  57->>18: Gets a credential for this job<br />[HTTPS]
  57->>59: Deploys that version<br />[CLI]
  59->>28: Configures the firewall<br />[HTTPS]
  59->>28: Compares later, and reports drift<br />[HTTPS]
```

<!-- /c4:FirewallDeploy -->

Three details carry the safety:

1. **The version is frozen.** What the approver reads is exactly what is deployed, even if someone edits Nautobot in the meantime (INT-04).
2. **Batfish tests before anyone reads.** It calculates what the new rules would allow, without touching a device, on platforms that it supports. OPNsense is not one of them, so this check is an [open point](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md#verification).
3. **Ansible looks again later.** It compares without changing anything. A rule that somebody changed by hand shows up as drift within a day (INT-05).

## 6.6 New software, or a new policy

The road is the same for an application, a policy for Cilium and a rule in OPA. Only the cluster's own controller has the right to change the cluster.

**First half: build, approve and sign.**

<!-- c4:SoftwareBuild -->

```mermaid
sequenceDiagram

  actor 2 as Engineer<br />[Person]
  participant 54 as Policy source of truth<br />[Container: Forgejo]
  participant 56 as Build and test runners<br />[Container: Forgejo Runner]
  participant 30 as Build checks<br />[Container: Gitleaks, Trivy, cosign]
  actor 3 as Approver<br />[Person]
  participant 18 as Secrets store<br />[Container: OpenBao]
  participant 55 as Artefact registry<br />[Container: Forgejo packages]

  2->>54: Proposes a change<br />[Git, HTTPS]
  54->>56: Starts the checks<br />[HTTPS, polled by the runner]
  56->>30: Looks for secrets and vulnerabilities<br />[CLI]
  3->>54: Approves the change<br />[HTTPS]
  30->>18: Requests a signature<br />[HTTPS]
  56->>55: Stores the signed artefact<br />[OCI, HTTPS]
```

<!-- /c4:SoftwareBuild -->

**Second half: the cluster fetches it.**

<!-- c4:SoftwareDeploy -->

```mermaid
sequenceDiagram

  participant 61 as Cluster deployment<br />[Container: Flux]
  participant 55 as Artefact registry<br />[Container: Forgejo packages]
  participant 31 as Admission control<br />[Container: Kyverno]
  participant 5 as Protected workloads<br />[Software System]

  61->>55: Pulls it and verifies the signature<br />[OCI, HTTPS]
  61->>31: Applies policy in the cluster<br />[Kubernetes API]
  31->>5: Admits the signed image<br />[Admission webhook]
```

<!-- /c4:SoftwareDeploy -->

The signature is checked at the end of the road, not only at the beginning. So a changed image in the registry is refused by the cluster itself.

A **host** follows the same road, with one more step, because the machine must restart. The cluster moves its programs to other machines, installs the new image, and restarts. If the image does not boot, the machine returns to the previous one ([ADR-0009](../adr/0009-build-virtual-machine-hosts-from-immutable-kairos-images.md)).

## 6.7 An attack that is stopped and seen

An attacker finds a flaw in a web application and tries to start a shell. The WAF did not recognise the request, so layer 1 has already failed.

<!-- c4:AlertFlow -->

```mermaid
sequenceDiagram

  participant 32 as Runtime enforcement<br />[Container: Tetragon, eBPF]
  participant 5 as Protected workloads<br />[Software System]
  participant 36 as Telemetry collector<br />[Container: OpenTelemetry Collector]
  participant 35 as Flow observer<br />[Container: Hubble]
  participant 37 as Telemetry sender<br />[Container: Envoy]
  participant 38 as Telemetry entrance<br />[Container: Envoy]
  participant 39 as Telemetry gateway<br />[Container: OpenTelemetry Collector]
  participant 41 as Log store<br />[Container: VictoriaLogs]
  participant 45 as Event correlation<br />[Container: Wazuh]
  participant 47 as Team messages<br />[Container: Mattermost]
  actor 4 as Security analyst<br />[Person]

  32->>5: Blocks a shell in a web service<br />[eBPF]
  32->>36: Writes the event<br />[JSON, local file]
  35->>36: Writes the related flows<br />[JSON, local file]
  36->>37: Passes both on, without secrets<br />[OTLP, local]
  37->>38: Sends them over mutual TLS<br />[OTLP, mTLS]
  38->>39: Passes them on, because the sender is listed<br />[OTLP, local]
  39->>41: Keeps them as evidence<br />[OTLP, HTTPS]
  39->>45: Hands them over for correlation<br />[JSON, local file]
  45->>47: Raises one correlated alert<br />[Webhook, HTTPS]
  47->>4: Notifies a named person<br />[HTTPS]
```

<!-- /c4:AlertFlow -->

The two Envoys, sender and entrance, prove who reports, so that a stolen service cannot write false events.

The refusal is automatic and takes no person. The alert is for what a program cannot do: understand how the attacker came in, and close that way.

What would the attacker have met next?

```mermaid
flowchart TB
    A["Passes the WAF"] --> B{"5. Kernel:<br/>start a shell?"}
    B -- "refused" --> S1["Stopped, and an alert"]
    B -- "gets past" --> C{"4. Network:<br/>reach other systems?"}
    C -- "refused" --> S2["Stuck in one service"]
    C -- "one listed path" --> D{"3. Control:<br/>is this call allowed?"}
    D -- "refused" --> S3["Can only do what the<br/>stolen service could"]
    D -- "allowed call" --> E{"1. Edge, outbound:<br/>send the data out?"}
    E -- "refused" --> S4["Data stays inside"]
    E -- "a listed destination" --> F["Loss is possible.<br/>Telemetry and recovery remain"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A,F d
    class B,C,D,E k
    class S1,S2,S3,S4 h
```

The bottom box is there on purpose. No design prevents everything.

## 6.8 When a part stops

[ADR-0016](../adr/0016-fail-closed-fail-static-or-fail-loud.md) sets three behaviours: controls fail **closed**, management fails **static**, and telemetry fails **loud**. The effect:

![What keeps working when one part stops](../assets/diagrams/what-keeps-working.svg)

Read the lower half first. The systems that *manage* can stop without stopping a user.

| Part that stops | What "limited" or "stops" means here |
| :-- | :-- |
| Edge gateway | No user gets in, and its events are missing. Run at least two |
| Outbound proxy | Whatever needs the outside fails. The rest works |
| Suricata, while it refuses | The traffic that it checks is refused: from the internet, to the internet, and from devices. Users cannot reach the edge gateway, and nothing can be downloaded. Everything else continues. Its alerts are missing |
| Both zone firewalls | The zones cannot reach each other. Calls inside a cluster continue. Logs wait on each node |
| Keycloak | People who are signed in continue until their session ends. Nobody new can sign in, administrators included. Keep a tested emergency account |
| SPIRE server of one cluster | Works until the certificates end, within 4 hours. New programs get no identity |
| OpenBao | What runs keeps what it holds. Programs that need a secret do not start, and nothing can be signed or deployed |
| OPA beside one service | Requests to that service that need a decision are refused |
| Kyverno in one cluster | Nothing new starts in production namespaces, and a policy change that needs a new start waits |
| Nautobot | Network changes wait. Other changes continue |
| Forgejo | All changes wait. A machine that does not have an image yet cannot fetch it |
| Flux in one cluster | That cluster stays as it is, and drift is not corrected |
| The whole Telemetry zone | Protection continues, but nobody sees it. A watcher outside must notice |

This is what the design should do. Nothing has been tested.
