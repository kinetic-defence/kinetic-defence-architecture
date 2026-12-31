# 34. Reach consoles out of band with Guacamole when identity services are down

Date: 2026-12-30

## Status

Accepted

Amends [15. Divide the environment into five zones, with default deny between them](0015-five-zones-with-default-deny-between-them.md): the island is a named exception outside the zones

## Context

Daily administration needs many parts at once: NetBird, Keycloak, the internal directory, OPA and, with [ADR-0032](0032-give-end-user-devices-their-own-identity-starting-with-linux-administrator-workstations.md), SPIRE. That is right for normal days. It also means that when one of them fails, nobody can sign in to repair it.

[EN4 of the runway](../arc42/07-runway.md#en4-let-people-in-one-way) asks for a *local way in* that works while NetBird is stopped. It does not say what that is. Without an answer, somebody drives to the site and puts a cable into a switch. That is slow, and it is not safe either: a free port asks nobody who they are and records nothing.

**Out of band** means over a road that shares nothing with the road that it must repair.

## Decision

**Apache Guacamole gives named people a safe, recorded way to the consoles when the normal identity and access services cannot be reached. It has its own accounts, its own second factor and its own network, and depends on no other part of KINETIC. It is not used for daily administration.**

```mermaid
flowchart LR
    P["Named person,<br/>listed computer"]
    subgraph N["Normal road"]
        NB["NetBird"] --> KC["Keycloak, OPA"]
    end
    subgraph O["Out-of-band island: own line, own accounts, own clock"]
        W["WireGuard<br/>fixed list of keys"] --> G["Guacamole<br/>password and<br/>one-time code"]
    end
    P -- "every day" --> NB
    P -. "only when the normal<br/>road is broken" .-> W
    KC --> M["Management<br/>interfaces"]
    G --> C["Consoles of hosts,<br/>firewalls, switches"]
    C -- "repair" --> N
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class NB,KC k
    class W,G d
    class P,M,C n
```

### Three proofs, none of them from Keycloak

| Proof | Checked by | Stops |
| :-- | :-- | :-- |
| A key on a listed computer | WireGuard, with a fixed list and no control server | Everybody on the internet. Guacamole itself is never visible there |
| A password | Guacamole, in its own database | Somebody who has the computer |
| A one-time code (TOTP) | Guacamole | Somebody who has the computer and the password |

A code of this kind *can* be phished, unlike the hardware key of [ADR-0030](0030-separate-everyday-privileged-and-root-access-into-three-trust-chains.md). The WireGuard key makes up for it: a stolen password and code are of no use without it.

### Rules

1. **Nothing shared.** Its own line to the outside, firewall, address names, certificate, clock and backup. One-time codes need the right time, so the clock matters.
2. **An island outside the five zones,** and the only exception to [ADR-0015](0015-five-zones-with-default-deny-between-them.md). It cannot stand in a zone, because it must not depend on anything that it is there to repair. It is no sixth zone: it holds nothing else, and default deny holds at its border too. It reaches the consoles, and sends its alerts and events out. Nothing else leaves it, and no zone can open a connection to it.
3. **Consoles, not services.** Serial consoles, the management ports of servers, and the consoles of firewalls and switches.
4. **Guacamole stores no password of a target.** Each console asks for its own local account. Those passwords are sealed offline, and are changed after each use. Whoever breaks into Guacamole then still stands before a locked door.
5. **Few people.** Two to five, by name, with no shared account. Making an account takes two people.
6. **Every touch raises an alert at once,** also when nobody gets in. See below. The session is recorded on the island, and copied to Telemetry.
7. **What is changed by hand goes back to Git** (P6).
8. **It is practised every three months,** with Keycloak and NetBird really switched off.

### Every touch raises an alert

This road is silent on normal days. Any sign of life on it is therefore news: a real emergency, a drill, or an intruder.

| What happens | Alert | Who is told |
| :-- | :-- | :-- |
| **Somebody connects:** a listed key opens the WireGuard tunnel, or anything at all reaches Guacamole | High, at once | Those on duty, and everybody on the list of named people |
| **Somebody tries to sign in,** whether it succeeds or fails | Highest, at once. Repeated every 5 minutes until a person has confirmed it | The same, and those who are responsible for security |
| **A console is opened** | Highest, with the name of the person and the console | The same |
| **The island falls silent,** or its sign of life is missing | High | Those on duty |

```mermaid
flowchart LR
    I["Island:<br/>connection, sign-in,<br/>console"] --> C["Collector and<br/>VictoriaLogs"] --> V["vmalert"] --> A["Alertmanager<br/>no waiting"] --> N["ntfy<br/>highest priority"] --> H["People"]
    I -- "second road, always:<br/>mobile network" --> H
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class C,V,A,N k
    class I d
    class H n
```

- **Two roads, both used every time.** The normal one is that of [ADR-0027](0027-show-telemetry-with-perses-and-alert-with-vmalert.md): vmalert, Alertmanager and ntfy. The island is needed most when those may be down as well, so it also sends a short message by itself, over the mobile network.
- **No waiting and no grouping.** Alertmanager sends these alerts without its usual delay (`group_wait: 0s`), and they are not held back by other alerts.
- **Never silenced,** not even for a drill. A drill is announced, and people check that the alert came.
- **Nobody expected it?** Then it is treated as an attack: the line of the island is closed first, and questions come after.
- **Noise from the internet is counted, and wakes nobody.** WireGuard does not answer a sender without a listed key, so scanners never reach Guacamole. If they raised this alert, people would learn to ignore it.

### How it fits the other decisions

- **[ADR-0033](0033-separate-identity-management-from-access-management.md), identity apart from access:** this is a deliberate exception. Guacamole here holds the accounts *and* checks them, because it must work when both sides are gone. That is why it opens only consoles, for a few people, and loudly.
- **[ADR-0031](0031-govern-the-identities-of-people-and-ai-agents-with-midpoint.md), leavers:** midPoint cannot close these accounts. It keeps the list of names and reminds a person, who removes the account and the WireGuard key by hand on the same day.
- **[ADR-0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md), suspension:** the island does not ask the list of suspended identities. A suspended person who is on the list is closed there by hand.
- **The emergency account of each Keycloak** (ADR-0030) stays. It repairs the settings of a Keycloak that runs. This road repairs a Keycloak, or anything else, that does not.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **Guacamole on an island of its own** (Apache-2.0) | Needs only a browser. Its own accounts, one-time codes, blocking of repeated attempts, and recording. Speaks SSH, telnet, VNC and RDP | A Java application with a database, for rare use. The latest release that we found, 1.6.0, is from June 2025 |
| An SSH jump host with hardware keys | Much smaller, and the key cannot be phished. **The way back if Guacamole proves too heavy** | Text consoles only. Recording needs another tool |
| Guacamole with sign-in through Keycloak | One account for each person | Fails together with what it must repair |
| Somebody goes to the site | Needs no system at all. Stays the last resort | Slow. A cable in a switch asks nobody who they are |
| A second NetBird | Known product | One more control server that can fail in the same way |

## Consequences

**Easier:** Repairing NetBird, Keycloak, SPIRE or a firewall from a distance. Knowing who used the emergency road, and what they did.

**Harder:**

- **A second road to the most powerful interfaces.** It must be updated and watched although it is hardly used.
- **A second line,** from another supplier if possible, at each site.
- **Accounts by hand,** for people and for consoles.
- **The second road for alerts** is a small part of our own or a bought one, and is not chosen yet.

**Not solved:**

- **Management ports that offer only a web page.** Guacamole does not show web pages by itself. It needs a small desktop with a browser on the island, or a port that offers SSH.
- **Confirming an alert.** ntfy has no way to do it (ADR-0027). Until TEL-09 is solved, a person confirms in another place, and that stops the repeats.
- **Cloud environments** have no console port. Their own emergency accounts need a separate answer.
- **A fire or a power cut at the site** takes the island as well, unless it has its own power.

**Follows from this decision:** ADR-0015's zones and flow matrix, sections 5 to 8, the Edge layer, joints J43 and the local way in of EN4, a new risk for the second road, and the C4 model. None of these has been changed yet.

## Verification

Nothing has been built or tested. Before this counts as working, show that:

1. with NetBird, Keycloak, the directory, OPA, SPIRE, the internal name service and Telemetry switched off, a named person reaches a console from outside;
2. a scan from the internet does not find Guacamole;
3. a right password and code from a computer that is not listed are refused, and so is a listed computer without the code;
4. Guacamole's database and settings contain no password of a console;
5. the island reaches only the listed consoles and the places that receive its alerts and events, and no zone reaches the island;
6. a connection without a sign-in, a failed sign-in and a successful one each reach a phone within a minute, through Alertmanager and ntfy, and again over the second road with Telemetry switched off;
7. an alert that nobody confirms is repeated, a silence in Alertmanager does not stop the second road, and an island that is switched off raises an alert;
8. an account and its key are removed within a day after a person leaves;
9. Keycloak is started again over this road, with the time written down.

Checks 1 to 7 still have to become numbered requirements.

## Sources

Read on 2026-12-30.

- Apache Guacamole 1.6.0: [accounts in its own database](https://guacamole.apache.org/doc/gug/jdbc-auth.html), [one-time codes](https://guacamole.apache.org/doc/gug/totp-auth.html), [blocking repeated attempts](https://guacamole.apache.org/doc/gug/auth-ban.html), [recording](https://guacamole.apache.org/doc/gug/recording-playback.html), [protocols](https://guacamole.apache.org/doc/gug/configuring-guacamole.html) and [releases](https://guacamole.apache.org/releases/)
- [WireGuard: protocol](https://www.wireguard.com/protocol/): each side knows the other by its public key, and does not answer strangers
- [Alertmanager: `group_wait` and repeats](https://prometheus.io/docs/alerting/latest/configuration/), and [ntfy: priorities](https://docs.ntfy.sh/publish/#message-priority)
- The rules, the numbers and the comparison of the options are our own assessment. The numbers are starting points.
