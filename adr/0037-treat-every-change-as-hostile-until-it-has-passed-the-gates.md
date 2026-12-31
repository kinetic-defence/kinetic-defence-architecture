# 37. Treat every change as hostile until it has passed the gates

Date: 2026-12-30

## Status

Proposed

## Context

An attacker who cannot get in through the front may come in with a delivery: in a library, a build tool, a base image, or a change by a colleague whose account was stolen. Such code arrives signed, on time and with permission. This is a **supply chain attack**.

KINETIC already has much of the answer. Forgejo records a second approval and test runners hold no secrets ([ADR-0012](0012-host-git-pipeline-and-registry-with-forgejo.md)), clusters fetch signed bundles themselves ([ADR-0011](0011-deploy-to-clusters-with-flux.md)), and only signed images start. Three things are missing:

1. **The principle is not written down.** So it is not clear that it holds for infrastructure code, policy and dependencies as well as for applications.
2. **A signature says who built something, and not what went into it.** The threat model answers this attack first at admission, which is late.
3. **The third group of runners** has no record. A test showed that it is needed ([finding 2](../arc42/08-integration.md#2-the-signer-shares-a-room-with-unapproved-code)).

## Decision

**Every change is treated as hostile until it has passed all gates. This holds for applications, infrastructure code, policy, dependencies and the pipeline itself. People and AI agents propose, and only systems build and deploy, each with the rights for one task.**

```mermaid
flowchart LR
    C["Proposed change<br/><b>hostile</b>"] --> T["<b>Test runner</b><br/>no secrets,<br/>no way out"]
    T --> H["A second person<br/>approves"]
    H --> B["<b>Release runner</b><br/>builds and signs,<br/>deploys nothing"]
    B --> D["<b>Deploy runner</b><br/>one target,<br/>signs nothing"]
    B --> F["<b>Cluster</b><br/>fetches by itself"]
    D --> X["Devices, clouds"]
    F --> A["Admission checks<br/>signature and origin"]
    A --> R["Runs with limits,<br/><b>watched</b>"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class C d
    class T,B,D,F k
    class H h
    class X,A,R n
```

### Merged is not the same as trusted

A merge means: *we have done what we can to find something, and it may go on.* It does not mean that the change is harmless. Good malicious code passes tests and a tired reviewer. So every step after the merge still assumes that something got through: the program gets only the rights that it needs, can call only what is listed, and is watched. That is the next slice of the cheese.

### The gates

| Gate | Applications | Infrastructure code and policy | Dependencies and base images |
| :-- | :-- | :-- | :-- |
| **Before the merge** | Secrets, known flaws, code analysis, tests | Secrets, policy tests, a plan that shows what would change, Batfish for the network | New ones are named and approved. Fixed by checksum. Not younger than 7 days, except for urgent security fixes |
| **Approval** | A second person | A second person who owns the target | The same, for each new one |
| **Build** | On a clean machine that is used once, from the protected branch | The same | From our own registry only |
| **Proof** | Signature, list of contents, record of origin | The same | The list of contents names each one |
| **Before it runs** | Kyverno checks signature and origin | Flux, or the deploy runner, checks the signature | Checked again every day against newly known flaws |
| **After** | First a small part, then the rest. Automatic way back | One zone at a time | A known flaw leads to a list of where it runs |

The **list of contents** is called an SBOM. The **record of origin** (*provenance*) says which source, which workflow and which runner made the file. SLSA defines levels for it. The aim is Build level 3: even a job in the pipeline cannot forge the record.

### Three groups of runners

This adds to ADR-0012, which has two.

| Group | May | May never |
| :-- | :-- | :-- |
| **Test** | Read the proposed change, and report | Hold a secret, ask for a signature, reach another system |
| **Release** | Build from the protected branch, and ask OpenBao for a signature | Run a proposed change, deploy |
| **Deploy** | Change *one* target with a credential for one job | Build, sign, reach a second target |

1. **One job, one machine.** A runner takes one job and is destroyed. Forgejo calls this *ephemeral* mode.
2. **The least rights, for the target and the action.** The runner for the switches of one site cannot touch another site or a cloud. A job that only reads a plan gets a credential that can only read.
3. **Clusters need no deploy runner.** They fetch their bundles themselves, so nothing outside holds a key to them.
4. **A change cannot alter its own gates.** The checks come from the protected branch, and not from the change. Changing a gate needs an approver of its own.
5. **Nobody deploys by hand.** The exceptions are the emergency procedure and the [out-of-band road](0034-reach-consoles-out-of-band-with-guacamole-when-identity-services-are-down.md), and both are loud.
6. **AI agents may propose, and never approve.** Their changes pass the same gates, and a person approves ([ADR-0031](0031-govern-the-identities-of-people-and-ai-agents-with-midpoint.md)).
7. **A runner has an identity, and can be suspended** like every other ([ADR-0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md)).
8. **A gate that does not answer is shut.**

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **Hostile until proven, at every step** | One rule for all kinds of change. No single step decides alone | Slower changes. More tools in the pipeline, and each is a supply chain of its own |
| Trust what is merged, as many do | Fast | One good disguise or one stolen account is enough |
| Scan at the end, before it runs | One place to maintain | Late, and finds only what is already known |
| Accept only software that we built from source, with all its dependencies | The strongest | Far too much work for a small team |

### Candidates for new tools

| Task | Candidate | State |
| :-- | :-- | :-- |
| Secrets, known flaws, list of contents | Gitleaks and Trivy, already chosen | Trivy's list of contents is to be tested. [Syft](https://github.com/anchore/syft) is the next best |
| Record of origin | cosign, already chosen. It can sign such records, and Kyverno can check them | That it works with OpenBao and Forgejo is to be tested |
| Code analysis | [Semgrep](https://github.com/semgrep/semgrep) (LGPL-2.1) | Not compared yet |

## Consequences

**Easier:** Finding out within minutes where a bad library runs. Explaining why something may run. Losing one runner without losing the pipeline.

**Harder:**

- **Time.** A normal change waits for tests, a person and a slow start. An urgent fix needs a short road that skips waiting, and never a check.
- **False alarms.** If the gates cry too often, people learn to press "approve".
- **More credentials to define,** one for each target and action.

**Not solved:**

- **A reviewer who does not see it,** or two people who work together.
- **A young-package rule delays good fixes** as well. The 7 days are a starting point.
- **Forgejo itself.** Its administrator can change what looks approved (risk R14). Signing in OpenBao limits this, and does not end it.
- **A flaw that nobody knows yet.** Only the limits at run time help.

**Would change if accepted:** ADR-0012 (a third group), principle P6, the Kernel and Intent layers, the threat model's row on supply chain attacks, sections 5 to 8, risks R2 and R14, the gates of EN3 and EN10, and the C4 model. None of these has been changed yet.

## Verification

One part was tested on throwaway machines: only the release workflow on the protected branch got a credential from OpenBao. Nothing else here has been tested. Show that:

1. a proposed change that alters the pipeline is still checked by the old gates;
2. a test runner finds no secret and reaches no other system, and nothing is left of it afterwards;
3. a deploy runner is refused at every target but its own;
4. an image with a right signature and a missing or wrong record of origin does not start;
5. a dependency that is new, too young or changed under the same version is stopped before the merge;
6. for a given library, the list of everything that runs it is ready within an hour;
7. a harmful program that passed all gates on purpose is stopped or seen at run time;
8. an AI agent's approval does not count.

Checks 1 to 5 and 8 become numbered requirements if this record is accepted.

## Sources

Read on 2026-12-30.

- SLSA: [threats to the supply chain](https://slsa.dev/spec/v1.1/threats-overview), [build levels](https://slsa.dev/spec/v1.1/levels) and [source requirements](https://slsa.dev/spec/v1.2/source-requirements)
- [NIST SP 800-204D: supply chain security in DevSecOps pipelines](https://csrc.nist.gov/pubs/sp/800/204/d/final)
- [Forgejo: securing runners, and ephemeral mode](https://forgejo.org/docs/latest/admin/actions/security/)
- [cosign: signed records](https://docs.sigstore.dev/cosign/verifying/attestation/), and [Kyverno: checking them](https://kyverno.io/docs/policy-types/cluster-policy/verify-images/sigstore/)
- The gates, the numbers and the comparison of the options are our own assessment.
