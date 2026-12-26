---
type: architecture
scope: Architecture
subject: "arc42 section 3: the people and systems around KINETIC, and what is out of scope"
artifact: arc42-03-context-and-scope
status: draft
owner: "@atterdag"
concepts: [arc42, c4, scope]
tags: [architecture, kinetic, arc42]
sources:
  - "[C4 model](https://c4model.com/)"
date: 2026-12-24
---

# 3. Context and scope

Part of the [arc42 documentation](README.md).

**You learn here:** who uses KINETIC, what it protects, what it controls but does not own, and what it leaves out.

## 3.1 How to read the diagrams

The system diagrams use **C4**, a way to draw software at different levels of zoom ([c4model.com](https://c4model.com/)).

![The four levels of a C4 model](../assets/diagrams/c4-levels.svg)

A box is a person, a system or a program. An arrow says who *uses* or *starts contact with* whom, and how.

## 3.2 System context

This is the first level. KINETIC is one box. Dark blue is a person, and grey is a system outside KINETIC.

<!-- c4:Context -->

```mermaid
%%{init: {"theme": "default"}}%%
graph TB
  linkStyle default fill:none,stroke:#475569

  subgraph diagram ["System Context View: KINETIC"]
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
    9["<div style='font-weight: bold'>KINETIC</div><div style='font-size: 70%; margin-top: 0px'>[Software System]</div><div style='font-size: 80%; margin-top:10px'>Verifies, limits, watches and<br />governs access to the<br />protected workloads.</div>"]
    style 9 fill:#1d4ed8,stroke:#143697,color:#ffffff

    9-. "<div>Provisions</div><div style='font-size: 70%'>[Cloud APIs]</div>" .->7
    1-. "<div>Uses applications through</div><div style='font-size: 70%'>[HTTPS]</div>" .->9
    2-. "<div>Connects through</div><div style='font-size: 70%'>[WireGuard]</div>" .->9
    3-. "<div>Approves changes in</div><div style='font-size: 70%'>[HTTPS]</div>" .->9
    9-. "<div>Notifies</div><div style='font-size: 70%'>[HTTPS]</div>" .->4
    9-. "<div>Passes allowed requests to</div><div style='font-size: 70%'>[HTTP, local]</div>" .->5
    5-. "<div>Read their own secrets from</div><div style='font-size: 70%'>[HTTPS]</div>" .->9
    9-. "<div>Forwards allowed traffic to</div><div style='font-size: 70%'>[HTTPS]</div>" .->8
    9-. "<div>Admits clients on</div><div style='font-size: 70%'>[RADIUS]</div>" .->6

  end
```

<!-- /c4:Context -->

| Neighbour | What passes between | Who owns it |
| :-- | :-- | :-- |
| Users | Requests, and sign-ins with a passkey | – |
| Engineers and approvers | Proposed and approved changes | – |
| Security analyst | Alerts, and what to do about them | – |
| Protected workloads | Checked requests in, checked calls out | The application teams |
| Network devices | Settings in, and a comparison with what is really configured | The environment |
| Cloud platforms | Networks, security groups and virtual machines | The cloud provider and the environment |
| External services | Only named destinations | Others |

KINETIC configures or watches the network devices, clouds and workloads. It does not include them. The firewall between the zones is a part of KINETIC, as proposed in [ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md).

## 3.3 Scope

| In scope | Out of scope | Why it is out |
| :-- | :-- | :-- |
| The controls of the seven layers | Secure development inside applications | It belongs to each application. KINETIC limits the damage of a flaw |
| How they work together | Physical security | Another profession |
| Their sources of truth | User training | Important, but not architecture |
| How each is verified | The organisation of a security team | Depends on the organisation |
| | Windows endpoints and Active Directory | Not covered *yet* |
