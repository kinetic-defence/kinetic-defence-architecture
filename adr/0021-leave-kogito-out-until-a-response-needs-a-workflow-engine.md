# 21. Leave Kogito out until a response needs a workflow engine

Date: 2026-12-24

## Status

Accepted

## Context

The maintainer asked for Kogito on 2026-12-24. Kogito belongs to Apache KIE. It turns drawn processes (BPMN) and decision tables (DMN) into small Java services, on Quarkus or Spring Boot. It is under Apache-2.0.

We looked for a task in each place where KINETIC decides or waits for a person:

| Possible task | Who does it now | Would Kogito add something? |
| :-- | :-- | :-- |
| Decide whether a request is allowed | OPA | No. Two decision points for one question |
| Approve a change to policy | The Git host | No. The approval would leave the record that ADR-0012 needs |
| Run a deployment in steps | Pipeline and Flux | No |
| **Lead people through an incident:** tasks, deadlines, a second person, a record | A written action and a chat message | **Yes, later** |

Only the last one is a real gap. A workflow engine helps there when procedures exist and have been practised. KINETIC has none yet.

## Decision

**Kogito is not added now. It is the first candidate for the incident response role in Telemetry, once the conditions below are met.**

1. **Look again when** at least three response procedures are written and practised, and at least one failed because a step, a deadline or a handover was missed.
2. **If it is added, it coordinates and does not enforce.** It gives tasks to people and records the result. A change to a control still goes through Git and approval. It holds no credential for another layer (principle P4).
3. **DMN is not used to decide requests.** That stays with OPA.
4. **Only drawn processes and the tasks that Kogito brings.** Steps of our own would be Java, which needs an exception to [ADR-0007](0007-write-our-own-code-only-in-rust.md).
5. **Before that**, compare it with at least one engine that runs directly on Kubernetes, such as Argo Workflows, which can also wait for a person.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Wait, with a clear condition | No new part before it is needed. R1, too many components, is already rated high | Response depends on written procedures and discipline |
| Add Kogito now, for incident response | A drawn, repeatable and recorded response from the start | A Java service to build and patch for each set of processes, before there is a process to run |
| Add Kogito for decisions, with DMN | Tables that non-programmers can read | Overlaps with OPA |
| Argo Workflows (Apache-2.0) | Runs on Kubernetes, and is configured in YAML | Made for jobs, not for tasks of people. Not compared in depth here |

## Consequences

**Easier:** Operating the first version. Nobody has to learn BPMN, Maven and Quarkus for it.

**Harder:** Proving afterwards that each step of a response was done in time.

**What speaks against Kogito today:**

- **It is in transition.** Its source repositories were archived in July 2026, and the code moved into Apache KIE's main repository. The latest release, 10.2.0, is from April 2026, before that move.
- **It is still incubating** at Apache, since January 2023. Apache says that this is not necessarily a verdict on the code, but that the foundation has not fully endorsed the project yet.
- **Each process becomes a Java program** that the pipeline must build, scan and sign.

**Changed with it:** one row in [section 7.5](../arc42/07-deployment-view.md#75-build-order). Kogito is not in the C4 model.

## Verification

Review this record after the first three practised procedures, or when Apache KIE leaves the incubator.

## Sources

Read on 2026-12-24.

- [Apache KIE: main repository, with Kogito](https://github.com/apache/incubator-kie)
- [Kogito Runtimes: archived repository, with the notice of the move](https://github.com/apache/incubator-kie-kogito-runtimes)
- [Apache KIE: history and releases](https://kie.apache.org/about/history/)
- [Apache Incubator: KIE](https://incubator.apache.org/clutch/kie.html), and [what incubation means](https://github.com/apache/incubator-kie/blob/main/DISCLAIMER)
- [Kogito 10.2 documentation: service tasks, custom tasks and user tasks](https://kie.apache.org/docs/10.2.x/kogito/)
- [Argo Workflows: suspending until approved](https://argo-workflows.readthedocs.io/en/latest/walk-through/suspending/)
- The assessment of possible tasks is our own.
