# 36. Slow, watch and steer an intruder instead of only refusing

Date: 2026-12-30

## Status

Proposed

## Context

KINETIC assumes that every layer fails one day. So somebody will be inside. The question is then not how high the wall is, but who controls what happens next. NIST calls this **cyber resiliency**: the ability to anticipate, withstand, recover from and adapt to attacks.

Today the design answers an intruder in one way: it refuses, and tells a person. That leaves two gaps.

- **A refusal teaches the attacker.** An attacker with many AI agents tries the next hole at once, and learns from each answer. We learn only that something was refused.
- **Nothing buys time on purpose.** The [reference threat](../arc42/08-threat-model.md#the-reference-threat) reaches privileged access in less than three hours. A person needs part of that to understand and decide.

A castle with several courtyards solves this differently. Whoever breaks the first gate stands in a yard, seen from all sides, before another gate. Some paths lead nowhere.

## Decision

**The design is measured by the time and the knowledge that it gives us, and not by the strength of one wall. An intruder is slowed at every border, watched all the time, and led to decoys that hold nothing real.**

```mermaid
flowchart LR
    A["Intruder"] --> Y1
    subgraph Y1["Outer courtyard"]
        G1["Real gate:<br/>new proof needed"]
        D1["Decoys"]
    end
    subgraph Y2["Inner courtyard"]
        G2["Real gate:<br/>new proof needed"]
        D2["Decoys"]
    end
    G1 --> Y2
    G2 --> R["What matters"]
    D1 -- "touched" --> T["Telemetry:<br/>where, who, what next"]
    D2 -- "touched" --> T
    T --> P["Close first.<br/>Then a person decides:<br/>refuse, or lead to decoys"]
    P -- "moves a slice" --> G2
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    class A,D1,D2 n
    class G1,G2 k
    class T,P h
    class R d
```

### The measure: four times

| Time | Question | Made better by |
| :-- | :-- | :-- |
| **To the goal** | How long does an attacker need to reach what matters? | More borders, decoys, limits on refused requests |
| **To notice** | How long until we know? | Decoys, alerts |
| **To decide** | How long until a person knows what to do? | Practised levels, a list of likely next steps |
| **To close** | How long until the chain is closed? | Suspension ([ADR-0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md)) |

**The design holds as long as the first is longer than the other three together.** That is the number to improve, and it can be measured in the closed range of [ADR-0022](0022-test-every-layer-continuously-in-three-ways.md).

### The means

1. **Courtyards.** The five zones ([ADR-0015](0015-five-zones-with-default-deny-between-them.md)) and the clusters in them. Each border asks for a new proof, and one stolen proof opens one gate.
2. **Delay.** An identity that is refused often gets slower answers and then level 1 of ADR-0029. Each step costs the attacker more than the one before.
3. **False credentials,** placed where an intruder looks: in files, in memory, in old repositories. They open nothing. Nobody has a reason to use one, so each use is a strong sign.
4. **False services** in each zone, which look like the neighbours of real ones.
5. **A labyrinth:** a closed set of machines with invented data, where a suspended identity can be led instead of being refused. It keeps the attacker busy and shows what they want.

### Anticipate the next step

When one hole closes, a swarm looks for another. So a suspension also looks ahead. For each place in the design we write down what can be reached from there. When an identity is suspended, those next places are watched more closely, and the decoys stand there first.

### Rules

1. **Close first, then watch.** Everything real is out of reach before anybody is led into the labyrinth. We never leave a real door open to learn more.
2. **To lead instead of to refuse is a decision of a person,** with a time limit. Without one, the answer stays a refusal.
3. **A decoy holds nothing real:** no real secret, name or data, no identity that anything accepts, and no way to another zone or the internet. It is destroyed and built again after each use.
4. **A decoy is never a layer.** It adds time and knowledge, and no protection is counted for it.
5. **A touched decoy is one source** in the sense of ADR-0029. Our own scanners are listed, so that they raise no alarm.
6. **The places of decoys are secret.** They are in Git like all else (P6), but in a separate repository that few can read.
7. **We never strike back.** Nothing leaves our own systems.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **Courtyards with decoys, in steps** | Buys time, and gives few false alarms. False credentials cost very little | More to run. A badly built decoy is a foothold |
| Refuse and alert only, as now | Simple | The attacker learns more than we do |
| Stronger walls: fewer holes in each layer | Needed anyway | Every wall falls one day, and then nothing slows the attacker |
| Watch an intruder in the real systems | Shows real behaviour | Bets real data on our being faster |

### Candidates for the tools

| Task | Candidate | Licence |
| :-- | :-- | :-- |
| False services | [OpenCanary](https://github.com/thinkst/opencanary), made to catch intruders who are already inside | BSD-3-Clause |
| False machines with a shell | [Cowrie](https://github.com/cowrie/cowrie), which plays an SSH server and records what is done | BSD-3-Clause |
| False credentials | Our own, with an alert rule on their use. No new product | |

Both products are written in Python, and are used as they are. [ADR-0035](0035-judge-each-product-by-the-capability-that-it-provides.md) says how they are judged.

## Consequences

**Easier:** Noticing an intruder who makes no mistake elsewhere. Understanding what they want. Deciding calmly, because closing has already happened.

**Harder:**

- **Decoys must look alive,** and must change with the real systems. One that is easy to recognise tells the attacker what is real.
- **A flood of events.** A swarm in a labyrinth makes many. They need a limit of their own, so that they do not hide others.
- **People must practise** the choice between refusing and leading on, after everything real is closed.

**Not solved:**

- **How well decoys hold AI agents.** Many agents work side by side, so a delay for one is not a delay for all. We found no measurement. The closed range must show it.
- **Colleagues who touch a decoy by mistake.** They are asked, and not accused. Recording people needs legal advice first.

**Would change if accepted:** principles in section 4 (a new one: *buy time, and stay in control*), sections 1, 5, 6 and 8, the Telemetry and Network layers, the threat model with the four times, ADR-0022's tests, and the C4 model. None of these has been changed yet.

## Verification

Nothing has been built or tested. Before this counts as working, show that:

1. the use of a false credential reaches a person within the time of TEL-09;
2. from inside a decoy, no other zone, no internet address and no real secret can be reached;
3. a suspended identity in the labyrinth reaches nothing real;
4. in the closed range, the autonomous attacker needs longer to its goal with decoys than without, and the four times are written down;
5. while the labyrinth is flooded, an alert from another source still arrives in time;
6. a business cycle passes with no more than a few alarms from colleagues.

Checks 1 to 3 become numbered requirements if this record is accepted.

## Sources

Read on 2026-12-30.

- [NIST SP 800-160 volume 2, revision 1: Developing Cyber-Resilient Systems](https://csrc.nist.gov/pubs/sp/800/160/v2/r1/final): the four abilities, and deception, misdirection and segmentation among the techniques
- The licence files of OpenCanary and Cowrie in their repositories
- The four times, the rules and the comparison of the options are our own assessment.
