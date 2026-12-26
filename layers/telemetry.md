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
  - "[VictoriaMetrics: Enterprise features](https://docs.victoriametrics.com/victoriametrics/enterprise/)"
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
| <a href="https://opentelemetry.io/"><img src="../assets/logos/opentelemetry.svg" alt="OpenTelemetry logo" height="32"></a> | [OpenTelemetry Collector](https://opentelemetry.io/docs/collector/) | Reads logs and metrics on every node, removes secrets, and sends them to a gateway in the Telemetry zone ([ADR-0018](../adr/0018-collect-telemetry-with-the-opentelemetry-collector.md)) | Apache-2.0 | Added |
|  | [VictoriaMetrics](https://victoriametrics.com/) | Stores metrics ([ADR-0019](../adr/0019-store-metrics-and-logs-with-victoriametrics-and-victorialogs.md)) | Apache-2.0. **Open core, see limits** | Added |
|  | [VictoriaLogs](https://docs.victoriametrics.com/victorialogs/) | Stores logs and events, and by default lets nobody delete them (ADR-0019) | Apache-2.0. **Open core, see limits** | Added |
|  | [vmalert](https://docs.victoriametrics.com/victoriametrics/vmalert/) | Asks both stores the questions in the alert rules. Part of VictoriaMetrics ([ADR-0027](../adr/0027-show-telemetry-with-perses-and-alert-with-vmalert.md)) | Apache-2.0. **Open core, see limits** | Added |
|  | [Alertmanager](https://prometheus.io/docs/alerting/latest/alertmanager/) | Groups alerts, drops repeats, and passes them to ntfy (ADR-0027) | Apache-2.0 | Added |
|  | [ntfy](https://ntfy.sh/) | Shows alerts on phones and computers, from a server of our own (ADR-0027) | Apache-2.0 or GPL-2.0 | Added |
| <a href="https://perses.dev/"><img src="../assets/logos/perses.svg" alt="Perses logo" height="32"></a> | [Perses](https://perses.dev/) | Reads both stores, and shows people dashboards. Raises no alerts (ADR-0027) | Apache-2.0 | Added |
| <a href="https://wazuh.com/"><img src="../assets/logos/wazuh.svg" alt="Wazuh logo" height="32"></a> | [Wazuh](https://wazuh.com/) | Correlates security events, when alert rules are not enough | GPL-2.0; AGPL-3.0-or-later for the engine | Added |
|  | [Mattermost](https://mattermost.com/) | Delivers approvals, and Wazuh's alerts, to people | **Mixed, see limits.** Source AGPL-3.0, enterprise parts not open source | Initial |
|  | [restic](https://restic.net/) | Backups, with one copy that production credentials cannot delete, in a store that only accepts additions | BSD-2-Clause | Added |

The [project list](README.md) explains the columns and why some logos are missing.

**Prometheus** was in the initial selection. ADR-0019 leaves it out, because the Collector and VictoriaMetrics do its work. Its format for metrics stays in use, and so does its sister program Alertmanager.

**Grafana** was in the initial selection too. ADR-0027 leaves it out: Perses shows, and vmalert with Alertmanager warns.

## How the parts work together

```mermaid
flowchart LR
    S["What the other<br/>layers report"] --> C["Collect and clean<br/>OpenTelemetry Collector"]
    C --> E["Prove and check<br/>the sender<br/>two Envoys"] --> G["Receive<br/>Telemetry gateway"]
    G --> M["Numbers<br/>VictoriaMetrics"] --> A["Check the rules<br/>vmalert"]
    G --> L["Events<br/>VictoriaLogs"] --> A
    M --> D["Show<br/>Perses"]
    L --> D
    G -. "when needed" .-> W["Correlate<br/>Wazuh"] -.-> T["Tell the team<br/>Mattermost"]
    A --> R["Group and send<br/>Alertmanager"] --> N["Reach the phone<br/>ntfy"] --> P["A person"]
    D -.-> P
    T -.-> P
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class S n
    class C,E,G,M,L,A,R,D,W,N,T k
    class P h
```

**Showing and warning are separate.** A person must look at a dashboard to learn something from it. An alert comes to the person. If Perses stops, alerts still go out.

An **Envoy** stands at each end of the road into the zone. The one on the node proves which node is calling. The one at the entrance accepts listed names only, with a certificate that was placed when its machine was created ([ADR-0024](../adr/0024-put-envoy-on-the-telemetry-road.md)). Envoy belongs to the [Edge](edge.md) and [Control](control.md) layers, and is used here once more.

## Requirements

None is implemented or tested yet.

| ID | Requirement | How to verify |
| :-- | :-- | :-- |
| TEL-01 | Every blocking layer sends its decisions to central logging | Cause one denial per layer and find it |
| TEL-02 | Every alert has a recipient and a written action | Send a test alert to a person |
| TEL-03 | A silent source raises an alert | Stop one log source |
| TEL-04 | Production credentials cannot delete one of the backup copies | Try to delete it with them |
| TEL-05 | A restore is tested on a schedule | Date and result of the latest restore |
| TEL-06 | Neither a source nor a reader can change or delete stored events | Try to delete one with the account of the gateway, and with the accounts of Perses and vmalert |
| TEL-07 | Events recorded while the connection to the Telemetry zone is broken arrive afterwards | Break the connection, cause a denial, restore it, and find the denial |
| TEL-08 | The result of a resilience test comes from the log store, never from the tool that attacked | Report a false success on purpose, and confirm that it is rejected |
| TEL-09 | Where Telemetry is the only second barrier, an alert reaches a person within a set time. The limit is not set yet | Run the attack in the test environment, and measure until a person confirms the alert |

## When it fails

| Failure | Effect and response |
| :-- | :-- |
| Telemetry is down | The blocking layers continue, but unseen. A watcher outside the environment notices that alerts have stopped |
| The Collector on a node stops | That node goes silent, and enforcement continues. Alert on the silence (TEL-03). It reads the log files from where it stopped, if they still exist |
| An Envoy on the road stops, or its certificate expires | Events wait in the queue on each node. An alert warns 10 days before the certificate at the entrance expires |
| The connection to the Telemetry zone breaks | Collectors keep a queue on disk. When the disk is full, new events are lost |
| VictoriaLogs or VictoriaMetrics is down | The gateway keeps a queue. Perses shows nothing from that store, and vmalert raises no alert from it |
| Perses is down | Nobody sees dashboards. **Alerts still go out** |
| vmalert, Alertmanager or ntfy is down | Dashboards work, but nobody is warned. The watcher outside the environment notices that alerts have stopped |
| A backup fails | Alert the same day |

## Limits

- Zeek and Suricata have different tasks. Zeek records what happened, from a copy of the traffic. Suricata, on the firewall, looks for known attacks and can refuse them ([ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md)). If the firewall is attacked, Zeek is the witness.
- Zeek does not see content inside TLS. Encrypted ClientHello also hides the server name.
- An address match alone is a weak signal. Correlate before blocking automatically.
- **VictoriaMetrics and VictoriaLogs are open core.** What we use is under Apache-2.0. Long-term support releases and mutual TLS at the stores are only in the paid Enterprise edition, so follow the regular releases and keep the stores behind the gateway.
- **Perses is young.** It is a sandbox project of the CNCF, and its versions begin with 0. It finishes a sign-in by calling Keycloak, which this zone may not do. ADR-0027 names what to try.
- **An alert on an iPhone needs ntfy.sh** to wake the phone. It learns that something happened, but not what. ntfy has no confirmation that somebody read the alert (ADR-0027).
- Several Collector components that the design needs are still beta or alpha. ADR-0018 lists them.
- The log store does not protect against a person who controls its machine. A protected copy of the logs is not designed yet.
- Mattermost is open core. Its source is under AGPL-3.0, but the enterprise directories are under a source-available licence that is not open source. Principle P7 is met only by a build without them, so it needs its own ADR or a replacement.

## Open questions

- How long are logs kept, and what personal data do they hold?
- How long may it take from an attack to a person who knows? See EN6 in the [runway](../arc42/07-runway.md#en6-build-the-road-to-a-person).
- Is Wazuh needed from the start, or are alert rules enough? With VictoriaLogs as the store, the design works without it.
- How does the gateway hand events to Wazuh 5? See [ADR-0018](../adr/0018-collect-telemetry-with-the-opentelemetry-collector.md#verification).
