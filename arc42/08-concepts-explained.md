---
type: architecture
scope: Architecture
subject: "The ideas behind KINETIC, explained for a reader who is new to them"
artifact: arc42-08-concepts-explained
status: draft
owner: "@atterdag"
concepts: [arc42, defence-in-depth, zero-trust, mtls, ebpf, gitops]
tags: [architecture, kinetic, arc42, learning]
sources:
  - "[NIST glossary: defense in depth](https://csrc.nist.gov/glossary/term/defense_in_depth)"
  - "[NIST SP 800-207, Zero Trust Architecture](https://csrc.nist.gov/pubs/sp/800/207/final)"
  - "[Suricata: encrypted traffic](https://docs.suricata.io/en/latest/configuration/suricata-yaml.html)"
  - "[SPIFFE: concepts](https://spiffe.io/docs/latest/spiffe-about/spiffe-concepts/)"
  - "[eBPF: what is eBPF?](https://ebpf.io/what-is-ebpf/)"
  - "[OpenGitOps: principles](https://opengitops.dev/)"
  - "[OpenTelemetry: what it is](https://opentelemetry.io/docs/what-is-opentelemetry/)"
date: 2026-12-24
---

# 8. The ideas, explained

Part of the [arc42 documentation](README.md).

This page needs no knowledge of security. It explains the ideas that the other sections use, in the order in which they build on each other. Each part has the same form: the problem, the idea, how KINETIC uses it, and what it does **not** do.

```mermaid
flowchart TB
    A["Defence in depth<br/>several independent controls"] --> B["Zero trust<br/>no trust from location"]
    B --> C["Authentication and authorisation<br/>who are you, and what may you do?"]
    B --> S["Segmentation<br/>who can reach whom?"]
    C --> T["TLS and mutual TLS<br/>proof on a connection"]
    T --> W["Workload identity<br/>proof for programs"]
    S --> D["Known attacks<br/>detect or prevent"]
    S --> N["Layers 3, 4 and 7<br/>what a control can see"]
    N --> E["eBPF<br/>control inside the kernel"]
    E --> M["Mandatory access control<br/>fixed limits for programs"]
    M --> H["Immutable hosts<br/>and signed software"]
    W --> P["Policy as code and GitOps<br/>how rules are changed"]
    H --> P
    P --> R["Telemetry and recovery<br/>notice, and repair"]
    R --> Q["Testing the layers<br/>does it really hold?"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    class A,B,C,S,D,T,W,N,E,M,H,P,R,Q k
```

## Defence in depth

**The problem.** Every control fails sooner or later: a product has a flaw, a rule has a mistake, a person is deceived. If everything depends on one control, that day is the day of the break-in.

