# 19. Store metrics and logs with VictoriaMetrics and VictoriaLogs

Date: 2026-12-24

## Status

Accepted

Amended by [27. Show telemetry with Perses, and raise alerts with vmalert and Alertmanager](0027-show-telemetry-with-perses-and-alert-with-vmalert.md)

## Context

Wazuh is the only place in the design where logs are stored. [Section 7.5](../arc42/07-deployment-view.md#75-build-order) also says to add Wazuh only when Grafana's alerts are not enough. Both cannot be true: without Wazuh there is no central log, and TEL-01 fails.

The maintainer asked for "Victoria" on 2026-12-24. We read this as the VictoriaMetrics family: VictoriaMetrics for metrics, VictoriaLogs for logs and VictoriaTraces for traces. All three are under Apache-2.0. The company also sells an Enterprise edition, which is not open source.

## Decision

**VictoriaMetrics stores metrics and VictoriaLogs stores logs, both in the Telemetry zone and both in the open-source edition. Grafana reads them and raises alerts. Prometheus is left out.**

| Question | Answered by |
| :-- | :-- |
| How much, how often? | VictoriaMetrics |
| What happened, exactly? | VictoriaLogs |
| Show me, and warn me | Grafana |
| Do these events together mean an attack? | Wazuh, when Grafana's alerts are not enough |

1. **Prometheus** has no task left: the Collector reads the metrics pages ([ADR-0018](0018-collect-telemetry-with-the-opentelemetry-collector.md)), and VictoriaMetrics stores them. Its format and query language stay in use.
2. **Two doors.** VictoriaMetrics' own proxy, `vmauth`, stands in front. The gateway may only write, and Grafana may only read.
3. **Logs cannot be deleted** through the log store. That is its default, and we leave it so. Old logs disappear when their time is up.
4. **Open-source edition only.** Using the Enterprise edition in production needs a contract and an ADR of its own (principle P7).
5. **VictoriaTraces waits.** Its versions still begin with 0, and no part of KINETIC needs traces yet.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| VictoriaMetrics and VictoriaLogs (Apache-2.0) | Both take OTLP directly. Each can run as one program with a local disk. Logs cannot be deleted by default | One supplier, with functions kept for the paid edition |
| Prometheus and Loki (Apache-2.0, AGPL-3.0) | Widely known, and native to Grafana | Two families to learn. Not compared in depth here |
| Wazuh alone | One product fewer | No store for metrics. Makes Wazuh compulsory from the first day |
| Only VictoriaLogs, beside Prometheus | Smaller change | Keeps two query tools and two operating models |

## Consequences

**Easier:** Starting without Wazuh. Searching the evidence even when Wazuh is down or missed something.

**Harder:** What the paid edition keeps for itself:

- **Long-term support releases.** With the open-source edition we must follow the regular releases, which came about every two weeks in late 2026.
- **Mutual TLS** at the stores. The gateway therefore runs beside them, and no other zone can reach them.
- **Different storage times for metrics** in one store. One time applies to all of them.

**Not solved:** a person who controls the machine can still delete the files. A copy in the backup store protects against that, and is not designed yet.

**Changed with it:** Prometheus leaves the Telemetry layer. TEL-06, sections 4 to 8 and the C4 model.

## Verification

TEL-01, TEL-02 and TEL-06 pass. Nothing has been tested. Check first that Grafana can raise an alert from each store with the Victoria plug-ins (both declare it, and both are under open-source licences).

## Sources

Read on 2026-12-24, for VictoriaMetrics 1.159.0, VictoriaLogs 1.56.0 and VictoriaTraces 0.13.0.

- [VictoriaMetrics](https://github.com/VictoriaMetrics/VictoriaMetrics), [VictoriaLogs](https://github.com/VictoriaMetrics/VictoriaLogs) and [VictoriaTraces](https://github.com/VictoriaMetrics/VictoriaTraces): licences and releases
- [Enterprise edition: functions and permitted use](https://docs.victoriametrics.com/victoriametrics/enterprise/)
- [VictoriaLogs: deleting logs is off by default](https://docs.victoriametrics.com/victorialogs/#how-to-delete-logs)
- [VictoriaLogs: security, and `vmauth` in front](https://docs.victoriametrics.com/victorialogs/security-and-lb/)
- OTLP into [VictoriaLogs](https://docs.victoriametrics.com/victorialogs/data-ingestion/opentelemetry/) and [VictoriaMetrics](https://docs.victoriametrics.com/victoriametrics/integrations/opentelemetry/)
- Grafana plug-ins for [metrics](https://github.com/VictoriaMetrics/victoriametrics-datasource) (AGPL-3.0) and [logs](https://github.com/VictoriaMetrics/victorialogs-datasource) (Apache-2.0)
- [Loki: licence](https://github.com/grafana/loki)
