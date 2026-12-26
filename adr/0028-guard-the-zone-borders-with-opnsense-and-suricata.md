# 28. Guard the zone borders with OPNsense, and look for known attacks there with Suricata

Date: 2026-12-26

## Status

Proposed

## Context

The maintainer asked on 2026-12-26 for a firewall with "next-generation" functions, such as intrusion detection and prevention, and named OPNsense or pfSense, and Zenarmor or Suricata.

Two words first. An **intrusion detection system** (IDS) compares traffic with known attack patterns and tells somebody. An **intrusion prevention system** (IPS) also refuses what matches.

[ADR-0015](0015-five-zones-with-default-deny-between-them.md) puts firewalls between the five zones, but names none. They were "what an environment already has". That leaves three gaps:

1. **No product.** [ADR-0002](0002-nautobot-is-the-network-source-of-truth.md) was accepted with an open question: which firewall platforms must Nautobot serve? Nobody can test the road from intent to device without an answer.
2. **Listed means trusted.** The firewall asks only who talks to whom. If the answer is "listed", nothing at the border looks at what is sent. Coraza looks at web requests, and nothing looks at the rest.
3. **Shared ground.** Cilium, Tetragon, and SELinux or AppArmor all depend on the Linux kernel. A border on Linux would share its flaws.

The names belong to two tasks. OPNsense and pfSense are *firewalls*. Zenarmor and Suricata are *inspection engines* that run on one.

## Decision

**OPNsense guards the borders between the zones. Suricata runs on it, and looks for known attacks in chosen traffic: first it only reports, later it also refuses. pfSense CE is an allowed alternative. Zenarmor stays out.**

```mermaid
flowchart LR
    A["One zone,<br/>or the internet"] --> F{"<b>OPNsense</b><br/>is this<br/>connection listed?"}
    F -- "no" --> X["Refused"]
    F -- "yes, not chosen<br/>for inspection" --> B["The next zone"]
    F -- "yes, and chosen" --> S{"<b>Suricata</b><br/>a known<br/>attack pattern?"}
    S -- "no" --> B
    S -- "yes" --> X
    X -- "event" --> T["Telemetry"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class A,B n
    class F,S k
    class X d
    class T h
```

1. **Both belong to the Network layer.** They count as *one* barrier, because they run on the same machine.
2. **Report first.** Suricata starts in its listening mode, which refuses nothing. It gets the right to refuse after a full business cycle, one group of patterns at a time, beginning with those that gave no false alarm.
3. **Chosen traffic only.** When it refuses, it uses the *divert* mode of OPNsense: a firewall rule sends its traffic through Suricata. We choose traffic from the internet to the Edge zone, traffic that leaves the Edge zone, and what devices send. Inspection is on the inner side of address translation, as OPNsense advises.
4. **No decryption.** TLS and WireGuard stay closed at the firewall. Requests are already open at the edge gateway, where Coraza reads them.
5. **It fails closed.** If Suricata stops in divert mode, OPNsense drops the traffic that was meant for it. OPNsense sets Suricata to ignore *overload*, so that traffic then passes unchecked. We change that setting (`exception-policy`), so that overload refuses as well.
6. **Two machines** form a pair, and one takes over when the other stops.
7. **Management** is reached only through private access. An open-source ruleset, ET Open, is the starting point.
8. **Sources of truth.** Nautobot owns the firewall rules, as before. The choice of attack patterns, and each exception, is in Git with a reason. Ansible delivers both.
9. **Events** go to the Telemetry zone as syslog over TLS. OPNsense can present a certificate, so the entrance can check the sender's name ([ADR-0024](0024-put-envoy-on-the-telemetry-road.md) left this open).
10. **An environment may keep another firewall** if Ansible can configure it and it passes NET-01, NET-08 and NET-09.

## What Suricata can see

Most traffic in KINETIC is encrypted, on purpose. This limits what any inspection engine can do, not only Suricata.

| Traffic | It can judge | It cannot see |
| :-- | :-- | :-- |
| Not encrypted: name lookups, syslog and RADIUS from devices | Everything | – |
| TLS | Addresses, usually the server's name, and a fingerprint of the calling program | The content. With TLS 1.3 also the certificate, and with Encrypted ClientHello the name |
| Mutual TLS between services | The same | The content. Envoy checks the caller |
| WireGuard | That a tunnel exists | All that is inside |

So it catches known harmful addresses, names and programs, and attacks on devices that speak without encryption. It does **not** replace Coraza, and will not recognise a new attack.

## Options considered

**The firewall:**

| Option | For | Against |
| :-- | :-- | :-- |
| **OPNsense** (BSD-2-Clause) | A documented interface for programs, also for rules and for Suricata. An Ansible collection covers rules, Suricata and syslog. Built on FreeBSD, so it shares no kernel with the layers behind it. Two major releases a year | Neither Capirca nor Batfish lists it. Serious flaws were found in 2026, and fixed |
| **pfSense CE** (Apache-2.0) | Also FreeBSD. Maintained: 2.9.2 came on 19 November 2026, the same day as the paid edition. Suricata is available as a package | Ansible changes its configuration file as root, not through an interface. The supplier also sells pfSense Plus, which is not open source |
| A Linux firewall made of nftables | Capirca has a generator. Fits Kairos | Shares the Linux kernel with Cilium and Tetragon, which is gap 3 |
| No choice, as now | Nothing to maintain | ADR-0002 stays open, and nothing can be tested |

**The inspection engine:**