**The idea.** Put several controls after each other, so that an attack that passes one meets another. NIST describes it as barriers across several layers that combine people, technology and operations ([glossary](https://csrc.nist.gov/glossary/term/defense_in_depth)).

![One control compared with several independent controls](../assets/diagrams/why-independent-layers.svg)

The important word is **independent**. Two controls that share a password, a product or an administrator can fail together. They count as one.

**In KINETIC:** seven layers with different products and separate credentials. For each one we ask: *when this fails, what is left?*

**What it does not do:** more layers also mean more to run and more to misconfigure. A control that nobody maintains is not a layer.

### The picture: slices of cheese

James Reason, who studied accidents, compared protective layers with [slices of Swiss cheese](https://pmc.ncbi.nlm.nih.gov/articles/PMC1117770/). Each slice has holes. Harm is done only when the holes of all slices line up.

![Three rows of cheese slices: an attack that is stopped, a trust chain that passes, and the same chain closed by moving one slice](../assets/diagrams/slices-of-cheese.svg)

1. **An attack** looks for holes. It passes one slice, perhaps two, and meets solid cheese in the next.
2. **A trust chain** is a hole that we make on purpose, through every slice, for one identity and one task. The device, the sign-in and the gateway must all agree. If one does not, there is no way through.
3. **A suspension** moves one slice. The chain is closed there, whatever the other slices say. It can be any slice on the way: the device, the private network, the sign-in, the gateway or the service. To trust again is to move the slice back, after a new proof ([ADR-0029](../adr/0029-suspend-a-suspect-identity-until-it-is-reauthorised.md), proposed).

Reason adds that the holes of real layers open, shut and move all the time. So three things follow for KINETIC:

- **Slices must not be cut from the same piece.** If two depend on one password or one product, their holes line up. This is why *independent* matters.
- **No stack is proof against everything.** The holes can still line up. More slices make it rare, and do not make it impossible. That is why Telemetry watches, and why the layers are [tested](#testing-the-layers) with the first one switched off.
- **Every trust chain is a hole.** It should be narrow, for one task, and close by itself after a short time.

### The aim: to stay in control, not to be a fortress

The aim is not one hard wall. It is to survive a break-in without losing everything, and to decide what happens next. Think of a castle with an outer courtyard and several inner ones. Whoever breaks the first gate has not won. They stand in a yard, are seen, and need another key for the next gate.

Every gate costs the attacker time, and shows us something. That matters most against attackers who use many AI agents: when one hole closes, they look for the next at once. If we see where they look, we can be there first. [ADR-0036](../adr/0036-slow-watch-and-steer-an-intruder-instead-of-only-refusing.md) proposes to do this on purpose, also with decoys, which are paths that lead nowhere.

## Zero trust

**The problem.** Networks used to have a trusted inside and an untrusted outside. An attacker who got inside, through one laptop or one server, was trusted too.

**The idea.** Being "inside" proves nothing. Each request is checked for who asks and what they ask for, wherever it comes from. NIST puts it this way: no implicit trust is given because of network location or because of who owns the device ([SP 800-207](https://csrc.nist.gov/pubs/sp/800/207/final)).

```mermaid
flowchart LR
    S["Someone or something<br/>that asks"] --> E["Enforcement point<br/>stands in the way"]
    E -- "may this pass?" --> D["Decision point<br/>knows the policy"]
    D -- "yes or no" --> E
    E -- "only after a yes" --> R["The application<br/>or the data"]
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    class S,R n
    class E,D k
```

Two roles matter in this picture. The **enforcement point** stops or passes a request. The **decision point** knows the rules. Keeping them apart means that rules can change without touching what enforces them.

**In KINETIC:** Cilium and Envoy enforce, and Open Policy Agent (OPA) decides where a rule needs data. See [Control](../layers/control.md).

**It holds for the guards too.** Keycloak answers sign-ins, and that is all it may do. If it suddenly calls somewhere else, it is a suspect like any other. The old saying is "trust, but verify". Zero trust drops the first half: verify, every time ([ADR-0038](../adr/0038-trust-nothing-by-itself-and-act-when-anything-leaves-its-declared-role.md)).

**What it does not do:** zero trust is a way to design, not a product. It does not say that people are dishonest.

## Authentication and authorisation

Two words that look alike and mean different things.

| | Authentication | Authorisation |
| :-- | :-- | :-- |
| Question | Who are you? | What may you do? |
| Everyday example | Showing a passport | The visa inside it |
| For people, in KINETIC | Keycloak, with passkeys | OPA rules |
| For programs, in KINETIC | SPIRE certificates, or Cilium's identity inside a cluster | The list of allowed callers in Envoy or Cilium |
| Typical failure | A stolen password | A user who can open another customer's invoice |

A **passkey** is a sign-in method where the device proves that it holds a key, and never sends it. The key works only for the real site, so a false site gets nothing that it can use ([W3C WebAuthn](https://www.w3.org/TR/webauthn-3/)). This is what "phishing-resistant" means here.

**Least privilege** belongs here too: give each person and program only the rights that the task needs ([NIST glossary](https://csrc.nist.gov/glossary/term/least_privilege)).

## TLS and mutual TLS

**The problem.** Anyone on the path between two machines can read or change what they send, unless it is protected.

**The idea.** **TLS** is the protection behind `https`. It encrypts the connection, and the server proves its name with a **certificate**: a document that says "this key belongs to this name", signed by an authority that both sides trust ([RFC 8446](https://www.rfc-editor.org/rfc/rfc8446)).

With normal TLS only the server proves who it is. With **mutual TLS** (mTLS), the caller does too.

```mermaid
sequenceDiagram
    participant A as Shop service
    participant B as Payment service
    A->>B: Hello, I want to connect
    B->>A: My certificate: I am "payment"
    Note over A: Is it signed by an authority I trust?
    rect rgba(29, 78, 216, 0.18)
        Note over A,B: The extra step in mutual TLS
        B->>A: And who are you?
        A->>B: My certificate: I am "shop"
        Note over B: Signed? And is "shop" on my list?
    end
    A->>B: The request, encrypted
```

**In KINETIC:** every call that crosses the border of a cluster uses mutual TLS. An Envoy proxy beside the service does it, so the application needs no change.

Inside a cluster it is not used yet. There, Cilium knows each program by its labels and encrypts what travels between machines. That is weaker: it proves the machine, not the program. Mutual TLS follows when Cilium's own version is ready ([ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md)).

**What it does not do:** it proves *who* calls, not that the caller is healthy or allowed. A stolen certificate works until it expires. That is why the next idea is needed.

## Workload identity

**The problem.** Programs also sign in: to databases, to other services. Usually they do it with a password in a file. Such passwords are copied, leaked in source code, and rarely changed.

**The idea.** Do not give the program a secret. Let the platform *observe* what the program is, and hand it a certificate that expires soon. A **workload** is simply a running program. **SPIFFE** is the standard for its name, and **SPIRE** is the program that checks and issues ([SPIFFE concepts](https://spiffe.io/docs/latest/spiffe-about/spiffe-concepts/)).

```mermaid
sequenceDiagram
    participant W as Program
    participant A as SPIRE agent, on the same machine
    participant S as SPIRE server
    A->>S: Proof of which machine this is
    S->>A: Accepted. These programs belong on it
    W->>A: Who am I?
    Note over A: Asks the kernel and Kubernetes:<br/>which program is really asking?
    A->>W: You are "shop". Certificate, valid for 4 hours
    Note over W,A: Renewed again and again, without a person
```

The program never says who it is. It is recognised, like a colleague at the door instead of a visitor with a password.

A SPIFFE name looks like a web address: `spiffe://production/cluster-1/shop/frontend`. The first part is the **trust domain**, the area that one root of trust covers. The document that carries it is called an **SVID**.

![A short-lived certificate over one day](../assets/diagrams/certificate-lifetime.svg)

**In KINETIC:** one trust domain for each environment ([ADR-0014](../adr/0014-one-spiffe-trust-domain-per-environment.md)). Secrets that cannot be replaced this way are in OpenBao.

**What it does not do:** it proves what a program is, not that an attacker has not taken it over.

## Layers 3, 4 and 7 of the network

**The problem.** "Block that traffic" can mean many things. A control can only judge what it can see.

**The idea.** Network functions are numbered. Three numbers matter here: **L3** is addresses, **L4** is ports, and **L7** is the content of the request. Please do not confuse them with the seven KINETIC layers, which are another list.

![What a control can see of a message](../assets/diagrams/what-each-layer-sees.svg)

**In KINETIC:** Cilium and the firewall own L3 and L4. For L7, each port has one owner: Cilium for calls inside a cluster, or the Envoy beside the service for the rest. One owner means that everyone knows where to look when something is refused ([ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md)).

A **web application firewall** (WAF) is an L7 control that refuses requests that look like known attacks. KINETIC uses Coraza with the [OWASP Core Rule Set](https://coreruleset.org/).

## Segmentation and default deny

**The problem.** In a flat network every machine can reach every other one. One stolen machine is then enough to try them all. This is called *lateral movement*.

**The idea.** Divide the network, and allow only the connections that have a purpose. **Default deny** means that anything not listed is refused. The list is then short, and each line has an owner.

```mermaid
flowchart LR
    subgraph AFTER["Segmented, default deny"]
        direction LR
        X2["Stolen web server"] -- "listed" --> D2["Database"]
        X2 -. "refused" .-x P2["Payroll"]
        X2 -. "refused" .-x B2["Backups"]
        X2 -. "refused" .-x M2["Management"]
    end
    subgraph BEFORE["Flat network"]
        direction LR
        X1["Stolen web server"] --> D1["Database"]
        X1 --> P1["Payroll"]
        X1 --> B1["Backups"]
        X1 --> M1["Management"]
    end
    classDef bad fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef hit fill:#475569,stroke:#162436,color:#FFFFFF
    classDef ok fill:#D5EFEC,stroke:#0D9488,color:#162436
    class X1,X2 bad
    class D1,P1,B1,M1,D2 hit
    class P2,B2,M2 ok
```

In the segmented network the attacker still reaches the database, because the web server needs it. Segmentation makes the damage smaller, not zero. The Control layer checks what is asked over the allowed connection.

It applies to traffic that **leaves** too. An attacker needs a way out to fetch tools and to send data away. **Egress** is the word for traffic that leaves.

**In KINETIC:** five zones for the environment ([ADR-0015](../adr/0015-five-zones-with-default-deny-between-them.md)), and rules for each workload inside them with Cilium.

## Detecting and preventing known attacks

**The problem.** A firewall asks who talks to whom. If the connection is on the list, it passes, whatever is inside.

**The idea.** Look at the traffic as well, and compare it with a collection of known attack patterns. Think of a guard at a gate. The firewall checks the guest list. The second guard has photographs of known burglars.

| | Intrusion detection (IDS) | Intrusion prevention (IPS) |
| :-- | :-- | :-- |
| Where it stands | Beside the road, and looks at a copy | In the road |
| When a pattern matches | Tells somebody | Refuses, and tells somebody |
| When it is wrong | A person loses time | Real work stops |
| When it breaks | Nobody is warned | The road is closed, or open and unguarded |

That is why KINETIC begins with detection, and lets a pattern refuse only after it has shown that it gives no false alarm.

**What can it see?** Less than its reputation says, because most traffic is encrypted:

```mermaid
flowchart LR
    P["Not encrypted<br/>name lookups, syslog"] --> P1["Sees everything"]
    T["TLS<br/>most web traffic"] --> T1["Sees addresses, usually<br/>the server's name, and<br/>which kind of program calls"]
    W["WireGuard<br/>a tunnel"] --> W1["Sees that<br/>a tunnel exists"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class P,T,W n
    class P1,T1 k
    class W1 d
```

Products called **next-generation firewalls** often open TLS, read it and close it again. KINETIC does not. The machine that does this holds a key that can imitate every site, and becomes the best target in the network ([CISA](https://www.cisa.gov/news-events/alerts/2017/03/16/https-interception-weakens-tls-security) describes how such interception weakens TLS). Web requests are read where they are open anyway: at the edge gateway, by the WAF.

**In KINETIC:** OPNsense is the firewall between the zones, and Suricata runs on it as the second guard ([ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md)). Zeek stands beside the road and writes down who passed, without judging.

**What it does not do:** it knows only attacks that somebody has described. A new one passes.

## eBPF and the kernel

**The problem.** The **kernel** is the core of an operating system. Every program must ask it to open a file, start another program or use the network. It sees everything, but changing the kernel itself is slow and risky.

**The idea.** **eBPF** lets small programs run inside the kernel without changing it. Before one is loaded, a *verifier* in the kernel checks that it is safe and that it will finish ([ebpf.io](https://ebpf.io/what-is-ebpf/)).

```mermaid
flowchart TB
    subgraph U["Where programs run"]
        P["Web service<br/>taken over by an attacker"]
    end
    subgraph K["Inside the kernel"]
        H["Hook: 'start a program'"] --> E["Tetragon's eBPF program<br/>may this service start a shell?"]
        E -- "yes" --> R["The program starts"]
        E -- "no" --> X["Refused, and reported"]
    end
    P -- "wants to start a shell" --> H
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class P,R n
    class H,E k
    class X d
```

A **shell** is the program that takes typed commands. A web service has no reason to start one, but an attacker almost always wants to. That makes it a good thing to refuse.

**In KINETIC:** Tetragon uses eBPF to watch and block programs, and Cilium uses it to control connections. Hubble reads what Cilium sees.

**What it does not do:** it cannot protect against someone who controls the kernel itself. The host image and its signature are there for that. See the [limits of the Kernel layer](../layers/kernel.md#limits).

## Mandatory access control

**The problem.** Normally the owner of a file decides who may read it, and the administrator, called *root*, may do everything. A program that an attacker takes over has all the rights of the account that it runs under. If that is root, nothing is out of reach.

**The idea.** Give each *program* a fixed list of what it may touch, and let the kernel enforce it. The program cannot change its own list, not even as root. That is why it is called *mandatory*. Think of a hotel key card: it opens your room and the gym, whoever holds it.

```mermaid
flowchart LR
    W["Web service<br/>taken over,<br/>running as root"] --> K{"Kernel:<br/>is it on the list<br/>of this program?"}
    K -- "its own web pages" --> Y["Allowed"]
    K -- "the passwords<br/>of the host" --> N["Refused,<br/>and reported"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class W,Y n
    class K k
    class N d
```

Linux has two common systems for this. They do the same job, and a host uses one of them:

| | SELinux | AppArmor |
| :-- | :-- | :-- |
| How a rule names things | By a label on each file and program | By the path of the file |
| Comes with | Red Hat and SUSE systems | Debian and Ubuntu |
| Trying a rule without blocking is called | Permissive | Complain |

**How it differs from Tetragon.** This control says what a program *may* do, and refuses the rest. Tetragon says what a program may *not* do, and tells us who tried. The first needs no idea of the attack. The second can be precise about it.

**In KINETIC:** each host uses the one that its distribution supports, with the standard rules that come with it ([ADR-0026](../adr/0026-confine-programs-with-selinux-or-apparmor.md)). The source for the comparison is [the Kubernetes documentation](https://kubernetes.io/docs/concepts/security/linux-kernel-security-constraints/#policy-based-mac).

**What it does not do:** it cannot protect against someone who controls the kernel. It does not limit programs that are started with full privileges. And it can be switched on without any rules, and then does nothing, so we check that it works.

## Immutable hosts and signed software

**The problem.** A server that is patched and adjusted by hand for years becomes unique. Nobody knows exactly what is on it, and an intruder's changes look like all the others.

**The idea.** Do not change a running server. Build an **image** (a complete, fixed copy of the system), and replace the whole server's system when something must change. *Immutable* means "cannot be changed".

```mermaid
stateDiagram-v2
    direction LR
    [*] --> A: installed
    A: Running image 1
    B: Trying image 2
    C: Running image 2
    A --> B: signed upgrade
    B --> C: boots
    B --> A: does not boot
    A --> A: reboot removes most changes
```

How do we know that an image is ours? By its **signature**. The pipeline signs what it builds with a private key. Anyone with the public key can check that the image comes from the pipeline and has not been changed since.

```mermaid
flowchart LR
    C["Source code"] --> B["Build"] --> S["Check and sign"] --> R["Registry<br/>(the store)"] --> V{"Signature<br/>correct?"}
    V -- "yes" --> G["Starts"]
    V -- "no" --> N["Refused"]
    A["Attacker swaps<br/>the image"] -.-> R
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class C,B,S,R,V k
    class G n
    class A,N d
```

The road from source code to running program is called the **supply chain**, and each step can be attacked ([SLSA](https://slsa.dev/spec/v1.0/threats-overview)).

**In KINETIC:** Kairos for hosts, cosign for signatures, and Kyverno, Flux and Kairos to check them. The check that a cluster makes before it accepts anything new is called **admission control**.

**What it does not do:** a signature proves origin, not quality. If the pipeline builds something harmful, it is signed too.

## Policy as code and GitOps

**The problem.** Rules that are clicked together on many screens cannot be tested, compared or undone. After a year nobody knows why a rule exists.

**The idea.** Write rules as text, keep them in **Git** (a system that remembers every version and who changed it), and treat a change like a change to software: propose, test, approve, apply. That is **policy as code**.

**GitOps** adds the last step. A small program in each cluster reads the approved version, applies it, and corrects anything that differs ([OpenGitOps](https://opengitops.dev/)).

```mermaid
flowchart LR
    P["Propose"] --> T["Test<br/>automatically"] --> A["A second<br/>person approves"] --> S["Sign"] --> F["Flux pulls<br/>and applies"] --> O["Rule in force"]
    O -- "Flux compares, again and again" --> F
    O -- "something is wrong" --> P
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class T,S,F,O k
    class P,A h
```

Green steps need a person. Blue steps are automatic. Note the direction: the cluster **pulls**. Nothing outside needs a key to the cluster.

A difference between the approved and the real state is called **drift**. It can be a harmless shortcut, or the first sign of an intruder.

**In KINETIC:** Nautobot holds facts about the network and its firewall rules, and Git holds everything else. A **source of truth** is the one place that is right when two places disagree. See [Intent](../layers/intent.md).

**What it does not do:** the pipeline can change everything, so it is itself a target. See [risk R2](11-risks-and-technical-debt.md).

## Telemetry and recovery

**The problem.** Some attack will pass. What matters then is how soon somebody knows, and whether the data can be brought back.

**The idea.** **Telemetry** is what systems report about themselves: logs (what happened), metrics (numbers over time) and flows (who talked to whom). One event alone rarely proves anything. Several together tell a story, and joining them is called **correlation**.

```mermaid
flowchart LR
    A["Kernel: a web service<br/>tried to start a shell"] --> C["Correlation<br/>same service, same minute"]
    B["Network: the same service<br/>tried an unknown address"] --> C
    D["Edge: an odd request<br/>one second earlier"] --> C
    C --> E["One alert, with a story"] --> F["A named person,<br/>with a written action"]
    F --> G["Isolate"] --> H["Rebuild from<br/>signed images"] --> I["Restore data from<br/>a protected copy"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A,B,C,D,E k
    class F,G,H,I h
```

### The road from an event to a person

Every product writes its reports in its own way and place. If each also had to know every store, twenty products and three stores would need sixty connections. So KINETIC puts a **collector** in between: a program that gathers reports, puts them into one common form, and passes them on.

```mermaid
flowchart LR
    A["Many products,<br/>many formats"] --> C["<b>Collector</b><br/>gather, clean,<br/>one form"]
    C --> M["<b>Metrics store</b><br/>'refusals per minute: 40'"]
    C --> L["<b>Log store</b><br/>'10:42, shop tried<br/>to start a shell'"]
    M --> G["<b>Dashboard</b><br/>a person looks"]
    L --> G
    M --> A2["<b>Alert rule</b><br/>'more than 20 a minute?<br/>Tell somebody'"]
    L --> A2
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    class A n
    class C,M,L,G,A2 k
```

Two stores, because the questions differ. A **metric** is a number, small and quick to compare: it shows *that* something is unusual. A **log** is a sentence about one event: it shows *what* happened. **OpenTelemetry** is an open standard for the common form, so no supplier owns it ([opentelemetry.io](https://opentelemetry.io/docs/what-is-opentelemetry/)).

The stores are used in two ways. A **dashboard** is a page of graphs and lists: it helps a person who is already looking. An **alert rule** is a question that a program asks again and again, such as "more than 20 refusals in a minute?". When the answer is yes, it tells somebody. KINETIC gives the two tasks to separate programs, so that a broken screen does not silence a warning.

The collector also **cleans**. Programs sometimes write a password into a log by mistake. It is removed on the machine, before it travels.

### Recovery

Attackers who want a ransom also look for the backups. One copy must therefore be out of reach of every credential that production has, and restoring must be practised ([CISA's ransomware guide](https://www.cisa.gov/stopransomware/ransomware-guide) advises offline, encrypted and tested backups).

**In KINETIC:** the OpenTelemetry Collector gathers, VictoriaMetrics and VictoriaLogs store, and Perses shows. vmalert checks the alert rules, Alertmanager groups what they find, ntfy shows it on a phone, and Wazuh correlates when that is not enough. restic keeps the copies. See [Telemetry](../layers/telemetry.md).

**What it does not do:** seeing is not stopping. An alert that nobody reads has no effect.

## When a control itself fails

A door lock can fail in two ways: stuck shut or stuck open. So can every control.

| Behaviour | Meaning | Used for |
| :-- | :-- | :-- |
| **Fail closed** | Refuse everything | Controls that decide about requests |
| **Fail static** | Keep the last approved rules, and accept no new ones | Systems that manage rules |
| **Fail loud** | Let traffic continue, and tell a person | Systems that watch |

[ADR-0016](../adr/0016-fail-closed-fail-static-or-fail-loud.md) decides which component does what, and [section 6.8](06-runtime-view.md#68-when-a-part-stops) shows the effect.

## Testing the layers

**The problem.** Seven layers on paper prove nothing. A rule may be missing, or two layers may share a weakness that nobody noticed.

**The idea.** Attack your own system, regularly and with permission, and look at what stops you. There are three ways, and each answers another question:

| Way | Comparable to | Question |
| :-- | :-- | :-- |
| **Known technique** | Trying each door handle on a list | Does this control still work? |
| **Failure**, also called fault injection | Taking one lock off, then trying the door behind it | What is left when this part is gone? |
| **Autonomous attacker**, a program that chooses its own steps | Hiring a burglar | Is there a way in that is not on the list? |

The first two give the same result each time, so a change in the result means that the defence changed. The third does not. If it gets in, there is a gap. If it does not, it may just have had a bad day.

**In KINETIC:** the first two run in the test environment. The third uses tools that criminals use as well, so it runs only in a **closed range**: a copy with invented data and no way out ([section 7.6](07-deployment-view.md#76-where-the-tests-run)). The attacker does not mark its own work. Telemetry does ([ADR-0022](../adr/0022-test-every-layer-continuously-in-three-ways.md)).

**What it does not do:** tests show that gaps exist, never that there are none.

## Test yourself

Can you answer these? If so, you are ready for [section 3](03-context-and-scope.md).

<details>
<summary>A service has a valid certificate. Does that mean its request is allowed?</summary>

No. The certificate says who it is (authentication). Whether it may do this is a separate question (authorisation).
</details>

<details>
<summary>Why does an outbound rule help, when the attacker is already inside?</summary>

The attacker needs a way out to fetch tools, to receive commands and to send data away.
</details>

<details>
<summary>Two firewalls of the same make stand behind each other. Is that defence in depth?</summary>

Only partly. A flaw in the product, or one stolen administrator account, opens both.
</details>
