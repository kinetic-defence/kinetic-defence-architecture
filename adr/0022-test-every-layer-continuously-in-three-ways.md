# 22. Test every layer continuously, in three ways

Date: 2026-12-24

## Status

Accepted

## Context

KINETIC assumes that each layer will fail and that the next one holds. Nothing in the design tests that. [Section 10](../arc42/10-quality-requirements.md) has checks for single controls, and none has been run. The mapping of threats to layers is marked as untested in [section 11](../arc42/11-risks-and-technical-debt.md#113-technical-debt).

The [reference threat](../arc42/08-threat-model.md#the-reference-threat) is an attacker with AI agents, and ARTEX is its documented example. The maintainer asked on 2026-12-24 for several tools for this capability, ARTEX among them. The argument: a tool that has entered real systems gives more authentic evidence.

No single tool answers all three questions:

| Question | Kind of test | Same result each time? |
| :-- | :-- | :-- |
| Does this control stop or see this technique? | **Known technique** | Yes, so a change in the result means a change in the defence |
| What happens when this part is gone? | **Failure** | Yes |
| Is there a way in that nobody listed? | **Autonomous attacker** | No. A success proves a gap, but a failure proves nothing |

### What the evidence says about ARTEX

- **For.** It was used in confirmed intrusions, some with privileged access in under three hours. It is what we defend against. The fork BaaRai/ARTEX is active: version 0.7.2 is from 14 December 2026, under AGPL-3.0, with a list of contents (SBOM) and proof of origin for each release.
- **Being used in attacks is not unique to it.** Google reports the same of Strix, and Unit 42 of Cairn.
- **Its own verdict is weak evidence.** Check Point found that successes which agents reported in one campaign were invented. A survey of 51 reported events found no source that tests the agents' results systematically.
- **Its limits are not a border.** The gate that refuses unapproved targets is off by default for some tasks. The project has published dozens of advisories since November 2026, and several let an agent get past its limits.
- **The supply chain is a target.** A trojanised ARTEX image from another publisher was on Docker Hub until 5 November 2026.
- **One account, BaaRai, wrote about half of the fork's commits.** We found no independent code review of the fork, and no statement of who is behind the account.

## Decision

**Every layer is tested in three ways: with known techniques, by removing parts, and by an autonomous attacker that runs only in a closed test range.**

| Kind | Project | Where | When |
| :-- | :-- | :-- | :-- |
| Known technique | Atomic Red Team (MIT) | Test environment | After each change to a control, and every week |
| Failure | Chaos Mesh (Apache-2.0) | Test environment | Every week |
| Autonomous attacker | ARTEX, fork BaaRai/ARTEX (AGPL-3.0), with Strix (Apache-2.0) as second opinion | Closed range only | Before a release of the design, and every quarter |

The intervals are starting points.

1. **One test for each row of the threat model.** Run it with every layer in place. Then switch off the first barrier and run it again. The next layer must stop it, and Telemetry must show it both times. Where Telemetry *is* the next layer, nothing stops the attack, so a person must be told in time. This is the test of defence in depth.
2. **Telemetry is the judge, never the tool.** An attacker's success counts only when a planted marker was reached. A defence counts only when the refusal is found in the log store.
3. **The range is an environment of its own**, built from the same Git repository, with invented data. It has its own trust domain ([ADR-0014](0014-one-spiffe-trust-domain-per-environment.md)) and the five zones ([ADR-0015](0015-five-zones-with-default-deny-between-them.md)). No route leads from it to another environment.
4. **Production runs neither attack tools nor fault injection.** It runs only the harmless checks of the requirements, such as TEL-01.
5. **The attacker brings no trust with it.** Conditions for ARTEX and Strix:
   - Build from a reviewed commit, pinned, and in our own registry. No image from elsewhere.
   - A dedicated host in the range, destroyed after each run. Credentials end with the run.
   - No console outside the range. People reach it through private access.
   - Targets and time limit are in Git, and a second person approves them. Firewalls outside the tool enforce them.
   - The language model runs in the range. A hosted model needs one named destination in the outbound proxy, and an approval, because prompts carry findings.
   - Usage reporting is off, and the range's firewall refuses it anyway.
   - The stop switch is outside the tool: cut the range's network and stop its hosts. Test it before the first run.
6. **Order.** Known techniques start when Telemetry can see them (phase 2). Failure tests start with enforcement (phase 4). The autonomous attacker comes last, when both pass.
7. **Not a new layer.** The tools belong to Intent, which starts the tests. Telemetry judges them.

If either attacker fails a condition, it is left out, and the other two kinds continue.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **Three kinds, attacker in a closed range** | Repeatable proof, and a search for the unknown. Uses the real reference threat without trusting it | Three tools and a second environment to run |
| Known techniques and failures only | Safest and cheapest. Repeatable | Finds only what somebody listed. Does not test against the reference threat |
| ARTEX alone, also in production | Most realistic | Results differ each time and need proof from elsewhere. An error or an escape reaches real systems |
| No tests beyond section 10 | Nothing to run | The main claim of the design stays unproven |

### Tools for each kind

| Kind | Tool | For | Against |
| :-- | :-- | :-- | :-- |
| Known technique | **Atomic Red Team** (MIT) | Small tests, each tied to an ATT&CK technique | Mostly hosts. Its PowerShell runner last changed in September 2025 |
| | Apache Caldera (Apache-2.0) | Links techniques into a chain | Still incubating. No release since 5.3.0 in April 2025. A server to protect |
| Failure | **Chaos Mesh** (Apache-2.0) | Removes pods and cuts networks, chosen by namespace and label. Version 2.8.10, December 2026 | Needs far-reaching rights on each node |
| | LitmusChaos (Apache-2.0) | Same purpose. Version 3.33.0, October 2026 | Not compared in depth here |
| Autonomous attacker | **ARTEX**, BaaRai fork (AGPL-3.0) | The reference threat itself. Covers networks, clouds and applications. Works with a local model | See the evidence above |
| | **Strix** (Apache-2.0) | Clear licence, active, works with a local model | Made for applications, so it covers less. Sends usage data to its makers until that is switched off |
| | PentAGI (MIT source) | Broad, and works with a local model | Its own terms of use come on top of the licence. Its update check sends usage figures to the supplier |
| | Shannon (AGPL-3.0) | Reads source code as well | Applications only. Not compared in depth here |
| | Cairn (AGPL-3.0) | Confirmed access at 10 of at least 19 targets in real attacks | No change since September 2026 |
| | CAI | – | Partly for research only, so not open source. Archived |

## Consequences

**Easier:** Showing that a second layer holds. Noticing when a change weakens a control. Telling a real gap from a tool's claim.

**Harder:**

- The range costs hosts, and a graphics card if the model runs there.
- Security tools will flag these projects as hostile. Exceptions belong in the range only.
- Every new version of ARTEX needs a review before it is built, and the project changes daily.
- An agent that finds nothing may just have been a weak model. Record model and version with each result.

**Changed with it:** the threat model (how each row is tested), section 7 (where tests run, and the build order), section 10, risk R19, the requirements INT-10 to INT-12 and TEL-08, and the C4 model.

## Verification

INT-10 to INT-12 and TEL-08 pass. Nothing has been installed or tested. Before the first attack run, show that:

1. a host in the range cannot reach another environment or an unlisted internet address;
2. the stop switch ends a run while the tool's own console is unreachable;
3. a planted marker that is read appears in the log store;
4. a false claim of success, made on purpose, is rejected.

Compare ARTEX and Strix once on the same targets, and keep only what finds something the other kinds miss.

## Sources

Read on 2026-12-24. Repository facts come from the Git history on that day.

- [FBI FLASH-20261113-001, ARTEX](https://www.ic3.gov/csa/2026/261113.pdf): use, speed, forks
- [Check Point Research: inside ARTEX campaigns](https://research.checkpoint.com/2026/hacking-on-autopilot-inside-artex-cybercrime-campaigns/): invented successes
- [Bellekens: timeline of agentic offensive frameworks](https://arxiv.org/abs/2612.11607): 51 events. A preprint, not peer reviewed
- [Google: Strix used by an attacker](https://cloud.google.com/blog/topics/threat-intelligence/ai-vulnerability-exploitation-initial-access)
- [Unit 42: Cairn used by attackers](https://unit42.paloaltonetworks.com/cairn-framework-ai-autonomous-attacks/)
- [Ostorlab: trojanised image, and advice on isolation](https://blog.ostorlab.co/artex-ai-pentest-framework-threat.html)
- [Cyllex: ARTEX intrusions](https://cyllex.io/blog/posts/artex-agentic-intrusion-framework.html). It advises to rehearse with the reported behaviour, *not* with the tool itself. We differ, and only for a closed range
- ARTEX fork: [repository](https://github.com/BaaRai/ARTEX) and [advisories](https://github.com/BaaRai/ARTEX/security/advisories)
- [Atomic Red Team](https://github.com/redcanaryco/atomic-red-team) and [its runner](https://github.com/redcanaryco/invoke-atomicredteam)
- [Apache Caldera](https://github.com/apache/caldera) and [its reports to the Apache board](https://www.apache.org/foundation/board/minutes/Caldera.html)
- [Chaos Mesh: network faults](https://chaos-mesh.org/docs/simulate-network-chaos-on-kubernetes/) and [LitmusChaos](https://github.com/litmuschaos/litmus)
- [Strix](https://github.com/usestrix/strix), [PentAGI](https://github.com/vxcontrol/pentagi) and [its terms](https://github.com/vxcontrol/pentagi/blob/main/EULA.md), [Shannon](https://github.com/KeygraphHQ/shannon), [Cairn](https://github.com/oritera/Cairn), [CAI](https://github.com/aliasrobotics/cai)
- The three kinds, the conditions and the choice are our own assessment.
