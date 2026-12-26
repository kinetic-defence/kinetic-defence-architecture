---
type: architecture
scope: Architecture
subject: "arc42 section 10: how each quality goal is checked"
artifact: arc42-10-quality-requirements
status: draft
owner: "@atterdag"
concepts: [arc42, quality]
tags: [architecture, kinetic, arc42]
sources: []
date: 2026-12-24
---

# 10. Quality requirements

Part of the [arc42 documentation](README.md).

**You learn here:** how we would show that the design does what it promises. "Secure" cannot be tested. "A service that is not listed is refused" can.

**No result on KINETIC itself is recorded yet**, because the prototype is still being built. A few were [tried on throwaway machines](08-integration.md#what-the-first-test-showed).

## 10.1 From goal to check

[Section 1.4](01-introduction-and-goals.md#14-quality-goals) ranks four goals. Each becomes a few statements that are either true or false.

```mermaid
flowchart LR
    Q["Quality"] --> I["1. Independence"]
    Q --> V["2. Verifiability"]
    Q --> C["3. Continuity"]
    Q --> O["4. Operability"]
    I --> I1["A stolen identity<br/>opens one service only"]
    I --> I2["Test identities are<br/>worthless in production"]
    V --> V1["Every refusal<br/>can be found"]
    C --> C1["Management stops,<br/>protection continues"]
    C --> C2["Repair is faster<br/>than expiry"]
    O --> O1["Drift is known<br/>within a day"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class Q d
    class I,V,C,O k
    class I1,I2,V1,C1,C2,O1 n
```

## 10.2 Scenarios

| Goal | Scenario | Checked by |
| :-- | :-- | :-- |
| Independence | A valid identity calls a service that does not list it, and is refused | CTL-02 |
| Independence | A workload tries to read another workload's secret, and is refused | IDN-04 |
| Independence | A service skips the outbound proxy, and Cilium refuses the connection | NET-06 |
| Independence | A test identity calls a production service, and is refused | IDN-06 |
| Verifiability | Each blocking layer refuses one test request, and each refusal is found in central logging | TEL-01 |
| Independence | The first barrier of a threat is switched off. The next layer stops the same attack, or a person is told | INT-10 |
| Verifiability | An attack tool reports a success that did not happen, and it is rejected | TEL-08 |
| Verifiability | The connection to the Telemetry zone breaks for an hour. Events from that hour are found afterwards | TEL-07 |
| Continuity | Nautobot, Forgejo and Flux are stopped. Existing policy stays in force | INT-09 |
| Continuity | The SPIRE server of a cluster is stopped for one hour. No call fails | **Gap:** measure with IDN-02 |
| Continuity | The platform is lost. It is rebuilt from the seed and the backups | INT-13 |
| Verifiability | A stolen service identity is misused in a test. A person knows within the set time | TEL-09 |
| Independence | Suricata is stopped. The traffic that it checks is refused, and the firewall still separates the zones | NET-09 |
| Continuity | OPA is stopped. Requests that need it are refused, not allowed | CTL-04 |
| Operability | A device is changed by hand. The drift is reported within a day | INT-05 |

The continuity scenario for OPA looks odd: refusing *stops* work. It is there because independence ranks higher.

## 10.3 Requirements per layer

| Layer | Requirements | Stop an attack | Prove or report | Keep it running or restore it |
| :-- | :-: | :-- | :-- | :-- |
| [Edge](../layers/edge.md) | 5 | EDG-01 to EDG-05 | | |
| [Identity](../layers/identity.md) | 6 | IDN-01, 02, 04, 06 | IDN-03 | IDN-05 |
| [Control](../layers/control.md) | 5 | CTL-01 to CTL-04 | CTL-05 | |
| [Network](../layers/network.md) | 9 | NET-01, 03, 04, 06 to 09 | NET-02, 05 | |
| [Kernel](../layers/kernel.md) | 14 | KRN-01 to KRN-04, 06, 07, 09 to 13 | KRN-14 | KRN-05, 08 |
| [Telemetry](../layers/telemetry.md) | 9 | | TEL-01 to TEL-03, 06, 08, 09 | TEL-04, 05, 07 |
| [Intent](../layers/intent.md) | 13 | INT-03, 04, 06, 07, 08, 11, 12 | INT-01, 02, 05, 10 | INT-09, 13 |

The empty cells are worth a discussion. Edge and Control have no requirement for staying available.

**Gap:** there are no targets for performance or resource use. They need a target environment.
