---
type: note
scope: Architecture
subject: "KINETIC layer 6, Telemetry: detection and recovery"
artifact: layer
status: proposed
owner: "@atterdag"
concepts: [defence-in-depth, telemetry]
tags: [architecture, kinetic]
sources:
  - "[Mattermost: LICENSE.txt](https://github.com/mattermost/mattermost/blob/master/LICENSE.txt)"
  - "[Mattermost: LICENSE.enterprise](https://github.com/mattermost/mattermost/blob/master/LICENSE.enterprise)"
  - "[FBI FLASH-20261113-001, ARTEX](https://www.ic3.gov/csa/2026/261113.pdf)"
date: 2026-12-24
---

# T — Telemetry

**Layer 6: Detection and recovery.** What got through, and can we recover?

## Purpose

Tell a person quickly when a layer fails, and make recovery possible.

**New to this?** [The idea explained](../arc42/08-concepts-explained.md#telemetry-and-recovery). **In the design:** [the parts of this layer, drawn](../arc42/05-building-block-view.md#telemetry).

## Projects

| | Project | Purpose here | Licence | Choice |
| :-: | :-- | :-- | :-- | :-- |
|  | [Zeek](https://zeek.org/) | Records network metadata at zone boundaries | BSD-3-Clause | Initial |
| <a href="https://github.com/cilium/hubble"><img src="../assets/logos/cilium.svg" alt="Hubble logo" height="32"></a> | [Hubble](https://github.com/cilium/hubble) | Records flows between workloads. Part of Cilium, so shown with its logo | Apache-2.0 | Initial |
| <a href="https://prometheus.io/"><img src="../assets/logos/prometheus.svg" alt="Prometheus logo" height="32"></a> | [Prometheus](https://prometheus.io/) | Collects metrics and raises alerts. In each cluster it runs in agent mode, which sends metrics on instead of storing them | Apache-2.0 | Initial |
|  | [Grafana](https://grafana.com/oss/grafana/) | Dashboards and alerts for people | AGPL-3.0 | Initial |
| <a href="https://wazuh.com/"><img src="../assets/logos/wazuh.svg" alt="Wazuh logo" height="32"></a> | [Wazuh](https://wazuh.com/) | Correlates logs and events | GPL-2.0; AGPL-3.0-or-later for the engine | Added |
|  | [Mattermost](https://mattermost.com/) | Delivers alerts and approvals to people | **Mixed, see limits.** Source AGPL-3.0, enterprise parts not open source | Initial |
|  | [restic](https://restic.net/) | Backups, with one copy that production credentials cannot delete, in a store that only accepts additions | BSD-2-Clause | Added |

The [project list](README.md) explains the columns and why some logos are missing.

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| TEL-01 | Every blocking layer sends its decisions to central logging | Cause one denial per layer and find it |
| TEL-02 | Every alert has a recipient and a written action | Send a test alert to a person |
| TEL-03 | A silent source raises an alert | Stop one log source |
| TEL-04 | Production credentials cannot delete one of the backup copies | Try to delete it with them |
| TEL-05 | A restore is tested on a schedule | Date and result of the latest restore |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| Telemetry is down | The blocking layers continue, but unseen. A watcher outside the environment notices that alerts have stopped |
| A backup fails | Alert the same day |

## Limits

- Zeek does not see content inside TLS. Encrypted ClientHello also hides the server name.
- An address match alone is a weak signal. Correlate before blocking automatically.
- Mattermost is open core. Its source is under AGPL-3.0, but the enterprise directories are under a source-available licence that is not open source. Principle P7 is met only by a build without them, so it needs its own ADR or a replacement.

## Open questions

- How long are logs kept, and what personal data do they hold?
- Is Wazuh needed from the start, or are Grafana alerts enough?
