---
type: note
scope: Architecture
subject: "KINETIC layer 4, Network: network segmentation"
artifact: layer
status: proposed
owner: "@atterdag"
concepts: [defence-in-depth, network]
tags: [architecture, kinetic]
sources:
  - "[Cilium 1.20.6: WireGuard encryption](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/security/network/encryption-wireguard.rst)"
  - "[OPNsense: intrusion prevention](https://docs.opnsense.org/manual/ips.html)"
  - "[OPNsense: firewall rules](https://docs.opnsense.org/manual/firewall.html)"
date: 2026-12-24
---

# N — Network

**Layer 4: Network segmentation.** May these two talk at all?

## Purpose

Allow only listed connections, so that one compromised system cannot reach the rest.

**New to this?** [The idea explained](../arc42/08-concepts-explained.md#segmentation-and-default-deny). **In the design:** [the parts of this layer, drawn](../arc42/05-building-block-view.md#network).

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
| <a href="https://cilium.io/"><img src="../assets/logos/cilium.svg" alt="Cilium logo" height="32"></a> | [Cilium](https://cilium.io/) | Default deny at L3/L4 by workload identity, and encryption between nodes. Also the service mesh of the [Control](control.md) layer | Apache-2.0 | Initial |
|  | [Calico](https://www.tigera.io/project-calico/) | Option for hosts outside Kubernetes | Apache-2.0 | Initial |
|  | [OPNsense](https://opnsense.org/) | Firewall between the zones: refuses every connection that is not listed ([ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md)) | BSD-2-Clause | Proposed |
|  | [Suricata](https://suricata.io/) | Runs on OPNsense, and compares chosen traffic with known attack patterns. First it reports, later it also refuses (ADR-0028) | GPL-2.0 | Proposed |
|  | [pfSense CE](https://www.pfsense.org/) | Takes the place of OPNsense where an environment already runs it (ADR-0028) | Apache-2.0. **The Plus edition is not open source** | Proposed, as an alternative |

**The firewall** gets its rules from Nautobot, delivered by Ansible. An environment may keep another one, if Ansible can configure it and it passes NET-01, NET-08 and NET-09. The [five zones](../adr/0015-five-zones-with-default-deny-between-them.md) and the [flow matrix](../arc42/07-deployment-view.md#73-who-may-talk-to-whom) say which zones may connect.

```mermaid
flowchart LR
    A["A connection<br/>between zones"] --> F{"OPNsense:<br/>listed?"}
    F -- "no" --> X["Refused"]
    F -- "yes" --> S{"Suricata:<br/>known attack?<br/>(chosen traffic)"}
    S -- "yes" --> X
    S -- "no" --> C{"Cilium, in the cluster:<br/>listed for<br/>this workload?"}
    C -- "no" --> X
    C -- "yes" --> W["Workload"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class A,W n
    class F,S,C k
    class X d
```

OPNsense and Suricata share a machine, so they count as **one** barrier. Cilium is the second, with another kernel and another way of getting its rules.

**Zenarmor** was considered with Suricata and left out. Its free edition is for personal, non-commercial use only, and we found no published source code of its engine (ADR-0028).

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| NET-01 | Traffic between zones and workloads is denied unless listed, in and out | Try a connection that is not listed |
| NET-02 | Cilium owns L3/L4 rules. The HTTP rules of a port have one owner: Cilium, or the Envoy beside the service | Report ports with HTTP rules in both |
| NET-03 | Workloads cannot reach cloud metadata addresses unless listed | Request the metadata address from a test workload |
| NET-04 | Management networks accept connections only from the access path | Try from a normal client |
| NET-05 | Every rule has an owner and a reason | Report rules that lack either |
| NET-06 | Only the outbound proxy can open connections to outside the environment | Connect directly from a test workload to an allowed destination |
| NET-07 | Traffic between the nodes of a cluster is encrypted | Capture it between two nodes |
| NET-08 | A known attack pattern in the chosen traffic between zones raises an alert, and is refused once blocking is switched on | Send a harmless test pattern, and find the alert in the log store |
| NET-09 | When Suricata stops or is overloaded, the traffic that it checks is refused, and other traffic continues | Stop it, then overload it, and try one connection of each kind |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| Cilium agent restarts | Existing policy stays in the kernel. New changes wait |
| One OPNsense machine stops | The other takes over |
| Both OPNsense machines stop | Zones cannot reach each other. Traffic inside a cluster continues |
| Suricata stops, while it only reports | Traffic continues unchecked. Alert on the silence (TEL-03) |
| Suricata stops, while it refuses | The traffic chosen for it is refused. Everything else continues |
| Another firewall is used | Depends on the platform. Record it for each device |

## Limits

- Cilium cannot read HTTP that a proxy beside the service has already encrypted. Each port therefore has its HTTP rules in one place ([ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md)).
- Encryption between nodes does not cover traffic that stays on one node, and does not prove which workload calls.
- Segmentation does not stop misuse of an allowed connection. That is the Control layer's task.

- **Suricata sees little inside encrypted traffic.** With TLS it judges addresses, names and the fingerprint of the calling program, not the content. Inside WireGuard it sees nothing. It does not replace [Coraza](edge.md).
- It recognises known attacks only, and each pattern can also stop real work.
- It reads hostile traffic on the machine that keeps the zones apart ([risk R22](../arc42/11-risks-and-technical-debt.md)).
- OPNsense is not an immutable Kairos host. It is restored from Git and a backup.
- Neither Capirca nor Batfish lists OPNsense, so its rules cannot be checked by Batfish before deployment. ADR-0028 names what to try.

## Open questions

- Which attack patterns are worth refusing, and who looks after the false alarms?
- How does the firewall get updates, when only the outbound proxy may reach the internet?
