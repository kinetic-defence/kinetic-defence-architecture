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
  - "[Cilium: integration with Istio](https://docs.cilium.io/en/stable/network/servicemesh/istio/)"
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
| <a href="https://cilium.io/"><img src="../assets/logos/cilium.svg" alt="Cilium logo" height="32"></a> | [Cilium](https://cilium.io/) | Default deny at L3/L4 by workload identity, and encryption between nodes | Apache-2.0 | Initial |
|  | [Calico](https://www.tigera.io/project-calico/) | Option for hosts outside Kubernetes | Apache-2.0 | Initial |

**Firewalls and routers** separate the zones, with rules from Nautobot. They are what an environment already has, not a project that KINETIC selects. The [five zones](../adr/0015-five-zones-with-default-deny-between-them.md) and the [flow matrix](../arc42/07-deployment-view.md#73-who-may-talk-to-whom) say which zones may connect.

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| NET-01 | Traffic between zones and workloads is denied unless listed, in and out | Try a connection that is not listed |
| NET-02 | Cilium owns L3/L4 rules and Envoy owns L7 rules | Search the policies for L7 rules in Cilium |
| NET-03 | Workloads cannot reach cloud metadata addresses unless listed | Request the metadata address from a test workload |
| NET-04 | Management networks accept connections only from the access path | Try from a normal client |
| NET-05 | Every rule has an owner and a reason | Report rules that lack either |
| NET-06 | Only the outbound proxy can open connections to outside the environment | Connect directly from a test workload to an allowed destination |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| Cilium agent restarts | Existing policy stays in the kernel. New changes wait |
| A firewall fails | Depends on the platform. Record it for each device |

## Limits

- Cilium cannot read HTTP that a proxy beside the service has already encrypted. [ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md), proposed, would give Cilium the HTTP rules for calls inside a cluster.
- Segmentation does not stop misuse of an allowed connection. That is the Control layer's task.

## Open questions

- Which firewall platforms are in scope?
