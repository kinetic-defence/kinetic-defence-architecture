---
type: architecture
scope: Architecture
subject: "arc42 section 12: the terms used in this repository"
artifact: arc42-12-glossary
status: draft
owner: "@atterdag"
concepts: [arc42, glossary]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 12. Glossary

Part of the [arc42 documentation](README.md).

**You learn here:** every term in a sentence or two. Terms marked *Explained* have a longer text with a picture.

## Terms that are easy to confuse

| These two | The difference |
| :-- | :-- |
| KINETIC layer 3, and network L3 | The first is Control. The second is addresses. They are different lists |
| Authentication, and authorisation | Who you are, and what you may do |
| Container in Kubernetes, and container in C4 | A packaged program, and any program that runs on its own |
| Kernel the layer, and the kernel | The layer is about what may run. The kernel is the core of the operating system, where much of that is enforced |
| Identity the layer, and user sign-in | The layer is about programs. People sign in at the Edge layer |

## All terms

| Term | Meaning here |
| :-- | :-- |
| Admission control | The check a Kubernetes cluster makes before it accepts a new or changed object |
| ADR | Architecture decision record: a short note about one decision and its reasons |
| Alert rule | A question that a program asks the stores again and again. When the answer is yes, a person is told. [Explained](08-concepts-explained.md#the-road-from-an-event-to-a-person) |
| AppArmor | A mandatory access control in the Linux kernel. Its rules name file paths. [Explained](08-concepts-explained.md#mandatory-access-control) |
| Architectural runway | The technical foundation that later work needs, built just ahead of it. [See the runway](07-runway.md) |
| Artefact | Anything the pipeline produces and stores, such as an image or a policy bundle |
| Attack pattern | A description of what a known attack looks like in traffic. Often called a *signature*, which here means only the proof of origin of software |
| Authentication | Proving who someone or something is. [Explained](08-concepts-explained.md#authentication-and-authorisation) |
| Authorisation | Deciding what they may do. [Explained](08-concepts-explained.md#authentication-and-authorisation) |
| Autonomous attacker | A program that chooses its own steps in an attack, usually with AI agents. [Explained](08-concepts-explained.md#testing-the-layers) |
| C4 | A way to draw a system at four levels of detail: context, containers, components, code |
| Certificate | A document, signed by an authority, that ties a name to a key. [Explained](08-concepts-explained.md#tls-and-mutual-tls) |
| Cluster, node, pod | In Kubernetes: a group of machines, one machine, and the smallest unit that is started on it |
| Closed range | A copy of the environment with invented data and no way out, where attack tools may run. [Explained](08-concepts-explained.md#testing-the-layers) |
| Collector | A program that gathers logs and metrics, puts them into one form, and passes them on. [Explained](08-concepts-explained.md#the-road-from-an-event-to-a-person) |
| Container | In Kubernetes, a packaged program. In C4 diagrams, any program that runs on its own |
| Correlation | Joining several events into one story. [Explained](08-concepts-explained.md#telemetry-and-recovery) |
| Dashboard | A page of graphs and lists about the state of a system. It helps only the person who looks at it. [Explained](08-concepts-explained.md#the-road-from-an-event-to-a-person) |
| Default deny | Everything is refused unless it is listed |
| Defence in depth | Several independent controls, so that the failure of one is not the failure of all. [Explained](08-concepts-explained.md#defence-in-depth) |
| Drift | A difference between what should be configured and what is |
| eBPF | A Linux kernel feature that runs small, checked programs inside the kernel. [Explained](08-concepts-explained.md#ebpf-and-the-kernel) |
| Egress | Traffic that leaves a workload or a zone |
| Enabler | One piece of the architectural runway. It makes later protection possible |
| Exception policy | Suricata's setting for what happens to traffic that it cannot check, for example when its memory is full |
| Fail closed | When a control fails, requests are refused |
| Fail loud | When a part fails, traffic continues and a person is told |
| Fail static | When a control fails, the last approved rules stay in force and no new ones are accepted |
| Fault injection | Stopping a part or cutting a connection on purpose, to see what is left. [Explained](08-concepts-explained.md#testing-the-layers) |
| GitOps | A controller applies what is in Git, and corrects differences. [Explained](08-concepts-explained.md#policy-as-code-and-gitops) |
| Firewall | A machine between networks that passes only listed connections. In KINETIC it is OPNsense |
| Gate | The questions that must be answered with "yes" before the next step starts |
| Glue code | Code that connects two projects without being a control itself |
| IDS, IPS | Intrusion detection system, and intrusion prevention system. Both compare traffic with known attack patterns. The first tells, the second also refuses. [Explained](08-concepts-explained.md#detecting-and-preventing-known-attacks) |
| Image | A complete, fixed copy of a program or an operating system, ready to start |
| Immutable host image | An operating system that is read-only while it runs, and is replaced as a whole to change it |
| Intent | What should exist and be allowed, as opposed to what is configured now |
| Intentional architecture | The part of a design that is decided on purpose, before building. [See the page](04-intentional-architecture.md) |
| Joint | A place where one product must understand another. [See how the parts connect](08-integration.md) |
| Kernel | The core of an operating system, which every program must ask for files, memory and network. [Explained](08-concepts-explained.md#ebpf-and-the-kernel) |
| L3/L4, L7 | Network layers. L3/L4 is about addresses and ports, L7 about the content of requests such as HTTP. [Explained](08-concepts-explained.md#layers-3-4-and-7-of-the-network) |
| Lateral movement | Moving from one stolen system to the next. [Explained](08-concepts-explained.md#segmentation-and-default-deny) |
| Least privilege | Giving only the rights that a task needs |
| Log, metric, trace | A sentence about one event, a number over time, and the path of one request through several programs |
| LSM | Linux Security Modules: the kernel's hooks for refusing an action |
| Mandatory access control (MAC) | Fixed limits on what each program may touch, which the program cannot change, even as root. [Explained](08-concepts-explained.md#mandatory-access-control) |
| Metadata address | An internal address in many clouds where a machine can ask for its own credentials |
| Mutual TLS (mTLS) | An encrypted connection in which both sides prove their identity. [Explained](08-concepts-explained.md#tls-and-mutual-tls) |
| Open core | A product whose basis is open source, while some functions are sold under another licence |
| OpenTelemetry, OTLP | An open standard for telemetry, and its protocol for sending it |
| OSI-approved licence | A licence that the Open Source Initiative recognises as open source |
| Passkey | A sign-in method that works only for the real site and never sends a secret. [Explained](08-concepts-explained.md#authentication-and-authorisation) |
| Pipeline, runner | The automatic steps that test and build a change, and the machine that performs them |
| Planted marker | A harmless file or record with a unique text. Reading it proves that an attacker got that far |
| Policy decision and enforcement | Deciding whether something is allowed, and carrying out that decision. KINETIC keeps them apart |
| Push message | A message that appears on a phone without the person asking for it |
| Proxy | A program that stands between two others and passes, checks or refuses what they send |
| Pull request | A proposed change that others can read, test and approve before it counts. GitLab calls it a merge request |
| Registry | The store for images and policy bundles |
| Root of trust | The part that all others believe, and that must therefore be protected most |
| Seal | The state in which OpenBao starts: it cannot read its own data until it gets a key |
| Seed | A small temporary system that builds the first signed images, and is then destroyed |
| SELinux | A mandatory access control in the Linux kernel. Its rules name labels on files and programs. [Explained](08-concepts-explained.md#mandatory-access-control) |
| Service mesh | Proxies that carry the calls between services, plus a central system that manages them. They run beside each service, or once per machine. In KINETIC it is Cilium, once per machine |
| Shell | A program that takes typed commands. Attackers want one |
| Source of truth | The one place that is right when two places disagree |
| SPIFFE, SPIRE | SPIFFE is a standard for workload identity. SPIRE is a program that issues such identities. [Explained](08-concepts-explained.md#workload-identity) |
| Supply chain | Every step from source code to running program. [Explained](08-concepts-explained.md#immutable-hosts-and-signed-software) |
| SVID | The short-lived identity document that SPIRE issues to a workload |
| Token | A signed note that says who a user is and until when it is valid |
| TPM | A chip, real or virtual, that keeps keys and can prove the state of a machine |
| Trust domain | The set of names that one SPIFFE root of trust can issue. [Explained](08-concepts-explained.md#workload-identity) |
| WAF | Web application firewall: refuses requests that match known attack patterns |
| Workflow engine | A program that leads people and systems through the steps of a procedure, and remembers where it is |
| Workload | A running program or service that KINETIC protects |
| Zero trust | Giving no trust because of location or ownership. [Explained](08-concepts-explained.md#zero-trust) |
| Zone | An area of the network with its own border and rules |
