# 18. Collect telemetry with the OpenTelemetry Collector

Date: 2026-12-24

## Status

Accepted

## Context

Every blocking layer must report what it refuses (TEL-01). The model shows nine parts that each send events straight to Wazuh, and a Prometheus agent that sends metrics by another road. Nothing says who reads the log files, what happens when the connection to the Telemetry zone breaks, or where a password that ends up in a log is removed. Each new store would also need a change in every source.

The maintainer asked for the OpenTelemetry Collector on 2026-12-24. It is one program that receives, cleans and forwards logs, metrics and traces. It belongs to OpenTelemetry, a graduated CNCF project.

## Decision

**All telemetry from clusters goes through one OpenTelemetry Collector on each node to a second one in the Telemetry zone, which alone knows where it is stored.**

```mermaid
flowchart LR
    S["Tetragon, Hubble, Envoy,<br/>OPA, Keycloak"] -- "log files" --> C["Collector<br/>on every node"]
    M["Metrics pages"] -- "read by" --> C
    C -- "OTLP,<br/>mutual TLS" --> G["Telemetry gateway<br/>(Collector)"]
    Z["Zeek"] --> G
    D["Firewalls,<br/>devices"] -- "syslog" --> G
    G --> ST["Stores"]
    G -- "security events" --> W["Wazuh"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    class S,M,Z,D,ST,W n
    class C,G k
```

1. **On each node**, the Collector reads log files and metrics pages. It takes over from the Prometheus agent.
2. **Between zones** it uses OTLP, OpenTelemetry's own protocol, over mutual TLS. The gateway accepts only listed senders.
3. **Both keep a queue on disk**, so a broken connection delays events instead of losing them.
4. **Secrets and personal data** are removed on the node, before they leave it.
5. **Few parts.** The image is assembled with the project's own builder from a short list of components. That list is configuration (ADR-0007). We write no component, because components are written in Go.
6. **Its configuration** comes from Git through Flux, like any other policy.
7. **It fails loud** ([ADR-0016](0016-fail-closed-fail-static-or-fail-loud.md)): a Collector that goes silent raises an alert, and traffic continues.

Applications may send traces to the same Collector later. The design does not need them now.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| OpenTelemetry Collector (Apache-2.0) | Logs, metrics and traces in one program. No supplier's own format. Stores can change without touching a source | One program sees everything. Several needed components are still beta or alpha |
| Each source sends for itself, as today | No new part | Several formats, no common queue or cleaning, and every source knows the store |
| Prometheus agent, plus a log shipper such as Fluent Bit | Mature parts | Two programs on every node, and two configurations |
| Grafana Alloy (Apache-2.0) | A distribution of the Collector | One supplier's configuration language. Not compared in depth here |

## Consequences

**Easier:** Adding a source or replacing a store. Removing secrets from logs in one place.

**Harder:** Trusting one part. An attacker who controls the Collector on a node can hide what that node reports. This is R18 in [section 11](../arc42/11-risks-and-technical-debt.md). Zeek does not pass through the node, so it remains an independent witness at the zone borders.

**Changed with it:** the Telemetry layer, TEL-07, sections 4 to 8 and the C4 model.

## Verification

TEL-01, TEL-03 and TEL-07 pass. **Not verified:**

1. **The handover to Wazuh.** The plan is a JSON file that a Wazuh agent on the gateway host reads. The component that writes it is alpha, and Wazuh 5.0, released on 15 December 2026, needs decoders in a new format.
2. **Certificates.** The Collector reads them from files and can reload them. It is open whether a helper writes SPIRE's certificates to those files, or an Envoy beside the Collector holds them.
3. **Load.** Nobody has measured it.

## Sources

Read on 2026-12-24, for Collector 0.167.0.

- [CNCF: OpenTelemetry, graduated](https://www.cncf.io/projects/opentelemetry/)
- [Collector: README and licence](https://github.com/open-telemetry/opentelemetry-collector/tree/v0.167.0)
- [Collector: queue on disk](https://opentelemetry.io/docs/collector/resiliency/)
- [Contrib distribution: limit production to the components that are needed](https://github.com/open-telemetry/opentelemetry-collector-releases/blob/v0.167.0/distributions/otelcol-contrib/README.md)
- [Collector builder](https://opentelemetry.io/docs/collector/extend/ocb/)
- [TLS settings: client certificates and reload](https://github.com/open-telemetry/opentelemetry-collector/blob/v0.167.0/config/configtls/README.md)
- Maturity by component: [file log receiver, beta](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/v0.167.0/receiver/filelogreceiver), [Prometheus receiver, beta](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/v0.167.0/receiver/prometheusreceiver), [syslog receiver, beta](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/v0.167.0/receiver/syslogreceiver), [file storage, beta](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/v0.167.0/extension/storage/filestorage), [redaction, alpha for logs](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/v0.167.0/processor/redactionprocessor), [file exporter, alpha](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/v0.167.0/exporter/fileexporter)
- [Hubble: export of flows to a file](https://github.com/cilium/cilium/blob/v1.20.6/Documentation/observability/hubble/configuration/export.rst)
- [Wazuh 5.0.0: release notes](https://documentation.wazuh.com/current/release-notes/release-5-0-0.html)
- The statements about Fluent Bit and Grafana Alloy are general knowledge, not checked for this record.
