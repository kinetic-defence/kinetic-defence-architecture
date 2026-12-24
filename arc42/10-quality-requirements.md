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

[Section 1.3](01-introduction-and-goals.md#13-quality-goals) ranks four goals. This section says how each is checked. **None of the checks has been run**, because nothing is built.

| Goal | Scenario | Checked by |
| :-- | :-- | :-- |
| Independence | A valid identity calls a service that does not list it, and is refused | CTL-02 |
| Independence | A workload tries to read another workload's secret, and is refused | IDN-04 |
| Verifiability | Each blocking layer refuses one test request, and each refusal is found in central logging | TEL-01 |
| Continuity | Nautobot is stopped. Existing policy stays in force | **Gap:** no requirement covers this yet |
| Continuity | OPA is stopped. Requests that need it are refused, not allowed | CTL-04 |
| Operability | A device is changed by hand. The drift is reported within a day | INT-05 |

The full list of requirements is in the [layer documents](../layers/README.md).

**Gap:** there are no targets for performance or resource use. They need a target environment.
