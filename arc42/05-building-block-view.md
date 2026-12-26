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

**You learn here:** which parts KINETIC has, one layer at a time. The [layer documents](../layers/README.md) hold the detail: projects, requirements, failures and limits.

## 5.1 The parts by kind

There are many parts, but only five kinds. Knowing the kind tells you most of what you need.

```mermaid
flowchart LR
    T["<b>Sources of truth</b><br/>hold what should be<br/><br/>Nautobot, Git"] --> D["<b>Deliverers</b><br/>bring it into force<br/><br/>Flux, Ansible, OpenTofu"]
    D --> E["<b>Enforcers</b><br/>refuse or allow<br/><br/>Envoy, OPA, Cilium,<br/>OPNsense, Suricata,<br/>Kyverno, Tetragon, Kairos,<br/>SELinux or AppArmor"]
    E --> O["<b>Observers</b><br/>record and alert<br/><br/>Zeek, Hubble, Wazuh,<br/>OpenTelemetry Collector,<br/>VictoriaMetrics, VictoriaLogs,<br/>vmalert, Alertmanager,<br/>ntfy, Perses"]
    R["<b>Roots of trust</b><br/>prove who and what is real<br/><br/>SPIRE, OpenBao, Keycloak"] --> E
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class T,R d
    class D n
    class E k
    class O h
```

A *root of trust* is special: the others believe what it says. There are few, and they are protected most.

The test tools stand outside this picture. They attack a copy of the design, and are never part of the running one ([ADR-0022](../adr/0022-test-every-layer-continuously-in-three-ways.md)).

## 5.2 Layer by layer

In these diagrams blue is a part of KINETIC, dark blue is a person or a source of truth, green is our own code, and grey is outside KINETIC. The dashed frames are the layers.

### Edge

The entrance and the way out. Users arrive at the edge gateway. Administrators use private access, a separate path that is invisible to others. Calls to the outside leave through the outbound proxy.