| Option | For | Against |
| :-- | :-- | :-- |
| **Suricata** (GPL-2.0) | Open source, run by a foundation. Part of OPNsense. Rules can be read and tested | Knows programs only by patterns. False alarms need work |
| Zenarmor | Recognises applications and kinds of websites. Easy to use. Paid editions can open TLS | **Not open source for our purpose.** The free edition is for personal, non-commercial use, one user and one gateway, so it fails principle P7. We found no published source code of its engine |
| Both together | Patterns and applications | The supplier says to use *different* interfaces when Suricata refuses traffic: both take packets through netmap, which serves one program at a time. Whether divert mode avoids this is not documented. The licence problem remains |
| Only Zeek, as now | Already chosen. Stands beside the traffic, so it cannot stop it | Records, and refuses nothing. The question was about prevention |

**Zeek stays**, for another task: it records what happened, from a copy of the traffic, on another machine. If the firewall is attacked, Zeek is the witness. Both are not needed on the first day.

**Opening TLS at the firewall** was considered and left out. It would put a key that can imitate every site on the most exposed machine, and all content in one place. [CISA](https://www.cisa.gov/news-events/alerts/2017/03/16/https-interception-weakens-tls-security) warns that such interception can weaken the protection of TLS. It would also break mutual TLS between services.

## Consequences

**Easier:** Testing the road from intent to firewall, because there is a product to test. Seeing attacks on devices that have no agent. Keeping the zones apart when the Linux kernel or Cilium has a flaw. Checking who sends firewall events.

**Harder:**

- **Checking rules before they are deployed.** Batfish does not list OPNsense, and Nautobot's road through Capirca does not either. The intent exporter must write the rules as data for the Ansible collection. To try: let Capirca also write the same rules for iptables, which Batfish can read. That tests the intent, not the device.
- **Finding drift.** We found no support for OPNsense in the library that Golden Config uses. Ansible's check mode compares instead, once a day.
- **Following releases.** The Ansible collection works only with the matching OPNsense version, and its maintainer works without funding. Never update the firewall before the collection.
- **False alarms.** Each refused pattern can stop real work (R6), and each alert needs a person (R7).
- **A machine that is not immutable.** Kairos is Linux, so OPNsense is outside [ADR-0009](0009-build-virtual-machine-hosts-from-immutable-kairos-images.md). It is restored from Git and a backup.

**What we give up:** Suricata reads hostile traffic on the machine that keeps the zones apart. A flaw in it can open or stop the border (new risk R22). A separate machine would be safer, and one more thing to run in the path of all traffic.

**Answers:** the question about platforms in ADR-0002, for the reference environment. **Adds to:** ADR-0015, ADR-0016 and ADR-0024. It reverses none.

## Verification

Nothing has been tested.

1. NET-01, NET-08 and NET-09 pass.
2. Suricata is filled beyond its memory limit. The chosen traffic is refused, not passed unchecked.
3. A *refused* attack is found in the log store. OPNsense writes some records of dropped packets only to its own log, so this needs a look.
4. The Envoy at the Telemetry entrance accepts syslog from the firewall's certificate, and refuses another one.
5. The firewall gets updates and attack patterns without a direct way to the internet. We found no proxy setting in its documentation, so it may need a mirror of our own.
6. One rule travels from Nautobot to OPNsense, and a change by hand is reported within a day.

## Sources

Read on 2026-12-26.

- [OPNsense: licence](https://docs.opnsense.org/legal.html), [release 26.7](https://forum.opnsense.org/index.php?topic=52375.0)
- [OPNsense: intrusion prevention](https://docs.opnsense.org/manual/ips.html), with the modes, the advice on interfaces, and the limits of syslog and of ET Open
- [OPNsense: firewall rules](https://docs.opnsense.org/manual/firewall.html), "when the service is not running, packets will be dropped"
- [OPNsense 26.7.11: settings for Suricata](https://github.com/opnsense/core/blob/26.7.11/src/opnsense/service/templates/OPNsense/IDS/suricata.yaml), with `exception-policy: ignore`
- [OPNsense: remote logging](https://docs.opnsense.org/manual/settingsmenu.html), [redundant pair](https://docs.opnsense.org/manual/how-tos/carp.html), [interface for programs](https://docs.opnsense.org/development/api/core/firewall.html)
- [CVE-2026-44194](https://www.tenable.com/cve/CVE-2026-44194), one of the flaws of 2026. It needs an account with high rights
- [Ansible collection for OPNsense](https://github.com/O-X-L/ansible-opnsense) (GPL-3.0), and [for pfSense](https://github.com/pfsensible/core) (GPL-3.0-or-later)
- [pfSense: versions and dates](https://docs.netgate.com/pfsense/en/latest/releases/versions.html), [packages](https://docs.netgate.com/pfsense/en/latest/packages/list.html), [licence](https://github.com/pfsense/pfsense/blob/master/LICENSE)
- [Suricata: licence](https://github.com/OISF/suricata/blob/main-8.0.x/LICENSE), [overload](https://docs.suricata.io/en/latest/configuration/exception-policies.html), [encrypted traffic](https://docs.suricata.io/en/latest/configuration/suricata-yaml.html)
- [Zenarmor: editions](https://www.zenarmor.com/docs/introduction/zenarmor-editions), [use beside Suricata](https://www.zenarmor.com/docs/support/faq-compatibility)
- [Batfish: supported devices](https://github.com/batfish/batfish#supported-network-device-and-operating-system-list), [Capirca: generators](https://github.com/google/capirca), [netutils: names of platforms](https://github.com/networktocode/netutils/blob/develop/netutils/lib_mapper.py)
- [RFC 8446, TLS 1.3](https://www.rfc-editor.org/rfc/rfc8446): the server's certificate is encrypted
- The choice of traffic, the order of steps and the comparison are our own assessment.
