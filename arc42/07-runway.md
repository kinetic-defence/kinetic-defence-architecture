---
type: architecture
scope: Architecture
subject: "The architectural runway: twelve enablers, their order, and the evidence that each one works"
artifact: arc42-07-runway
status: draft
owner: "@atterdag"
concepts: [arc42, architectural-runway, roadmap]
tags: [architecture, kinetic, arc42]
sources:
  - "[SAFe: Architectural Runway](https://framework.scaledagile.com/architectural-runway/)"
  - "[FBI FLASH-20261113-001, ARTEX](https://www.ic3.gov/csa/2026/261113.pdf)"
date: 2026-12-24
---

# 7. Architectural runway

Part of the [arc42 documentation](README.md).

**You learn here:** what to build first so that nothing has to be built twice, and how to know that each step works before the next one starts.

An aircraft needs enough runway *before* it can take off. An **architectural runway** is the technical foundation that later work needs, laid just ahead of that work ([SAFe](https://framework.scaledagile.com/architectural-runway/)). Each piece of it is an **enabler**: it protects little by itself, and makes the next protection possible.

## The short answer

**Lay twelve enablers in eight steps. Begin with a question, not with a platform: do the doubtful joints work?** Every step ends with a gate of four yes-or-no questions. One "no" stops the steps that depend on it, and nothing else.

![The runway: twelve enablers in eight steps](../assets/diagrams/runway.svg)

Read it from left to right. Enablers in the same column can be built at the same time.

| What an organisation gains | After |
| :-- | :-- |
| It knows whether the design works, before paying for a platform | EN1 |
| It can rebuild its control platform from nothing, also after an attack | EN3 |
| Administration is no longer reachable from the internet | EN4 |
| A person is told about an attack within a known time | EN6 |
| Stolen passwords and stolen services open far less | EN9, EN10 |
| It can *show* that the second barrier holds | EN12 |

**No dates and no effort are given,** because the environment, the team and the budget are not known. The order does not depend on them.

### Do not wait for the runway

Two actions need none of this, and close the doors that attackers try first. Do them now, with what is already there:

- take management pages off the internet;
- require a phishing-resistant sign-in for administrators.

## How the runway relates to the build phases

The [build order](07-deployment-view.md#75-build-order) has phases that each deliver a benefit. The runway shows what lies under them. The [integration assessment](08-integration.md) found two mistakes in the earlier order, and both are corrected:

| Earlier order | Problem | Now |
| :-- | :-- | :-- |
| Clusters accept only signed policy in phase 2, but the signing key came in phase 3 | The check had nothing to check | Signing is in the new phase 0 |
| Collectors use mutual TLS in phase 2, but certificates came in phase 3 | The logs had no protected road | SPIRE starts in phase 2, before the logs |

```mermaid
flowchart LR
    P0["<b>0. Prepare</b><br/>EN1, EN2, EN3"] --> P1["<b>1. Close and count</b><br/>EN4, EN7"]
    P0 --> P2["<b>2. See</b><br/>EN5, EN6, EN8"]
    P1 --> P4["<b>4. Enforce</b><br/>EN10, EN12"]
    P2 --> P3["<b>3. Prove identity</b><br/>EN9"] --> P4
    P4 --> P5["<b>5. Automate</b><br/>EN11"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class P0 d
    class P1,P2,P3,P4,P5 k
```

## The enablers

Each has a benefit we expect, and four questions. The gate is open when all four answers are "yes", with a link to the evidence. Only EN1 has answers so far.

### EN1. Prove the joints

**Benefit we expect:** if we try the doubtful joints on throwaway machines first, a wrong choice costs a test and not a rebuilt platform.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Do Flux, Kyverno and Kairos each accept one image that was signed through OpenBao and stored in Forgejo, and refuse it unsigned? | J04 to J07 |
| 2 | Does OpenBao give a credential to a job of the protected branch, and refuse a job of a pull request? | J02, J03 |
| 3 | Does Tetragon block a file write on the chosen Kairos base and kernel? | ADR-0009 |
| 4 | Does the web firewall refuse a test attack, and is its memory level after a day of load? | J20 |

**Answers so far**, from a [test on throwaway machines](08-integration.md#what-the-first-test-showed):

| | Answer |
| :-: | :-- |
| 1 | **Partly.** Flux and Kyverno: yes. Kairos' own check: no. [ADR-0025](../adr/0025-let-kyverno-check-every-image-that-upgrades-a-cluster-node.md) makes Kyverno check host images |
| 2 | **Yes**, if the OpenBao role names the workflow file |
| 3 | **Yes**, on Ubuntu 26.04 with kernel 7.0 |
| 4 | **Yes**, at 200 requests a second. Memory was level for almost 23 hours, when the test was cut short ([finding 7](08-integration.md#7-the-web-firewall-needs-a-trial)) |

**If the answer is no:** (1) try the older signature form, then a separate registry. (2) GitLab's own product [already signs in to OpenBao](../adr/0020-allow-gitlab-in-place-of-forgejo.md). (3) Choose another base. (4) See [finding 7](08-integration.md#7-the-web-firewall-needs-a-trial).

### EN2. Plant the seed

**Benefit we expect:** if the first machines come from a small seed that is described in Git, the platform has a known beginning, and can be started again after a disaster.

**Needs:** EN1. The decision is [ADR-0023](../adr/0023-start-from-a-temporary-seed-and-rebuild-from-it.md).

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Does a host refuse an upgrade that is not signed? | KRN-06 |
| 2 | Does the platform cluster apply a signed policy bundle, and ignore an unsigned one? | INT-07 |
| 3 | Is all traffic between nodes encrypted from the first day? | NET-07 |
| 4 | Is a change to a running host gone after a reboot, and does a host with a broken image go back by itself? | KRN-07, KRN-08 |

New zones refuse everything that is not listed from their first day. They have no old traffic that could break.

### EN3. Hand over to signed delivery

**Benefit we expect:** if the platform builds, signs and restores itself, one stolen account or one lost machine cannot change or stop everything.

**Needs:** EN2, and a decision on where OpenBao's [automatic key](08-integration.md#5-a-restart-locks-openbao) lives.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Has the platform rebuilt every image and bundle with its own key, and is everything signed by the seed now refused? | INT-13 |
| 2 | Does a job that tests a proposed change find no secret and no way to production, and is a merge with a secret refused? | INT-08, KRN-01 |
| 3 | Were OpenBao, its signing key and Forgejo restored in isolation, from a copy that production credentials cannot delete? | IDN-05, TEL-04 |
| 4 | Is an OpenBao server that restarts back in service without waiting for people? | J36 |

### EN4. Let people in, one way

**Benefit we expect:** if administrators have one way in, with a sign-in that cannot be phished, the most valuable accounts are out of reach from the internet.

**Needs:** EN3.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Does a scan from outside find no management interface, and does a normal client reach none from inside? | EDG-01, NET-04 |
| 2 | Is an administrator who has only a password refused? | EDG-02 |
| 3 | Does the emergency account work while Keycloak is stopped, and is its use noticed? | J43 |
| 4 | Does the local way in work while NetBird is stopped? | ADR-0016 |

### EN5. Give every part an identity

**Benefit we expect:** if programs prove who they are with certificates that expire in hours, there are fewer passwords to steal, and a stolen proof is soon worthless.

**Needs:** EN3.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Does a certificate expire within the set time, and is one from the test environment refused in production? | IDN-02, IDN-06 |
| 2 | Are the registrations on the server exactly those in Git? | IDN-03 |
| 3 | Can a workload read its own secret, and not that of another? | IDN-04, J17 |
| 4 | Can the SPIRE server of a cluster stop for an hour without one failed call? | [Section 10.2](10-quality-requirements.md#102-scenarios) |

### EN6. Build the road to a person

**Benefit we expect:** if every refusal reaches a named person quickly, an attack is met while it is still small. The FBI reports intrusions with [privileged access in under three hours](https://www.ic3.gov/csa/2026/261113.pdf).

**Needs:** EN5. The decision is [ADR-0024](../adr/0024-put-envoy-on-the-telemetry-road.md).

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Is the gateway closed to a workload that has a certificate but is not listed, and is no sender or reader able to delete an event? | TEL-06, J30 |
| 2 | Is a silent source noticed, also when the whole zone is silent, and do events arrive after a broken connection? | TEL-03, TEL-07 |
| 3 | Does a test alert reach a named person, with a written action, within the set time? | TEL-02, TEL-09 |
| 4 | Has a scheduled restore succeeded? | TEL-05 |

For three attacks in the [threat model](08-threat-model.md), a person *is* the second barrier: password spraying, stolen tickets, and misuse of a service identity. Gate 3 is what protects against them. The time limit is not set yet. We suggest to measure first, and then to stay far below three hours.

Gate 3 is also tried while Perses is stopped: a warning must not depend on the screens ([ADR-0027](../adr/0027-show-telemetry-with-perses-and-alert-with-vmalert.md)). Analysts' sign-in (J44) is tested here. So is Wazuh (J35), if it is wanted.

### EN7. Count the network

**Benefit we expect:** if every system is known and has an owner, forgotten ones cannot be the way in.

**Needs:** EN4, so that Nautobot is never exposed.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Is every system that a scan finds also in Nautobot? | INT-02 |
| 2 | Is a change by hand on a test device reported within a day? | INT-05, J42 |
| 3 | Is Nautobot reachable only through private access, and does it hold no device credential? | INT-06, J18 |
| 4 | Is there a list of the firewall platforms in use, and was each one tried with Capirca, Ansible, Batfish and a Rust client? For OPNsense: does a rule from Nautobot arrive through Ansible, and is a wrong rule found first? | ADR-0002, ADR-0028, J40, J41 |

### EN8. Watch before blocking

**Benefit we expect:** if we see the real traffic before we refuse any, enforcement stops attackers and not colleagues.

**Needs:** EN6.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Did every new policy start in observe mode, and do events from the hosts themselves arrive? | KRN-05, KRN-14 |
| 2 | Was at least one full business cycle observed, including month-end jobs? | R6 |
| 3 | Is everything that a policy *would* have refused explained: listed, or unwanted? | R6 |
| 4 | Do known attack techniques run in the test environment, with a verdict that comes from the log store only? | TEL-08, J46, J47 |

### EN9. Prove every call

**Benefit we expect:** if each call across a border shows who calls and for whom, one stolen service no longer opens the next.

**Needs:** EN6. Without it nobody sees what is refused.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Is a call across a cluster border refused without a certificate, and when the caller is not listed? | CTL-01, CTL-02 |
| 2 | Is an expired user token refused? | CTL-03, J22 |
| 3 | Is a request refused while OPA is stopped, and does a broken policy fail in the pipeline? | CTL-04, CTL-05 |
| 4 | Is there a list of all remaining fixed credentials, each with an owner and an end date? | IDN-01 |

### EN10. Refuse by default, one zone at a time

**Benefit we expect:** if only listed actions are possible, an intruder is stopped without waiting for a person.

**Needs:** EN7, EN8 and EN9.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Is one attempt refused for every empty cell of the flow matrix, for a metadata address, and for a direct call to the outside? | NET-01, NET-03, NET-06, EDG-05 |
| 2 | Does the edge refuse a test attack and too many requests, does Suricata refuse a test pattern, and has every port one owner of its HTTP rules? | EDG-03, EDG-04, NET-02, NET-08, NET-09 |
| 3 | Are an unsigned image, a shell in a web service, a forbidden write and a container without limits refused, and does nothing new start without Kyverno? | KRN-02, KRN-03, KRN-04, KRN-09 to KRN-13 |
| 4 | Is each of these refusals in the log store, and do they continue with Nautobot, Forgejo and Flux stopped? | TEL-01, INT-09 |

### EN11. Automate network change

**Benefit we expect:** if a firewall rule goes from request to device without typing, changes are faster, and each has a reason and an approver.

**Needs:** EN7 and EN10. **Own code:** the intent exporter and the Batfish client.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Has every item one source of truth, and every rule an owner and a reason? | INT-01, NET-05 |
| 2 | Does an unapproved change in Nautobot reach no device? | INT-04, J38, J39 |
| 3 | Has every change in production a matching run of the pipeline? | INT-03 |
| 4 | Is a wrong rule, planted on purpose, refused before anyone is asked to approve it? | J40 |

### EN12. Prove the second barrier, again and again

**Benefit we expect:** if the main promise of the design is tested every week, a weakened layer is found by us and not by an attacker.

**Needs:** EN10.

| | Gate | Checks |
| :-: | :-- | :-- |
| 1 | Does each row of the threat model hold with its first barrier switched off? | INT-10 |
| 2 | In the three rows where a person is the second barrier, was the person told within the set time? | TEL-09 |
| 3 | Is the closed range unable to reach another environment or an unlisted address? | INT-11 |
| 4 | Can a run of the autonomous attacker be stopped without the help of the tool? | INT-12 |

Questions 3 and 4 count before the first run of an autonomous attacker ([ADR-0022](../adr/0022-test-every-layer-continuously-in-three-ways.md)). Without such an attacker, the first two are enough.

## Proposed: six more enablers

ADRs 0029, 0031, 0032, 0036 and 0037 are proposed and not accepted. ADRs 0030, 0033, 0034, 0038 and 0039 are accepted. **This section shows where they would fit, so that the order can be judged together with the decisions.** The twelve enablers above stay as they are. The numbers 13 to 18 are names, and not the order.

```mermaid
flowchart LR
    E1["EN1<br/>Prove the joints"] --> E2["EN2<br/>Seed"] --> E3["EN3<br/>Signed delivery"]
    E2 --> E13["<b>EN13</b><br/>Out-of-band road"] --> E4["EN4<br/>One way in,<br/>three realms"]
    E3 --> E14["<b>EN14</b><br/>Privileged<br/>directory"] --> E4
    E3 --> E5["EN5<br/>Workload identity"] --> E6["EN6<br/>Road to a person"]
    E6 --> E8["EN8<br/>Watch"]
    E6 --> E9["EN9<br/>Prove every call"]
    E4 --> E7["EN7<br/>Count"]
    E4 --> E15["<b>EN15</b><br/>Govern identities"]
    E7 --> E17["<b>EN17</b><br/>Device identity"]
    E9 --> E17
    E15 --> E16["<b>EN16</b><br/>Suspend and<br/>reauthorise"]
    E8 --> E16
    E9 --> E16
    E6 --> E18["<b>EN18</b><br/>Decoys"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef p fill:#475569,stroke:#A5C0FF,color:#FFFFFF,stroke-dasharray:5 4
    class E1,E2,E3,E4,E5,E6,E7,E8,E9 k
    class E13,E14,E15,E16,E17,E18 p
```

EN10 to EN12 follow as before, and are left out here.

### Why this order

- **The way to repair comes before the door is closed.** EN13 needs no other identity service, so it can be built early. EN4 then closes all other ways in.
- **The directory comes before Keycloak, and midPoint after it.** The privileged realm needs accounts, and administrators of midPoint sign in through that realm. If midPoint had to come first, each would wait for the other. So two people make the first few privileged accounts by hand in EN14, and midPoint takes them over in EN15.
- **Suspension comes late.** It needs the places that refuse (EN9), a known normal state (EN8), and the relation between a person and their accounts (EN15). Before that, a person suspends by hand.
- **Devices need three things:** the list of devices (EN7), the realm of administrators (EN4) and the check of calls (EN9).
- **Decoys can start early.** False credentials need only the road to a person (EN6), and cost little. The labyrinth waits for EN16, because an intruder is led there only after everything real is closed.
- **AI agents wait for EN15 and EN9.** Before that they would have no owner on record, and nobody would check their calls.

### Test these first, as part of EN1

Five doubts can overturn a decision. Each can be tried on throwaway machines, without the rest of the platform.

| Question | Decides | If the answer is no |
| :-- | :-- | :-- |
| Can a directory let midPoint switch an account off, and refuse to let it switch one on? **Yes, OpenLDAP can**, [under four rules](../adr/0031-govern-the-identities-of-people-and-ai-agents-with-midpoint.md#what-the-test-showed-on-30-december-2026) | [ADR-0031](../adr/0031-govern-the-identities-of-people-and-ai-agents-with-midpoint.md) | Look again at midPoint for privileged accounts |
| Can NetBird be closed for its own passwords? | [ADR-0030](../adr/0030-separate-everyday-privileged-and-root-access-into-three-trust-chains.md) | Another product for private access |
| Can midPoint create the client of an AI agent in Keycloak, without rights over other clients? | [ADR-0033](../adr/0033-separate-identity-management-from-access-management.md) | A small service in between |
| Can a normal browser show the identity of its device? | [ADR-0032](../adr/0032-give-end-user-devices-their-own-identity-starting-with-linux-administrator-workstations.md) | A certificate in the TPM, without SPIRE |
| Is a suspended identity refused at its next request, while its token is valid? | [ADR-0029](../adr/0029-suspend-a-suspect-identity-until-it-is-reauthorised.md) | Shorter lifetimes, and suspension by hand |

### Gates

| Enabler | Needs | 1 | 2 | 3 | 4 |
| :-- | :-- | :-- | :-- | :-- | :-- |
| **EN13. Out-of-band road** ([ADR-0034](../adr/0034-reach-consoles-out-of-band-with-guacamole-when-identity-services-are-down.md)) | EN2 | Is a console reached with every identity service switched off? | Is it invisible from the internet? | Do a connection and a failed sign-in each reach a phone over the second road? | Does Guacamole hold no password of a console? |
| **EN14. Privileged directory** ([ADR-0030](../adr/0030-separate-everyday-privileged-and-root-access-into-three-trust-chains.md)) | EN3 | Is it restored from a backup in isolation? | Does a new privileged account need two people? | Is it independent of the everyday sign-in service? | Is every account named, with an owner? |
| **EN15. Govern identities** ([ADR-0031](../adr/0031-govern-the-identities-of-people-and-ai-agents-with-midpoint.md)) | EN4 | Is a leaver closed in both chains in one run? | Are midPoint's own credentials unable to open privileged access? | Does a run that closes too many accounts stop? | Does an agent without an owner get no token? |
| **EN16. Suspend and reauthorise** ([ADR-0029](../adr/0029-suspend-a-suspect-identity-until-it-is-reauthorised.md)) | EN8, EN9, EN15 | Is each kind of identity refused at its next request? | Does each level give trust back only in its own way? | Did it watch for a full business cycle first? | Can the controller change nothing else? |
| **EN17. Device identity** ([ADR-0032](../adr/0032-give-end-user-devices-their-own-identity-starting-with-linux-administrator-workstations.md)) | EN4, EN7, EN9 | Is a valid session refused from a device that is not listed? | Does a copied disk give no identity? | Is Tetragon's silence noticed? | Have those who represent the staff been heard? |
| **EN18. Decoys** ([ADR-0036](../adr/0036-slow-watch-and-steer-an-intruder-instead-of-only-refusing.md)) | EN6, and EN16 for the labyrinth | Does a used false credential reach a person in time? | Can nothing real be reached from a decoy? | Does the attacker in the closed range need longer with decoys? | Do other alerts still arrive while decoys are flooded? |

After EN6, question 3 of EN13 is asked again: the same alerts must then also arrive through Alertmanager and ntfy.

**EN4 changes as well:** it brings three realms on two Keycloaks in place of one, and its question 4 is answered by EN13. [ADR-0033](../adr/0033-separate-identity-management-from-access-management.md) has no enabler of its own. Its checks belong to the gates of EN4 and EN15. Nor has [ADR-0037](../adr/0037-treat-every-change-as-hostile-until-it-has-passed-the-gates.md): its gates for changes belong to EN3, because everything after it is delivered through them, and its check at admission to EN10. The declared roles of [ADR-0038](../adr/0038-trust-nothing-by-itself-and-act-when-anything-leaves-its-declared-role.md) are watched in EN8 and enforced in EN10. [ADR-0039](../adr/0039-let-the-called-service-check-the-identity-of-its-caller.md) adds to the gates of EN9: a call inside a cluster without a proof is refused by the service. Its question about SPIRE belongs to EN5: can the server stop for an hour?

### From runway to roadmap

The runway gives the order, and not the dates. What comes now, next and later is in the [intentional architecture](04-intentional-architecture.md#now-next-later). The tasks are issues in the implementation repositories, and not here. For a plan, each enabler becomes one piece of work with an owner, its four questions as the definition of done, and the enablers that it needs as its only dependencies. Dates follow from the team and the budget.

A gate also judges the *product*. [ADR-0035](../adr/0035-judge-each-product-by-the-capability-that-it-provides.md) proposes that this does not end when the gate opens: each product is judged again at every new version, every three months and every year.

## Where the runway can stop

A runway that is longer than the planes need is waste. These are sensible places to stop, or to pause:

| Stop after | You have | You accept |
| :-- | :-- | :-- |
| EN4 and EN7 | A closed entrance, signed delivery, a complete inventory | Nobody sees an attack |
| EN8 | The same, and a person who is told | Nothing inside is stopped automatically |
| EN10 | Every layer in force | Nothing *shows* that the second barrier holds. Firewall rules need manual work |

## Decisions that the runway waits for

| Decision | Before | Who |
| :-- | :-- | :-- |
| Base distribution and kernel for Kairos | EN1 | Whoever builds the environment |
| Where OpenBao's automatic key lives | EN3 | Maintainer, for the reference |
| Longest time from attack to alert | EN6 | Whoever answers the alerts |
| Firewall platforms besides OPNsense | EN7 | Whoever builds the environment |