<!-- c4:EdgeLayer -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    1["<div style='font-weight: bold'>User</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Uses the protected<br />applications.</div>"]
    style 1 fill:#162436,stroke:#0f1925,color:#ffffff
    2["<div style='font-weight: bold'>Engineer</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Proposes changes to policy,<br />network intent and code.</div>"]
    style 2 fill:#162436,stroke:#0f1925,color:#ffffff
    6["<div style='font-weight: bold'>Network devices</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Switches, routers and other<br />firewalls that KINETIC<br />configures.</div>"]
    style 6 fill:#475569,stroke:#313b49,color:#ffffff
    8["<div style='font-weight: bold'>External services</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Named destinations that<br />workloads may reach.</div>"]
    style 8 fill:#475569,stroke:#313b49,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph group1 ["1. Edge"]
        style group1 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        10["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
        style 10 fill:#1d4ed8,stroke:#143697,color:#ffffff
        11["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
        style 11 fill:#1d4ed8,stroke:#143697,color:#ffffff
        12["<div style='font-weight: bold'>Private access</div><div style='font-size: 70%; margin-top: 0px'>[Container: NetBird]</div><div style='font-size: 80%; margin-top:10px'>The only path to management<br />interfaces.</div>"]
        style 12 fill:#1d4ed8,stroke:#143697,color:#ffffff
        13["<div style='font-weight: bold'>Outbound proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Lets each workload reach its<br />own named destinations only.</div>"]
        style 13 fill:#1d4ed8,stroke:#143697,color:#ffffff
        14["<div style='font-weight: bold'>Network access control</div><div style='font-size: 70%; margin-top: 0px'>[Container: FreeRADIUS]</div><div style='font-size: 80%; margin-top:10px'>Admits wired and wireless<br />clients.</div>"]
        style 14 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group2 ["3. Control"]
        style group2 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        19["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS, tokens and<br />decisions, where a call<br />crosses a cluster border.</div>"]
        style 19 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group3 ["7. Intent"]
        style group3 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        49[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
        style 49 fill:#162436,stroke:#0f1925,color:#ffffff
        54[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not, and<br />records approvals.</div>")]
        style 54 fill:#162436,stroke:#0f1925,color:#ffffff
      end

    end

    12-. "<div>Gives administrators access<br />to</div><div style='font-size: 70%'>[WireGuard]</div>" .->49
    12-. "<div>Gives administrators access<br />to</div><div style='font-size: 70%'>[WireGuard]</div>" .->54
    12-. "<div>Verifies administrators with</div><div style='font-size: 70%'>[OIDC]</div>" .->11
    49-. "<div>Compares intended with actual<br />configuration of</div><div style='font-size: 70%'>[SSH, NETCONF]</div>" .->6
    1-. "<div>Uses applications through</div><div style='font-size: 70%'>[HTTPS]</div>" .->10
    2-. "<div>Connects through</div><div style='font-size: 70%'>[WireGuard]</div>" .->12
    2-. "<div>Changes network intent in</div><div style='font-size: 70%'>[HTTPS]</div>" .->49
    2-. "<div>Changes policy in</div><div style='font-size: 70%'>[Git, HTTPS]</div>" .->54
    10-. "<div>Passes sign-ins to</div><div style='font-size: 70%'>[OIDC]</div>" .->11
    10-. "<div>Forwards accepted requests to</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->19
    19-. "<div>Sends outbound calls through</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->13
    13-. "<div>Forwards allowed traffic to</div><div style='font-size: 70%'>[HTTPS]</div>" .->8
    14-. "<div>Admits clients on</div><div style='font-size: 70%'>[RADIUS]</div>" .->6

  end
```

<!-- /c4:EdgeLayer -->

The gateway and the outbound proxy are the same product, but run apart, with separate rules and identities. More: [Edge](../layers/edge.md).

### Identity

Who is who among programs. Follow the arrows from the top: each proxy asks the SPIRE agent on its own machine, the agent asks the server of its cluster, and that server is certified by the root. The application uses its identity to read its own secrets.

<!-- c4:IdentityLayer -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    5["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
    style 5 fill:#475569,stroke:#313b49,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph group1 ["1. Edge"]
        style group1 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        10["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
        style 10 fill:#1d4ed8,stroke:#143697,color:#ffffff
        13["<div style='font-weight: bold'>Outbound proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Lets each workload reach its<br />own named destinations only.</div>"]
        style 13 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group2 ["2. Identity"]
        style group2 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        15["<div style='font-weight: bold'>SPIRE root server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Holds the root of trust and<br />certifies one server per<br />cluster.</div>"]
        style 15 fill:#1d4ed8,stroke:#143697,color:#ffffff
        16["<div style='font-weight: bold'>SPIRE cluster server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE, Controller Manager]</div><div style='font-size: 80%; margin-top:10px'>Issues short-lived identities<br />in its own cluster.</div>"]
        style 16 fill:#1d4ed8,stroke:#143697,color:#ffffff
        17["<div style='font-weight: bold'>SPIRE agent</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Proves node and workload, and<br />delivers identities locally.</div>"]
        style 17 fill:#1d4ed8,stroke:#143697,color:#ffffff
        18["<div style='font-weight: bold'>Secrets store</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Holds secrets that an<br />identity cannot replace, and<br />signs images.</div>"]
        style 18 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group3 ["3. Control"]
        style group3 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        19["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS, tokens and<br />decisions, where a call<br />crosses a cluster border.</div>"]
        style 19 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group4 ["5. Kernel"]
        style group4 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        30["<div style='font-weight: bold'>Build checks</div><div style='font-size: 70%; margin-top: 0px'>[Container: Gitleaks, Trivy, cosign]</div><div style='font-size: 80%; margin-top:10px'>Find secrets and<br />vulnerabilities, and request<br />signatures.</div>"]
        style 30 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group5 ["6. Telemetry"]
        style group5 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        37["<div style='font-weight: bold'>Telemetry sender</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Proves to the Telemetry zone<br />which node is calling.</div>"]
        style 37 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group6 ["7. Intent"]
        style group6 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        49[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
        style 49 fill:#162436,stroke:#0f1925,color:#ffffff
        57["<div style='font-weight: bold'>Deploy runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Apply approved versions to<br />devices and clouds. Run no<br />unreviewed code.</div>"]
        style 57 fill:#1d4ed8,stroke:#143697,color:#ffffff
        61["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 61 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    30-. "<div>Asks for signatures from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    57-. "<div>Gets short-lived credentials<br />from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    49-. "<div>Reads device credentials at<br />run time from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    61-. "<div>Applies workload<br />registrations to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->16
    19-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    10-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    13-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    37-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    5-. "<div>Read their own secrets from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    17-. "<div>Attests to and gets<br />identities from</div><div style='font-size: 70%'>[gRPC]</div>" .->16
    16-. "<div>Gets its signing certificate<br />from</div><div style='font-size: 70%'>[gRPC]</div>" .->15

  end
```

<!-- /c4:IdentityLayer -->

OpenBao is for what a certificate cannot replace: passwords of older systems, short-lived credentials for deployment jobs, and the key that signs images. More: [Identity](../layers/identity.md).

### Control

What a service may do. There are two doors. Calls from the same cluster pass the **service mesh**, which is Cilium. Calls from another cluster, and requests that depend on the user or on data, pass the **service proxy**, which can ask the policy engine.

<!-- c4:ControlLayer -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    5["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
    style 5 fill:#475569,stroke:#313b49,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph group1 ["1. Edge"]
        style group1 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        10["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
        style 10 fill:#1d4ed8,stroke:#143697,color:#ffffff
        11["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
        style 11 fill:#1d4ed8,stroke:#143697,color:#ffffff
        13["<div style='font-weight: bold'>Outbound proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Lets each workload reach its<br />own named destinations only.</div>"]
        style 13 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group2 ["2. Identity"]
        style group2 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        17["<div style='font-weight: bold'>SPIRE agent</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Proves node and workload, and<br />delivers identities locally.</div>"]
        style 17 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group3 ["3. Control"]
        style group3 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        19["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS, tokens and<br />decisions, where a call<br />crosses a cluster border.</div>"]
        style 19 fill:#1d4ed8,stroke:#143697,color:#ffffff
        25["<div style='font-weight: bold'>Service mesh</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, Envoy]</div><div style='font-size: 80%; margin-top:10px'>Checks calls inside a<br />cluster, once on every node.</div>"]
        style 25 fill:#1d4ed8,stroke:#143697,color:#ffffff
        26["<div style='font-weight: bold'>Policy engine</div><div style='font-size: 70%; margin-top: 0px'>[Container: Open Policy Agent]</div><div style='font-size: 80%; margin-top:10px'>Decides requests that depend<br />on users or data.</div>"]
        style 26 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group4 ["7. Intent"]
        style group4 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        61["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 61 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    61-. "<div>Applies routes and WAF rules<br />to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->10
    61-. "<div>Applies the service allowlist<br />to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->19
    61-. "<div>Applies HTTP rules to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->25
    61-. "<div>Applies allowed destinations<br />to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->13
    61-. "<div>Applies request policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->26
    5-. "<div>Call the outside through</div><div style='font-size: 70%'>[HTTP, local]</div>" .->19
    5-. "<div>Call services in the same<br />cluster through</div><div style='font-size: 70%'>[HTTP]</div>" .->25
    10-. "<div>Passes sign-ins to</div><div style='font-size: 70%'>[OIDC]</div>" .->11
    10-. "<div>Forwards accepted requests to</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->19
    19-. "<div>Asks for a decision from</div><div style='font-size: 70%'>[gRPC, ext_authz]</div>" .->26
    19-. "<div>Passes allowed requests to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->5
    19-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    10-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    13-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    19-. "<div>Gets the keys that check user<br />tokens from</div><div style='font-size: 70%'>[HTTPS]</div>" .->11
    25-. "<div>Passes allowed calls to</div><div style='font-size: 70%'>[HTTP]</div>" .->5
    19-. "<div>Sends outbound calls through</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->13

  end
```

<!-- /c4:ControlLayer -->

All three run on the same machine as the application, so no central system must answer for each request. Why there are two doors: [ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md). More: [Control](../layers/control.md).

### Network

Who can reach whom. Cilium does this inside a cluster, and OPNsense between zones. Suricata runs on OPNsense, and looks for known attacks in chosen traffic ([the idea](08-concepts-explained.md#detecting-and-preventing-known-attacks)). The service mesh in the Control layer is the same product, so a flaw in Cilium touches both layers.

<!-- c4:NetworkLayer -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    5["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
    style 5 fill:#475569,stroke:#313b49,color:#ffffff
    6["<div style='font-weight: bold'>Network devices</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Switches, routers and other<br />firewalls that KINETIC<br />configures.</div>"]
    style 6 fill:#475569,stroke:#313b49,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph group1 ["1. Edge"]
        style group1 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        14["<div style='font-weight: bold'>Network access control</div><div style='font-size: 70%; margin-top: 0px'>[Container: FreeRADIUS]</div><div style='font-size: 80%; margin-top:10px'>Admits wired and wireless<br />clients.</div>"]
        style 14 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group2 ["3. Control"]
        style group2 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        25["<div style='font-weight: bold'>Service mesh</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, Envoy]</div><div style='font-size: 80%; margin-top:10px'>Checks calls inside a<br />cluster, once on every node.</div>"]
        style 25 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group3 ["4. Network"]
        style group3 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        27["<div style='font-weight: bold'>Cluster network</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Default deny at L3/L4, and<br />encryption between nodes.</div>"]
        style 27 fill:#1d4ed8,stroke:#143697,color:#ffffff
        28["<div style='font-weight: bold'>Zone firewall</div><div style='font-size: 70%; margin-top: 0px'>[Container: OPNsense]</div><div style='font-size: 80%; margin-top:10px'>Refuses every connection<br />between zones that is not<br />listed.</div>"]
        style 28 fill:#1d4ed8,stroke:#143697,color:#ffffff
        29["<div style='font-weight: bold'>Attack detection</div><div style='font-size: 70%; margin-top: 0px'>[Container: Suricata, on the firewall]</div><div style='font-size: 80%; margin-top:10px'>Compares chosen traffic at<br />the zone borders with known<br />attack patterns.</div>"]
        style 29 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group4 ["6. Telemetry"]
        style group4 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        34["<div style='font-weight: bold'>Network sensor</div><div style='font-size: 70%; margin-top: 0px'>[Container: Zeek]</div><div style='font-size: 80%; margin-top:10px'>Records metadata at zone<br />boundaries.</div>"]
        style 34 fill:#1d4ed8,stroke:#143697,color:#ffffff
        35["<div style='font-weight: bold'>Flow observer</div><div style='font-size: 70%; margin-top: 0px'>[Container: Hubble]</div><div style='font-size: 80%; margin-top:10px'>Records flows between<br />workloads.</div>"]
        style 35 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group5 ["7. Intent"]
        style group5 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        59["<div style='font-weight: bold'>Host and device deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Ansible]</div><div style='font-size: 80%; margin-top:10px'>Applies configuration to<br />devices, and to hosts without<br />Kairos.</div>"]
        style 59 fill:#1d4ed8,stroke:#143697,color:#ffffff
        61["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 61 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    59-. "<div>Configures</div><div style='font-size: 70%'>[SSH, NETCONF]</div>" .->6
    59-. "<div>Configures, and compares<br />daily</div><div style='font-size: 70%'>[HTTPS]</div>" .->28
    59-. "<div>Applies attack patterns and<br />exceptions to</div><div style='font-size: 70%'>[HTTPS]</div>" .->29
    61-. "<div>Applies network policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->27
    61-. "<div>Applies HTTP rules to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->25
    35-. "<div>Reads flows from</div><div style='font-size: 70%'>[gRPC]</div>" .->27
    5-. "<div>Call services in the same<br />cluster through</div><div style='font-size: 70%'>[HTTP]</div>" .->25
    34-. "<div>Receives mirrored traffic<br />from</div><div style='font-size: 70%'>[Port mirror]</div>" .->6
    27-. "<div>Limits connections of</div><div style='font-size: 70%'>[eBPF]</div>" .->5
    27-. "<div>Hands calls with HTTP rules<br />to</div><div style='font-size: 70%'>[eBPF]</div>" .->25
    25-. "<div>Passes allowed calls to</div><div style='font-size: 70%'>[HTTP]</div>" .->5
    14-. "<div>Admits clients on</div><div style='font-size: 70%'>[RADIUS]</div>" .->6
    28-. "<div>Sends chosen traffic through</div><div style='font-size: 70%'>[Divert socket, local]</div>" .->29

  end
```

<!-- /c4:NetworkLayer -->

They get their rules by different roads: Flux for Cilium, Ansible for the firewall. One mistake does not open both. More: [Network](../layers/network.md).

### Kernel

What may run. The checks come in three moments: before the software is stored, before it starts, and while it runs.

<!-- c4:KernelLayer -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    5["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
    style 5 fill:#475569,stroke:#313b49,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph group1 ["2. Identity"]
        style group1 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        18["<div style='font-weight: bold'>Secrets store</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Holds secrets that an<br />identity cannot replace, and<br />signs images.</div>"]
        style 18 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group2 ["5. Kernel"]
        style group2 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        30["<div style='font-weight: bold'>Build checks</div><div style='font-size: 70%; margin-top: 0px'>[Container: Gitleaks, Trivy, cosign]</div><div style='font-size: 80%; margin-top:10px'>Find secrets and<br />vulnerabilities, and request<br />signatures.</div>"]
        style 30 fill:#1d4ed8,stroke:#143697,color:#ffffff
        31["<div style='font-weight: bold'>Admission control</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kyverno]</div><div style='font-size: 80%; margin-top:10px'>Refuses unsigned images and<br />unsafe settings.</div>"]
        style 31 fill:#1d4ed8,stroke:#143697,color:#ffffff
        32["<div style='font-weight: bold'>Runtime enforcement</div><div style='font-size: 70%; margin-top: 0px'>[Container: Tetragon, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Watches and blocks processes,<br />files and connections.</div>"]
        style 32 fill:#1d4ed8,stroke:#143697,color:#ffffff
        33["<div style='font-weight: bold'>Host image</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kairos, SELinux or AppArmor]</div><div style='font-size: 80%; margin-top:10px'>Immutable operating system of<br />virtual machines and cluster<br />nodes. Replaced, not changed.<br />Limits every program.</div>"]
        style 33 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group3 ["7. Intent"]
        style group3 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        55["<div style='font-weight: bold'>Artefact registry</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo packages]</div><div style='font-size: 80%; margin-top:10px'>Holds signed images and<br />policy bundles.</div>"]
        style 55 fill:#1d4ed8,stroke:#143697,color:#ffffff
        56["<div style='font-weight: bold'>Build and test runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Check proposed changes and<br />build artefacts. Cannot<br />deploy.</div>"]
        style 56 fill:#1d4ed8,stroke:#143697,color:#ffffff
        60["<div style='font-weight: bold'>Cloud deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTofu]</div><div style='font-size: 80%; margin-top:10px'>Applies cloud networks,<br />security groups and virtual<br />machines.</div>"]
        style 60 fill:#1d4ed8,stroke:#143697,color:#ffffff
        61["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 61 fill:#1d4ed8,stroke:#143697,color:#ffffff
        62["<div style='font-weight: bold'>Temporary seed</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo, Forgejo Runner, OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Builds and signs the first<br />images outside the zones, and<br />is then destroyed.</div>"]
        style 62 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    56-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->30
    56-. "<div>Stores signed artefacts in</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->55
    30-. "<div>Asks for signatures from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    56-. "<div>Builds</div><div style='font-size: 70%'>[OCI image]</div>" .->33
    60-. "<div>Creates virtual machines from</div><div style='font-size: 70%'>[Cloud or hypervisor API]</div>" .->33
    61-. "<div>Pulls and verifies signed<br />policy from</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->55
    61-. "<div>Applies runtime policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->32
    61-. "<div>Applies admission policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->31
    61-. "<div>Upgrades cluster nodes to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->33
    62-. "<div>Builds and signs the first<br />version of</div><div style='font-size: 70%'>[OCI image]</div>" .->33
    32-. "<div>Watches and blocks processes<br />in</div><div style='font-size: 70%'>[eBPF]</div>" .->5
    31-. "<div>Admits or refuses</div><div style='font-size: 70%'>[Admission webhook]</div>" .->5
    33-. "<div>Runs and limits</div><div style='font-size: 70%'>[Linux, SELinux or AppArmor]</div>" .->5

  end
```

<!-- /c4:KernelLayer -->

Read it as a timeline: build checks, then admission control, then runtime enforcement. The host image is the floor under all three. It also brings SELinux or AppArmor, which keep every program within fixed limits ([ADR-0026](../adr/0026-confine-programs-with-selinux-or-apparmor.md)). More: [Kernel](../layers/kernel.md).

### Telemetry

What happened, and a way back. Everything flows towards one person at the bottom.

<!-- c4:TelemetryLayer -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    4["<div style='font-weight: bold'>Security analyst</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Receives alerts and leads the<br />response.</div>"]
    style 4 fill:#162436,stroke:#0f1925,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph group1 ["1. Edge"]
        style group1 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        10["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
        style 10 fill:#1d4ed8,stroke:#143697,color:#ffffff
        11["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
        style 11 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group2 ["2. Identity"]
        style group2 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        18["<div style='font-weight: bold'>Secrets store</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Holds secrets that an<br />identity cannot replace, and<br />signs images.</div>"]
        style 18 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group3 ["3. Control"]
        style group3 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        19["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS, tokens and<br />decisions, where a call<br />crosses a cluster border.</div>"]
        style 19 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group4 ["4. Network"]
        style group4 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        27["<div style='font-weight: bold'>Cluster network</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Default deny at L3/L4, and<br />encryption between nodes.</div>"]
        style 27 fill:#1d4ed8,stroke:#143697,color:#ffffff
        28["<div style='font-weight: bold'>Zone firewall</div><div style='font-size: 70%; margin-top: 0px'>[Container: OPNsense]</div><div style='font-size: 80%; margin-top:10px'>Refuses every connection<br />between zones that is not<br />listed.</div>"]
        style 28 fill:#1d4ed8,stroke:#143697,color:#ffffff
        29["<div style='font-weight: bold'>Attack detection</div><div style='font-size: 70%; margin-top: 0px'>[Container: Suricata, on the firewall]</div><div style='font-size: 80%; margin-top:10px'>Compares chosen traffic at<br />the zone borders with known<br />attack patterns.</div>"]
        style 29 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group5 ["5. Kernel"]
        style group5 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        32["<div style='font-weight: bold'>Runtime enforcement</div><div style='font-size: 70%; margin-top: 0px'>[Container: Tetragon, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Watches and blocks processes,<br />files and connections.</div>"]
        style 32 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group6 ["6. Telemetry"]
        style group6 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        34["<div style='font-weight: bold'>Network sensor</div><div style='font-size: 70%; margin-top: 0px'>[Container: Zeek]</div><div style='font-size: 80%; margin-top:10px'>Records metadata at zone<br />boundaries.</div>"]
        style 34 fill:#1d4ed8,stroke:#143697,color:#ffffff
        35["<div style='font-weight: bold'>Flow observer</div><div style='font-size: 70%; margin-top: 0px'>[Container: Hubble]</div><div style='font-size: 80%; margin-top:10px'>Records flows between<br />workloads.</div>"]
        style 35 fill:#1d4ed8,stroke:#143697,color:#ffffff
        36["<div style='font-weight: bold'>Telemetry collector</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTelemetry Collector]</div><div style='font-size: 80%; margin-top:10px'>Reads logs and metrics on<br />every node, removes secrets<br />and sends the rest on.</div>"]
        style 36 fill:#1d4ed8,stroke:#143697,color:#ffffff
        37["<div style='font-weight: bold'>Telemetry sender</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Proves to the Telemetry zone<br />which node is calling.</div>"]
        style 37 fill:#1d4ed8,stroke:#143697,color:#ffffff
        38["<div style='font-weight: bold'>Telemetry entrance</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Accepts listed senders only,<br />and records refusals.</div>"]
        style 38 fill:#1d4ed8,stroke:#143697,color:#ffffff
        39["<div style='font-weight: bold'>Telemetry gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTelemetry Collector]</div><div style='font-size: 80%; margin-top:10px'>Receives accepted events, and<br />passes them on to the stores.</div>"]
        style 39 fill:#1d4ed8,stroke:#143697,color:#ffffff
        40["<div style='font-weight: bold'>Metrics store</div><div style='font-size: 70%; margin-top: 0px'>[Container: VictoriaMetrics]</div><div style='font-size: 80%; margin-top:10px'>Keeps numbers over time.</div>"]
        style 40 fill:#1d4ed8,stroke:#143697,color:#ffffff
        41["<div style='font-weight: bold'>Log store</div><div style='font-size: 70%; margin-top: 0px'>[Container: VictoriaLogs]</div><div style='font-size: 80%; margin-top:10px'>Keeps every event, and lets<br />no sender or reader delete<br />one.</div>"]
        style 41 fill:#1d4ed8,stroke:#143697,color:#ffffff
        42["<div style='font-weight: bold'>Alert rules</div><div style='font-size: 70%; margin-top: 0px'>[Container: vmalert]</div><div style='font-size: 80%; margin-top:10px'>Asks both stores the<br />questions in the alert rules,<br />and reports what is wrong.</div>"]
        style 42 fill:#1d4ed8,stroke:#143697,color:#ffffff
        43["<div style='font-weight: bold'>Alert routing</div><div style='font-size: 70%; margin-top: 0px'>[Container: Alertmanager]</div><div style='font-size: 80%; margin-top:10px'>Groups alerts, drops repeats<br />and chooses who is told.</div>"]
        style 43 fill:#1d4ed8,stroke:#143697,color:#ffffff
        44["<div style='font-weight: bold'>Dashboards</div><div style='font-size: 70%; margin-top: 0px'>[Container: Perses]</div><div style='font-size: 80%; margin-top:10px'>Reads both stores and draws<br />dashboards. Raises no alerts.</div>"]
        style 44 fill:#1d4ed8,stroke:#143697,color:#ffffff
        45["<div style='font-weight: bold'>Event correlation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Wazuh]</div><div style='font-size: 80%; margin-top:10px'>Joins security events into<br />one story, where needed.</div>"]
        style 45 fill:#1d4ed8,stroke:#143697,color:#ffffff
        46["<div style='font-weight: bold'>Alert push</div><div style='font-size: 70%; margin-top: 0px'>[Container: ntfy, own server]</div><div style='font-size: 80%; margin-top:10px'>Shows alerts on the phones of<br />people.</div>"]
        style 46 fill:#1d4ed8,stroke:#143697,color:#ffffff
        47["<div style='font-weight: bold'>Team messages</div><div style='font-size: 70%; margin-top: 0px'>[Container: Mattermost]</div><div style='font-size: 80%; margin-top:10px'>Brings correlated alerts and<br />approvals to people.</div>"]
        style 47 fill:#1d4ed8,stroke:#143697,color:#ffffff
        48["<div style='font-weight: bold'>Backup store</div><div style='font-size: 70%; margin-top: 0px'>[Container: restic, append-only]</div><div style='font-size: 80%; margin-top:10px'>Accepts new copies, and lets<br />no sender delete old ones.</div>"]
        style 48 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group7 ["7. Intent"]
        style group7 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        49[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
        style 49 fill:#162436,stroke:#0f1925,color:#ffffff
        54[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not, and<br />records approvals.</div>")]
        style 54 fill:#162436,stroke:#0f1925,color:#ffffff
      end

    end

    35-. "<div>Reads flows from</div><div style='font-size: 70%'>[gRPC]</div>" .->27
    35-. "<div>Writes flows for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    32-. "<div>Writes events for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    10-. "<div>Writes WAF events for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    11-. "<div>Writes sign-in events for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    19-. "<div>Writes refused calls for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    28-. "<div>Sends refused connections to</div><div style='font-size: 70%'>[Syslog, TLS]</div>" .->38
    29-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Syslog, TLS]</div>" .->38
    34-. "<div>Writes metadata for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->39
    36-. "<div>Collects metrics from</div><div style='font-size: 70%'>[HTTP]</div>" .->32
    36-. "<div>Collects metrics from</div><div style='font-size: 70%'>[HTTP]</div>" .->27
    36-. "<div>Passes logs and metrics to</div><div style='font-size: 70%'>[OTLP, local]</div>" .->37
    37-. "<div>Sends logs and metrics to</div><div style='font-size: 70%'>[OTLP, mTLS]</div>" .->38
    38-. "<div>Passes accepted events to</div><div style='font-size: 70%'>[OTLP, local]</div>" .->39
    39-. "<div>Writes metrics to</div><div style='font-size: 70%'>[OTLP, HTTPS]</div>" .->40
    39-. "<div>Writes logs and events to</div><div style='font-size: 70%'>[OTLP, HTTPS]</div>" .->41
    39-. "<div>Hands security events to</div><div style='font-size: 70%'>[JSON, local file]</div>" .->45
    44-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->40
    44-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->41
    42-. "<div>Queries, and keeps the state<br />of alerts in</div><div style='font-size: 70%'>[HTTPS]</div>" .->40
    42-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->41
    42-. "<div>Reports alerts to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->43
    43-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->46
    45-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->47
    49-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->48
    18-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->48
    54-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->48
    46-. "<div>Notifies</div><div style='font-size: 70%'>[HTTPS]</div>" .->4
    47-. "<div>Notifies</div><div style='font-size: 70%'>[HTTPS]</div>" .->4
    28-. "<div>Sends chosen traffic through</div><div style='font-size: 70%'>[Divert socket, local]</div>" .->29

  end
```

<!-- /c4:TelemetryLayer -->

Follow one event from left to right. It is written on a machine, and read by the **Telemetry collector** beside it. The **Telemetry sender** proves which node is calling, and the **Telemetry entrance** lets listed senders through to the **Telemetry gateway** ([ADR-0024](../adr/0024-put-envoy-on-the-telemetry-road.md)). The gateway knows the stores, and the sources do not. So a store can be replaced without touching a single source ([ADR-0018](../adr/0018-collect-telemetry-with-the-opentelemetry-collector.md) and [ADR-0019](../adr/0019-store-metrics-and-logs-with-victoriametrics-and-victorialogs.md)).

After the stores, the road splits. **Alert rules**, **Alert routing** and **Alert push** bring a warning to the phone of a person. **Dashboards** wait until somebody looks. They are separate programs, so losing the screens does not silence the warnings ([ADR-0027](../adr/0027-show-telemetry-with-perses-and-alert-with-vmalert.md)).

Sources only send. They cannot read or delete what is stored, so an intruder cannot tidy up. More: [Telemetry](../layers/telemetry.md).

### Intent

Which rules are right. There are two sources of truth, with a clear border: Nautobot for the network, and Git for the rest.

<!-- c4:IntentLayer -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    2["<div style='font-weight: bold'>Engineer</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Proposes changes to policy,<br />network intent and code.</div>"]
    style 2 fill:#162436,stroke:#0f1925,color:#ffffff
    3["<div style='font-weight: bold'>Approver</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Reviews and approves changes.<br />Not the person who proposed<br />them.</div>"]
    style 3 fill:#162436,stroke:#0f1925,color:#ffffff
    5["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
    style 5 fill:#475569,stroke:#313b49,color:#ffffff
    6["<div style='font-weight: bold'>Network devices</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Switches, routers and other<br />firewalls that KINETIC<br />configures.</div>"]
    style 6 fill:#475569,stroke:#313b49,color:#ffffff
    7["<div style='font-weight: bold'>Cloud platforms</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Networks, security groups and<br />accounts that KINETIC<br />provisions.</div>"]
    style 7 fill:#475569,stroke:#313b49,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph group1 ["4. Network"]
        style group1 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        28["<div style='font-weight: bold'>Zone firewall</div><div style='font-size: 70%; margin-top: 0px'>[Container: OPNsense]</div><div style='font-size: 80%; margin-top:10px'>Refuses every connection<br />between zones that is not<br />listed.</div>"]
        style 28 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group2 ["7. Intent"]
        style group2 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        49[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
        style 49 fill:#162436,stroke:#0f1925,color:#ffffff
        50["<div style='font-weight: bold'>Intent exporter</div><div style='font-size: 70%; margin-top: 0px'>[Container: Rust, not written yet]</div><div style='font-size: 80%; margin-top:10px'>Turns saved network intent<br />into a reviewable, fixed<br />version.</div>"]
        style 50 fill:#0f766e,stroke:#0a524d,color:#ffffff
        54[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not, and<br />records approvals.</div>")]
        style 54 fill:#162436,stroke:#0f1925,color:#ffffff
        55["<div style='font-weight: bold'>Artefact registry</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo packages]</div><div style='font-size: 80%; margin-top:10px'>Holds signed images and<br />policy bundles.</div>"]
        style 55 fill:#1d4ed8,stroke:#143697,color:#ffffff
        56["<div style='font-weight: bold'>Build and test runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Check proposed changes and<br />build artefacts. Cannot<br />deploy.</div>"]
        style 56 fill:#1d4ed8,stroke:#143697,color:#ffffff
        57["<div style='font-weight: bold'>Deploy runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Apply approved versions to<br />devices and clouds. Run no<br />unreviewed code.</div>"]
        style 57 fill:#1d4ed8,stroke:#143697,color:#ffffff
        58["<div style='font-weight: bold'>Network validation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Batfish]</div><div style='font-size: 80%; margin-top:10px'>Checks reachability and<br />shadowed rules before<br />deployment.</div>"]
        style 58 fill:#1d4ed8,stroke:#143697,color:#ffffff
        59["<div style='font-weight: bold'>Host and device deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Ansible]</div><div style='font-size: 80%; margin-top:10px'>Applies configuration to<br />devices, and to hosts without<br />Kairos.</div>"]
        style 59 fill:#1d4ed8,stroke:#143697,color:#ffffff
        60["<div style='font-weight: bold'>Cloud deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTofu]</div><div style='font-size: 80%; margin-top:10px'>Applies cloud networks,<br />security groups and virtual<br />machines.</div>"]
        style 60 fill:#1d4ed8,stroke:#143697,color:#ffffff
        61["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 61 fill:#1d4ed8,stroke:#143697,color:#ffffff
        62["<div style='font-weight: bold'>Temporary seed</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo, Forgejo Runner, OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Builds and signs the first<br />images outside the zones, and<br />is then destroyed.</div>"]
        style 62 fill:#1d4ed8,stroke:#143697,color:#ffffff
        63["<div style='font-weight: bold'>Resilience tests</div><div style='font-size: 70%; margin-top: 0px'>[Container: Atomic Red Team, Chaos Mesh]</div><div style='font-size: 80%; margin-top:10px'>Try known techniques and<br />remove parts. Test<br />environment only.</div>"]
        style 63 fill:#1d4ed8,stroke:#143697,color:#ffffff
        64["<div style='font-weight: bold'>Autonomous attacker</div><div style='font-size: 70%; margin-top: 0px'>[Container: ARTEX, Strix]</div><div style='font-size: 80%; margin-top:10px'>Looks for ways in that nobody<br />listed. Closed range only.</div>"]
        style 64 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    49-. "<div>Notifies, when intent changes</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->50
    50-. "<div>Reads intent from</div><div style='font-size: 70%'>[REST or GraphQL]</div>" .->49
    50-. "<div>Opens a pull request in</div><div style='font-size: 70%'>[HTTPS]</div>" .->54
    54-. "<div>Hands proposed changes to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->56
    56-. "<div>Tests rendered configuration<br />with</div><div style='font-size: 70%'>[API]</div>" .->58
    56-. "<div>Stores signed artefacts in</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->55
    54-. "<div>Hands approved versions to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->57
    57-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->59
    57-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->60
    59-. "<div>Configures</div><div style='font-size: 70%'>[SSH, NETCONF]</div>" .->6
    59-. "<div>Configures, and compares<br />daily</div><div style='font-size: 70%'>[HTTPS]</div>" .->28
    49-. "<div>Compares intended with actual<br />configuration of</div><div style='font-size: 70%'>[SSH, NETCONF]</div>" .->6
    60-. "<div>Provisions</div><div style='font-size: 70%'>[Cloud APIs]</div>" .->7
    61-. "<div>Pulls and verifies signed<br />policy from</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->55
    62-. "<div>Hands over all definitions,<br />with their history, to</div><div style='font-size: 70%'>[Git, HTTPS]</div>" .->54
    61-. "<div>Schedules</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->63
    60-. "<div>Creates and destroys the host<br />of</div><div style='font-size: 70%'>[Cloud or hypervisor API]</div>" .->64
    63-. "<div>Attacks a test copy of</div><div style='font-size: 70%'>[Various]</div>" .->5
    64-. "<div>Attacks an invented copy of</div><div style='font-size: 70%'>[Various]</div>" .->5
    2-. "<div>Changes network intent in</div><div style='font-size: 70%'>[HTTPS]</div>" .->49
    2-. "<div>Changes policy in</div><div style='font-size: 70%'>[Git, HTTPS]</div>" .->54
    3-. "<div>Approves changes in</div><div style='font-size: 70%'>[HTTPS]</div>" .->54

  end
```

<!-- /c4:IntentLayer -->

Note the two kinds of runners. The ones that test unapproved changes cannot deploy.

The **temporary seed** exists only at the start, and after a disaster. It makes the first images, hands everything over to Git, and is destroyed ([ADR-0023](../adr/0023-start-from-a-temporary-seed-and-rebuild-from-it.md)).

The **resilience tests** and the **autonomous attacker** touch copies of the workloads only: the first in the test environment, the second in a closed range ([section 7.6](07-deployment-view.md#76-where-the-tests-run)). More: [Intent](../layers/intent.md).

### All parts together

This is the complete picture. It is dense, and meant for looking things up.

<details>
<summary>Show every part and connection</summary>

<!-- c4:Containers -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Container View: KINETIC"]
    style diagram fill:#ffffff,stroke:#ffffff

    1["<div style='font-weight: bold'>User</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Uses the protected<br />applications.</div>"]
    style 1 fill:#162436,stroke:#0f1925,color:#ffffff
    2["<div style='font-weight: bold'>Engineer</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Proposes changes to policy,<br />network intent and code.</div>"]
    style 2 fill:#162436,stroke:#0f1925,color:#ffffff
    3["<div style='font-weight: bold'>Approver</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Reviews and approves changes.<br />Not the person who proposed<br />them.</div>"]
    style 3 fill:#162436,stroke:#0f1925,color:#ffffff
    4["<div style='font-weight: bold'>Security analyst</div><div style='font-size: 70%; margin-top: 0px'>[Person]</div><div style='font-size: 80%; margin-top:10px'>Receives alerts and leads the<br />response.</div>"]
    style 4 fill:#162436,stroke:#0f1925,color:#ffffff
    5["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
    style 5 fill:#475569,stroke:#313b49,color:#ffffff
    6["<div style='font-weight: bold'>Network devices</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Switches, routers and other<br />firewalls that KINETIC<br />configures.</div>"]
    style 6 fill:#475569,stroke:#313b49,color:#ffffff
    7["<div style='font-weight: bold'>Cloud platforms</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Networks, security groups and<br />accounts that KINETIC<br />provisions.</div>"]
    style 7 fill:#475569,stroke:#313b49,color:#ffffff
    8["<div style='font-weight: bold'>External services</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Named destinations that<br />workloads may reach.</div>"]
    style 8 fill:#475569,stroke:#313b49,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph group1 ["1. Edge"]
        style group1 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        10["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
        style 10 fill:#1d4ed8,stroke:#143697,color:#ffffff
        11["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
        style 11 fill:#1d4ed8,stroke:#143697,color:#ffffff
        12["<div style='font-weight: bold'>Private access</div><div style='font-size: 70%; margin-top: 0px'>[Container: NetBird]</div><div style='font-size: 80%; margin-top:10px'>The only path to management<br />interfaces.</div>"]
        style 12 fill:#1d4ed8,stroke:#143697,color:#ffffff
        13["<div style='font-weight: bold'>Outbound proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Lets each workload reach its<br />own named destinations only.</div>"]
        style 13 fill:#1d4ed8,stroke:#143697,color:#ffffff
        14["<div style='font-weight: bold'>Network access control</div><div style='font-size: 70%; margin-top: 0px'>[Container: FreeRADIUS]</div><div style='font-size: 80%; margin-top:10px'>Admits wired and wireless<br />clients.</div>"]
        style 14 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group2 ["2. Identity"]
        style group2 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        15["<div style='font-weight: bold'>SPIRE root server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Holds the root of trust and<br />certifies one server per<br />cluster.</div>"]
        style 15 fill:#1d4ed8,stroke:#143697,color:#ffffff
        16["<div style='font-weight: bold'>SPIRE cluster server</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE, Controller Manager]</div><div style='font-size: 80%; margin-top:10px'>Issues short-lived identities<br />in its own cluster.</div>"]
        style 16 fill:#1d4ed8,stroke:#143697,color:#ffffff
        17["<div style='font-weight: bold'>SPIRE agent</div><div style='font-size: 70%; margin-top: 0px'>[Container: SPIRE]</div><div style='font-size: 80%; margin-top:10px'>Proves node and workload, and<br />delivers identities locally.</div>"]
        style 17 fill:#1d4ed8,stroke:#143697,color:#ffffff
        18["<div style='font-weight: bold'>Secrets store</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Holds secrets that an<br />identity cannot replace, and<br />signs images.</div>"]
        style 18 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group3 ["3. Control"]
        style group3 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        19["<div style='font-weight: bold'>Service proxy</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Mutual TLS, tokens and<br />decisions, where a call<br />crosses a cluster border.</div>"]
        style 19 fill:#1d4ed8,stroke:#143697,color:#ffffff
        25["<div style='font-weight: bold'>Service mesh</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, Envoy]</div><div style='font-size: 80%; margin-top:10px'>Checks calls inside a<br />cluster, once on every node.</div>"]
        style 25 fill:#1d4ed8,stroke:#143697,color:#ffffff
        26["<div style='font-weight: bold'>Policy engine</div><div style='font-size: 70%; margin-top: 0px'>[Container: Open Policy Agent]</div><div style='font-size: 80%; margin-top:10px'>Decides requests that depend<br />on users or data.</div>"]
        style 26 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group4 ["4. Network"]
        style group4 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        27["<div style='font-weight: bold'>Cluster network</div><div style='font-size: 70%; margin-top: 0px'>[Container: Cilium, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Default deny at L3/L4, and<br />encryption between nodes.</div>"]
        style 27 fill:#1d4ed8,stroke:#143697,color:#ffffff
        28["<div style='font-weight: bold'>Zone firewall</div><div style='font-size: 70%; margin-top: 0px'>[Container: OPNsense]</div><div style='font-size: 80%; margin-top:10px'>Refuses every connection<br />between zones that is not<br />listed.</div>"]
        style 28 fill:#1d4ed8,stroke:#143697,color:#ffffff
        29["<div style='font-weight: bold'>Attack detection</div><div style='font-size: 70%; margin-top: 0px'>[Container: Suricata, on the firewall]</div><div style='font-size: 80%; margin-top:10px'>Compares chosen traffic at<br />the zone borders with known<br />attack patterns.</div>"]
        style 29 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group5 ["5. Kernel"]
        style group5 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        30["<div style='font-weight: bold'>Build checks</div><div style='font-size: 70%; margin-top: 0px'>[Container: Gitleaks, Trivy, cosign]</div><div style='font-size: 80%; margin-top:10px'>Find secrets and<br />vulnerabilities, and request<br />signatures.</div>"]
        style 30 fill:#1d4ed8,stroke:#143697,color:#ffffff
        31["<div style='font-weight: bold'>Admission control</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kyverno]</div><div style='font-size: 80%; margin-top:10px'>Refuses unsigned images and<br />unsafe settings.</div>"]
        style 31 fill:#1d4ed8,stroke:#143697,color:#ffffff
        32["<div style='font-weight: bold'>Runtime enforcement</div><div style='font-size: 70%; margin-top: 0px'>[Container: Tetragon, eBPF]</div><div style='font-size: 80%; margin-top:10px'>Watches and blocks processes,<br />files and connections.</div>"]
        style 32 fill:#1d4ed8,stroke:#143697,color:#ffffff
        33["<div style='font-weight: bold'>Host image</div><div style='font-size: 70%; margin-top: 0px'>[Container: Kairos, SELinux or AppArmor]</div><div style='font-size: 80%; margin-top:10px'>Immutable operating system of<br />virtual machines and cluster<br />nodes. Replaced, not changed.<br />Limits every program.</div>"]
        style 33 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group6 ["6. Telemetry"]
        style group6 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        34["<div style='font-weight: bold'>Network sensor</div><div style='font-size: 70%; margin-top: 0px'>[Container: Zeek]</div><div style='font-size: 80%; margin-top:10px'>Records metadata at zone<br />boundaries.</div>"]
        style 34 fill:#1d4ed8,stroke:#143697,color:#ffffff
        35["<div style='font-weight: bold'>Flow observer</div><div style='font-size: 70%; margin-top: 0px'>[Container: Hubble]</div><div style='font-size: 80%; margin-top:10px'>Records flows between<br />workloads.</div>"]
        style 35 fill:#1d4ed8,stroke:#143697,color:#ffffff
        36["<div style='font-weight: bold'>Telemetry collector</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTelemetry Collector]</div><div style='font-size: 80%; margin-top:10px'>Reads logs and metrics on<br />every node, removes secrets<br />and sends the rest on.</div>"]
        style 36 fill:#1d4ed8,stroke:#143697,color:#ffffff
        37["<div style='font-weight: bold'>Telemetry sender</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Proves to the Telemetry zone<br />which node is calling.</div>"]
        style 37 fill:#1d4ed8,stroke:#143697,color:#ffffff
        38["<div style='font-weight: bold'>Telemetry entrance</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy]</div><div style='font-size: 80%; margin-top:10px'>Accepts listed senders only,<br />and records refusals.</div>"]
        style 38 fill:#1d4ed8,stroke:#143697,color:#ffffff
        39["<div style='font-weight: bold'>Telemetry gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTelemetry Collector]</div><div style='font-size: 80%; margin-top:10px'>Receives accepted events, and<br />passes them on to the stores.</div>"]
        style 39 fill:#1d4ed8,stroke:#143697,color:#ffffff
        40["<div style='font-weight: bold'>Metrics store</div><div style='font-size: 70%; margin-top: 0px'>[Container: VictoriaMetrics]</div><div style='font-size: 80%; margin-top:10px'>Keeps numbers over time.</div>"]
        style 40 fill:#1d4ed8,stroke:#143697,color:#ffffff
        41["<div style='font-weight: bold'>Log store</div><div style='font-size: 70%; margin-top: 0px'>[Container: VictoriaLogs]</div><div style='font-size: 80%; margin-top:10px'>Keeps every event, and lets<br />no sender or reader delete<br />one.</div>"]
        style 41 fill:#1d4ed8,stroke:#143697,color:#ffffff
        42["<div style='font-weight: bold'>Alert rules</div><div style='font-size: 70%; margin-top: 0px'>[Container: vmalert]</div><div style='font-size: 80%; margin-top:10px'>Asks both stores the<br />questions in the alert rules,<br />and reports what is wrong.</div>"]
        style 42 fill:#1d4ed8,stroke:#143697,color:#ffffff
        43["<div style='font-weight: bold'>Alert routing</div><div style='font-size: 70%; margin-top: 0px'>[Container: Alertmanager]</div><div style='font-size: 80%; margin-top:10px'>Groups alerts, drops repeats<br />and chooses who is told.</div>"]
        style 43 fill:#1d4ed8,stroke:#143697,color:#ffffff
        44["<div style='font-weight: bold'>Dashboards</div><div style='font-size: 70%; margin-top: 0px'>[Container: Perses]</div><div style='font-size: 80%; margin-top:10px'>Reads both stores and draws<br />dashboards. Raises no alerts.</div>"]
        style 44 fill:#1d4ed8,stroke:#143697,color:#ffffff
        45["<div style='font-weight: bold'>Event correlation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Wazuh]</div><div style='font-size: 80%; margin-top:10px'>Joins security events into<br />one story, where needed.</div>"]
        style 45 fill:#1d4ed8,stroke:#143697,color:#ffffff
        46["<div style='font-weight: bold'>Alert push</div><div style='font-size: 70%; margin-top: 0px'>[Container: ntfy, own server]</div><div style='font-size: 80%; margin-top:10px'>Shows alerts on the phones of<br />people.</div>"]
        style 46 fill:#1d4ed8,stroke:#143697,color:#ffffff
        47["<div style='font-weight: bold'>Team messages</div><div style='font-size: 70%; margin-top: 0px'>[Container: Mattermost]</div><div style='font-size: 80%; margin-top:10px'>Brings correlated alerts and<br />approvals to people.</div>"]
        style 47 fill:#1d4ed8,stroke:#143697,color:#ffffff
        48["<div style='font-weight: bold'>Backup store</div><div style='font-size: 70%; margin-top: 0px'>[Container: restic, append-only]</div><div style='font-size: 80%; margin-top:10px'>Accepts new copies, and lets<br />no sender delete old ones.</div>"]
        style 48 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      subgraph group7 ["7. Intent"]
        style group7 fill:#ffffff,stroke:#475569,color:#475569,stroke-dasharray:5

        49[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
        style 49 fill:#162436,stroke:#0f1925,color:#ffffff
        50["<div style='font-weight: bold'>Intent exporter</div><div style='font-size: 70%; margin-top: 0px'>[Container: Rust, not written yet]</div><div style='font-size: 80%; margin-top:10px'>Turns saved network intent<br />into a reviewable, fixed<br />version.</div>"]
        style 50 fill:#0f766e,stroke:#0a524d,color:#ffffff
        54[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not, and<br />records approvals.</div>")]
        style 54 fill:#162436,stroke:#0f1925,color:#ffffff
        55["<div style='font-weight: bold'>Artefact registry</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo packages]</div><div style='font-size: 80%; margin-top:10px'>Holds signed images and<br />policy bundles.</div>"]
        style 55 fill:#1d4ed8,stroke:#143697,color:#ffffff
        56["<div style='font-weight: bold'>Build and test runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Check proposed changes and<br />build artefacts. Cannot<br />deploy.</div>"]
        style 56 fill:#1d4ed8,stroke:#143697,color:#ffffff
        57["<div style='font-weight: bold'>Deploy runners</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo Runner]</div><div style='font-size: 80%; margin-top:10px'>Apply approved versions to<br />devices and clouds. Run no<br />unreviewed code.</div>"]
        style 57 fill:#1d4ed8,stroke:#143697,color:#ffffff
        58["<div style='font-weight: bold'>Network validation</div><div style='font-size: 70%; margin-top: 0px'>[Container: Batfish]</div><div style='font-size: 80%; margin-top:10px'>Checks reachability and<br />shadowed rules before<br />deployment.</div>"]
        style 58 fill:#1d4ed8,stroke:#143697,color:#ffffff
        59["<div style='font-weight: bold'>Host and device deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Ansible]</div><div style='font-size: 80%; margin-top:10px'>Applies configuration to<br />devices, and to hosts without<br />Kairos.</div>"]
        style 59 fill:#1d4ed8,stroke:#143697,color:#ffffff
        60["<div style='font-weight: bold'>Cloud deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: OpenTofu]</div><div style='font-size: 80%; margin-top:10px'>Applies cloud networks,<br />security groups and virtual<br />machines.</div>"]
        style 60 fill:#1d4ed8,stroke:#143697,color:#ffffff
        61["<div style='font-weight: bold'>Cluster deployment</div><div style='font-size: 70%; margin-top: 0px'>[Container: Flux]</div><div style='font-size: 80%; margin-top:10px'>Pulls signed policy into its<br />own cluster and corrects<br />drift.</div>"]
        style 61 fill:#1d4ed8,stroke:#143697,color:#ffffff
        62["<div style='font-weight: bold'>Temporary seed</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo, Forgejo Runner, OpenBao]</div><div style='font-size: 80%; margin-top:10px'>Builds and signs the first<br />images outside the zones, and<br />is then destroyed.</div>"]
        style 62 fill:#1d4ed8,stroke:#143697,color:#ffffff
        63["<div style='font-weight: bold'>Resilience tests</div><div style='font-size: 70%; margin-top: 0px'>[Container: Atomic Red Team, Chaos Mesh]</div><div style='font-size: 80%; margin-top:10px'>Try known techniques and<br />remove parts. Test<br />environment only.</div>"]
        style 63 fill:#1d4ed8,stroke:#143697,color:#ffffff
        64["<div style='font-weight: bold'>Autonomous attacker</div><div style='font-size: 70%; margin-top: 0px'>[Container: ARTEX, Strix]</div><div style='font-size: 80%; margin-top:10px'>Looks for ways in that nobody<br />listed. Closed range only.</div>"]
        style 64 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

    end

    12-. "<div>Gives administrators access<br />to</div><div style='font-size: 70%'>[WireGuard]</div>" .->49
    12-. "<div>Gives administrators access<br />to</div><div style='font-size: 70%'>[WireGuard]</div>" .->54
    12-. "<div>Verifies administrators with</div><div style='font-size: 70%'>[OIDC]</div>" .->11
    49-. "<div>Notifies, when intent changes</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->50
    50-. "<div>Reads intent from</div><div style='font-size: 70%'>[REST or GraphQL]</div>" .->49
    50-. "<div>Opens a pull request in</div><div style='font-size: 70%'>[HTTPS]</div>" .->54
    54-. "<div>Hands proposed changes to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->56
    56-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->30
    56-. "<div>Tests rendered configuration<br />with</div><div style='font-size: 70%'>[API]</div>" .->58
    56-. "<div>Stores signed artefacts in</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->55
    30-. "<div>Asks for signatures from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    54-. "<div>Hands approved versions to</div><div style='font-size: 70%'>[HTTPS, polled by the runner]</div>" .->57
    57-. "<div>Gets short-lived credentials<br />from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    57-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->59
    57-. "<div>Runs</div><div style='font-size: 70%'>[CLI]</div>" .->60
    49-. "<div>Reads device credentials at<br />run time from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    56-. "<div>Builds</div><div style='font-size: 70%'>[OCI image]</div>" .->33
    60-. "<div>Creates virtual machines from</div><div style='font-size: 70%'>[Cloud or hypervisor API]</div>" .->33
    59-. "<div>Configures</div><div style='font-size: 70%'>[SSH, NETCONF]</div>" .->6
    59-. "<div>Configures, and compares<br />daily</div><div style='font-size: 70%'>[HTTPS]</div>" .->28
    59-. "<div>Applies attack patterns and<br />exceptions to</div><div style='font-size: 70%'>[HTTPS]</div>" .->29
    49-. "<div>Compares intended with actual<br />configuration of</div><div style='font-size: 70%'>[SSH, NETCONF]</div>" .->6
    60-. "<div>Provisions</div><div style='font-size: 70%'>[Cloud APIs]</div>" .->7
    61-. "<div>Pulls and verifies signed<br />policy from</div><div style='font-size: 70%'>[OCI, HTTPS]</div>" .->55
    61-. "<div>Applies network policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->27
    61-. "<div>Applies runtime policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->32
    61-. "<div>Applies admission policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->31
    61-. "<div>Applies routes and WAF rules<br />to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->10
    61-. "<div>Applies the service allowlist<br />to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->19
    61-. "<div>Applies HTTP rules to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->25
    61-. "<div>Applies allowed destinations<br />to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->13
    61-. "<div>Applies request policy to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->26
    61-. "<div>Applies workload<br />registrations to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->16
    61-. "<div>Upgrades cluster nodes to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->33
    62-. "<div>Builds and signs the first<br />version of</div><div style='font-size: 70%'>[OCI image]</div>" .->33
    62-. "<div>Hands over all definitions,<br />with their history, to</div><div style='font-size: 70%'>[Git, HTTPS]</div>" .->54
    61-. "<div>Schedules</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->63
    60-. "<div>Creates and destroys the host<br />of</div><div style='font-size: 70%'>[Cloud or hypervisor API]</div>" .->64
    63-. "<div>Attacks a test copy of</div><div style='font-size: 70%'>[Various]</div>" .->5
    64-. "<div>Attacks an invented copy of</div><div style='font-size: 70%'>[Various]</div>" .->5
    35-. "<div>Reads flows from</div><div style='font-size: 70%'>[gRPC]</div>" .->27
    35-. "<div>Writes flows for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    32-. "<div>Writes events for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    33-. "<div>Writes refusals of SELinux or<br />AppArmor for</div><div style='font-size: 70%'>[Audit log, local file]</div>" .->36
    10-. "<div>Writes WAF events for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    13-. "<div>Writes refused destinations<br />for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    11-. "<div>Writes sign-in events for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    19-. "<div>Writes refused calls for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    14-. "<div>Writes admission decisions<br />for</div><div style='font-size: 70%'>[Local file]</div>" .->36
    26-. "<div>Writes decisions for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->36
    28-. "<div>Sends refused connections to</div><div style='font-size: 70%'>[Syslog, TLS]</div>" .->38
    29-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Syslog, TLS]</div>" .->38
    34-. "<div>Writes metadata for</div><div style='font-size: 70%'>[JSON, local file]</div>" .->39
    36-. "<div>Collects metrics from</div><div style='font-size: 70%'>[HTTP]</div>" .->32
    36-. "<div>Collects metrics from</div><div style='font-size: 70%'>[HTTP]</div>" .->27
    36-. "<div>Passes logs and metrics to</div><div style='font-size: 70%'>[OTLP, local]</div>" .->37
    37-. "<div>Sends logs and metrics to</div><div style='font-size: 70%'>[OTLP, mTLS]</div>" .->38
    38-. "<div>Passes accepted events to</div><div style='font-size: 70%'>[OTLP, local]</div>" .->39
    60-. "<div>Creates the machine and<br />places the certificate of</div><div style='font-size: 70%'>[Cloud or hypervisor API]</div>" .->38
    39-. "<div>Writes metrics to</div><div style='font-size: 70%'>[OTLP, HTTPS]</div>" .->40
    39-. "<div>Writes logs and events to</div><div style='font-size: 70%'>[OTLP, HTTPS]</div>" .->41
    39-. "<div>Hands security events to</div><div style='font-size: 70%'>[JSON, local file]</div>" .->45
    44-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->40
    44-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->41
    42-. "<div>Queries, and keeps the state<br />of alerts in</div><div style='font-size: 70%'>[HTTPS]</div>" .->40
    42-. "<div>Queries</div><div style='font-size: 70%'>[HTTPS]</div>" .->41
    42-. "<div>Reports alerts to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->43
    43-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->46
    46-. "<div>Asks to wake iPhones through,<br />without the text</div><div style='font-size: 70%'>[HTTPS]</div>" .->13
    61-. "<div>Applies configuration to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->36
    61-. "<div>Applies configuration to</div><div style='font-size: 70%'>[Kubernetes API]</div>" .->37
    45-. "<div>Sends alerts to</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->47
    49-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->48
    18-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->48
    54-. "<div>Sends copies to</div><div style='font-size: 70%'>[HTTPS]</div>" .->48
    1-. "<div>Uses applications through</div><div style='font-size: 70%'>[HTTPS]</div>" .->10
    2-. "<div>Connects through</div><div style='font-size: 70%'>[WireGuard]</div>" .->12
    2-. "<div>Changes network intent in</div><div style='font-size: 70%'>[HTTPS]</div>" .->49
    2-. "<div>Changes policy in</div><div style='font-size: 70%'>[Git, HTTPS]</div>" .->54
    3-. "<div>Approves changes in</div><div style='font-size: 70%'>[HTTPS]</div>" .->54
    46-. "<div>Notifies</div><div style='font-size: 70%'>[HTTPS]</div>" .->4
    47-. "<div>Notifies</div><div style='font-size: 70%'>[HTTPS]</div>" .->4
    5-. "<div>Call the outside through</div><div style='font-size: 70%'>[HTTP, local]</div>" .->19
    5-. "<div>Call services in the same<br />cluster through</div><div style='font-size: 70%'>[HTTP]</div>" .->25
    34-. "<div>Receives mirrored traffic<br />from</div><div style='font-size: 70%'>[Port mirror]</div>" .->6
    10-. "<div>Passes sign-ins to</div><div style='font-size: 70%'>[OIDC]</div>" .->11
    10-. "<div>Forwards accepted requests to</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->19
    19-. "<div>Asks for a decision from</div><div style='font-size: 70%'>[gRPC, ext_authz]</div>" .->26
    19-. "<div>Passes allowed requests to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->5
    19-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    10-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    13-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    19-. "<div>Gets the keys that check user<br />tokens from</div><div style='font-size: 70%'>[HTTPS]</div>" .->11
    37-. "<div>Gets certificates from</div><div style='font-size: 70%'>[SDS, Unix socket]</div>" .->17
    5-. "<div>Read their own secrets from</div><div style='font-size: 70%'>[HTTPS]</div>" .->18
    17-. "<div>Attests to and gets<br />identities from</div><div style='font-size: 70%'>[gRPC]</div>" .->16
    16-. "<div>Gets its signing certificate<br />from</div><div style='font-size: 70%'>[gRPC]</div>" .->15
    32-. "<div>Watches and blocks processes<br />in</div><div style='font-size: 70%'>[eBPF]</div>" .->5
    27-. "<div>Limits connections of</div><div style='font-size: 70%'>[eBPF]</div>" .->5
    27-. "<div>Hands calls with HTTP rules<br />to</div><div style='font-size: 70%'>[eBPF]</div>" .->25
    25-. "<div>Passes allowed calls to</div><div style='font-size: 70%'>[HTTP]</div>" .->5
    31-. "<div>Admits or refuses</div><div style='font-size: 70%'>[Admission webhook]</div>" .->5
    33-. "<div>Runs and limits</div><div style='font-size: 70%'>[Linux, SELinux or AppArmor]</div>" .->5
    19-. "<div>Sends outbound calls through</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->13
    13-. "<div>Forwards allowed traffic to</div><div style='font-size: 70%'>[HTTPS]</div>" .->8
    14-. "<div>Admits clients on</div><div style='font-size: 70%'>[RADIUS]</div>" .->6
    28-. "<div>Sends chosen traffic through</div><div style='font-size: 70%'>[Divert socket, local]</div>" .->29
    28-. "<div>Gets updates and attack<br />patterns through</div><div style='font-size: 70%'>[HTTPS]</div>" .->13

  end
```

<!-- /c4:Containers -->

</details>

## 5.3 Inside the service proxy

This is one level deeper. The service proxy stands beside a service that is called from outside its cluster, or that needs decisions about users. It asks four questions in a fixed order, and the first "no" ends the request. The cheap checks come first.

<!-- c4:ProxyComponents -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Component View: KINETIC - Service proxy"]
    style diagram fill:#ffffff,stroke:#ffffff

    5["<div style='font-weight: bold'>Protected workloads</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>The applications and data<br />that KINETIC protects.</div>"]
    style 5 fill:#475569,stroke:#313b49,color:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph 19 ["Service proxy"]
        style 19 fill:#ffffff,stroke:#143697,color:#143697

        20["<div style='font-weight: bold'>TLS listener</div><div style='font-size: 70%; margin-top: 0px'>[Component: Envoy TLS transport]</div><div style='font-size: 80%; margin-top:10px'>Accepts only callers with a<br />valid certificate from the<br />trust domain.</div>"]
        style 20 fill:#1d4ed8,stroke:#143697,color:#ffffff
        21["<div style='font-weight: bold'>Token check</div><div style='font-size: 70%; margin-top: 0px'>[Component: Envoy JWT filter]</div><div style='font-size: 80%; margin-top:10px'>Refuses missing, expired or<br />forged user tokens.</div>"]
        style 21 fill:#1d4ed8,stroke:#143697,color:#ffffff
        22["<div style='font-weight: bold'>Service allowlist</div><div style='font-size: 70%; margin-top: 0px'>[Component: Envoy RBAC filter]</div><div style='font-size: 80%; margin-top:10px'>Refuses services that are not<br />on the list.</div>"]
        style 22 fill:#1d4ed8,stroke:#143697,color:#ffffff
        23["<div style='font-weight: bold'>Decision request</div><div style='font-size: 70%; margin-top: 0px'>[Component: Envoy ext_authz filter]</div><div style='font-size: 80%; margin-top:10px'>Asks the policy engine, and<br />refuses if it does not<br />answer.</div>"]
        style 23 fill:#1d4ed8,stroke:#143697,color:#ffffff
        24["<div style='font-weight: bold'>Router</div><div style='font-size: 70%; margin-top: 0px'>[Component: Envoy router]</div><div style='font-size: 80%; margin-top:10px'>Passes the request to the<br />application on the same host.</div>"]
        style 24 fill:#1d4ed8,stroke:#143697,color:#ffffff
      end

      10["<div style='font-weight: bold'>Edge gateway</div><div style='font-size: 70%; margin-top: 0px'>[Container: Envoy, Coraza]</div><div style='font-size: 80%; margin-top:10px'>Terminates TLS, filters<br />requests and limits rates.</div>"]
      style 10 fill:#1d4ed8,stroke:#143697,color:#ffffff
      11["<div style='font-weight: bold'>Identity provider</div><div style='font-size: 70%; margin-top: 0px'>[Container: Keycloak]</div><div style='font-size: 80%; margin-top:10px'>Signs users in with<br />phishing-resistant methods.</div>"]
      style 11 fill:#1d4ed8,stroke:#143697,color:#ffffff
      26["<div style='font-weight: bold'>Policy engine</div><div style='font-size: 70%; margin-top: 0px'>[Container: Open Policy Agent]</div><div style='font-size: 80%; margin-top:10px'>Decides requests that depend<br />on users or data.</div>"]
      style 26 fill:#1d4ed8,stroke:#143697,color:#ffffff
    end

    10-. "<div>Forwards accepted requests to</div><div style='font-size: 70%'>[HTTPS, mTLS]</div>" .->20
    20-. "<div>Then</div><div style='font-size: 70%'>[In process]</div>" .->21
    21-. "<div>Then</div><div style='font-size: 70%'>[In process]</div>" .->22
    22-. "<div>Then</div><div style='font-size: 70%'>[In process]</div>" .->23
    23-. "<div>Asks for a decision from</div><div style='font-size: 70%'>[gRPC, ext_authz]</div>" .->26
    23-. "<div>Then</div><div style='font-size: 70%'>[In process]</div>" .->24
    24-. "<div>Passes allowed requests to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->5
    21-. "<div>Gets the keys that check user<br />tokens from</div><div style='font-size: 70%'>[HTTPS]</div>" .->11

  end
```

<!-- /c4:ProxyComponents -->

| Check | Question | Example of a refusal |
| :-- | :-- | :-- |
| TLS listener | Is this a service we know at all? | No certificate, or one from the test environment |
| Token check | Is the user's sign-in real and still valid? | A **token** (a signed note that says who the user is) that expired |
| Service allowlist | Is this service on the list? | The newsletter service calls payments |
| Decision request | May this user do this, now, to this item? | Another customer's invoice |

## 5.4 Our own code: the intent exporter

**Designed, not written.** It is the only program that KINETIC adds to the controls.

**Why it is needed.** Nautobot tells others that something changed at the moment it is *saved*, which is before anyone has approved it. If the pipeline then read the live data, it could deploy a rule that nobody has seen. Something must freeze a version, and put it in front of a person.

<!-- c4:ExporterComponents -->

```mermaid
%%{init: {"theme": "default"}}%%
graph LR
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["Component View: KINETIC - Intent exporter"]
    style diagram fill:#ffffff,stroke:#ffffff

    subgraph 9 ["KINETIC"]
      style 9 fill:#ffffff,stroke:#143697,color:#143697

      subgraph 50 ["Intent exporter"]
        style 50 fill:#ffffff,stroke:#0a524d,color:#0a524d

        51["<div style='font-weight: bold'>Reader</div><div style='font-size: 70%; margin-top: 0px'>[Component: Rust]</div><div style='font-size: 80%; margin-top:10px'>Reads the intent and<br />generated rules from<br />Nautobot.</div>"]
        style 51 fill:#0f766e,stroke:#0a524d,color:#ffffff
        52["<div style='font-weight: bold'>Rule checker</div><div style='font-size: 70%; margin-top: 0px'>[Component: Rust]</div><div style='font-size: 80%; margin-top:10px'>Refuses rules without an<br />owner or a reason.</div>"]
        style 52 fill:#0f766e,stroke:#0a524d,color:#ffffff
        53["<div style='font-weight: bold'>Proposer</div><div style='font-size: 70%; margin-top: 0px'>[Component: Rust]</div><div style='font-size: 80%; margin-top:10px'>Writes a fixed version and<br />opens a pull request.</div>"]
        style 53 fill:#0f766e,stroke:#0a524d,color:#ffffff
      end

      49[("<div style='font-weight: bold'>Network source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Nautobot, Firewall Models, Golden Config]</div><div style='font-size: 80%; margin-top:10px'>Owns sites, devices, prefixes<br />and L4 firewall intent, and<br />reports drift.</div>")]
      style 49 fill:#162436,stroke:#0f1925,color:#ffffff
      54[("<div style='font-weight: bold'>Policy source of truth</div><div style='font-size: 70%; margin-top: 0px'>[Container: Forgejo]</div><div style='font-size: 80%; margin-top:10px'>Owns all policy and code that<br />Nautobot does not, and<br />records approvals.</div>")]
      style 54 fill:#162436,stroke:#0f1925,color:#ffffff
    end

    49-. "<div>Notifies, when intent changes</div><div style='font-size: 70%'>[Webhook, HTTPS]</div>" .->51
    51-. "<div>Reads intent from</div><div style='font-size: 70%'>[REST or GraphQL]</div>" .->49
    51-. "<div>Passes intent to</div><div style='font-size: 70%'>[In process]</div>" .->52
    52-. "<div>Passes checked intent to</div><div style='font-size: 70%'>[In process]</div>" .->53
    53-. "<div>Opens a pull request in</div><div style='font-size: 70%'>[HTTPS]</div>" .->54

  end
```

<!-- /c4:ExporterComponents -->

| It does | It does not |
| :-- | :-- |
| Read intent with an account that can only read | Write to Nautobot |
| Refuse rules without an owner or a reason (NET-05) | Judge whether a rule is wise |
| Write the same input always as the same text, so that a comparison shows only real changes | Deploy anything |
| Open a pull request | Approve one |

If it fails, no new network change is proposed. Nothing that is in force changes.

**Not verified:** that Nautobot's interface gives everything that is needed from Rust. This is risk R11.

The only code that exists today is `xtask`, which checks this repository.
