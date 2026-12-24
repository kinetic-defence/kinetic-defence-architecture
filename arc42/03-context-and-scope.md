---
type: architecture
scope: Architecture
subject: "arc42 section 3: the people and systems around KINETIC, and what is out of scope"
artifact: arc42-03-context-and-scope
status: draft
owner: "@atterdag"
concepts: [arc42, c4, scope]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 3. Context and scope

Part of the [arc42 documentation](README.md).

This section shows what is outside KINETIC and how it connects.

## 3.1 System context

The diagram shows KINETIC as one box, with the people who use it and the systems around it.

<!-- c4:Context -->

```mermaid
%%{init: {"theme": "default"}}%%
graph TB
  linkStyle default fill:#ffffff

  subgraph diagram ["System Context View: KINETIC"]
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
    9["<div style='font-weight: bold'>KINETIC</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Verifies, limits, watches and<br />governs access to the<br />protected workloads.</div>"]
    style 9 fill:#2f5d8a,stroke:#204160,color:#ffffff

    9-. "<div>Watches and blocks processes<br />in</div><div style='font-size: 70%'>[eBPF]</div>" .->5
    9-. "<div>Forwards allowed traffic to</div><div style='font-size: 70%'>[HTTPS]</div>" .->8
    9-. "<div>Admits clients on</div><div style='font-size: 70%'>[RADIUS]</div>" .->6
    9-. "<div>Provisions</div><div style='font-size: 70%'>[Cloud APIs]</div>" .->7
    1-. "<div>Uses applications through</div><div style='font-size: 70%'>[HTTPS]</div>" .->9
    2-. "<div>Connects through</div><div style='font-size: 70%'>[WireGuard]</div>" .->9
    3-. "<div>Approves deployments in</div><div style='font-size: 70%'>[HTTPS]</div>" .->9
    9-. "<div>Notifies</div><div style='font-size: 70%'>[HTTPS]</div>" .->4
    5-. "<div>Reach named destinations<br />through</div><div style='font-size: 70%'>[HTTPS]</div>" .->9

  end
```

<!-- /c4:Context -->

The firewalls, clouds and workloads belong to the environment that is protected. KINETIC configures or watches them, but does not include them.

## 3.2 Scope

**In scope:** the controls, their integration, their sources of truth and how they are verified.

**Out of scope:** secure development inside applications, physical security, user training and the organisation of a security team.
