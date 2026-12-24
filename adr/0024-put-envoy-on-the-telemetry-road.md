# 24. Put Envoy on the telemetry road, and give the gateway its certificate at creation

Date: 2026-12-24

## Status

Accepted

## Context

Every node sends its events to one gateway in the Telemetry zone, over mutual TLS, and only listed senders are accepted ([ADR-0018](0018-collect-telemetry-with-the-opentelemetry-collector.md)). That record left open who holds the certificates. Looking at the joint showed three problems:

1. **The gateway cannot get a certificate.** It would have to fetch one from the Platform zone every few hours. [ADR-0015](0015-five-zones-with-default-deny-between-them.md) lets Telemetry open connections only to deliver alerts.
2. **The gateway cannot tell senders apart.** The Collector checks that a certificate comes from our authority. Its documentation mentions no check of the name in it. Every workload has such a certificate, so a stolen one could send false events.
3. **The Collector cannot ask SPIRE.** It reads certificates from files. We found no support for SPIRE's interface.

## Decision

**An Envoy stands at each end of the road. On a node it gets its certificate from SPIRE. In the Telemetry zone it checks the sender's name, and has a certificate that was placed when its machine was created.**

```mermaid
flowchart LR
    subgraph N["Every node"]
        C["Collector"] --> E1["Envoy"]
        S["SPIRE agent"] -. "certificate,<br/>every few hours" .-> E1
    end
    subgraph T["Telemetry zone"]
        E2["Envoy<br/>checks the name"] --> G["Telemetry<br/>gateway"]
    end
    E1 -- "mutual TLS" --> E2
    D["Deploy job"] -. "certificate, when the<br/>machine is created" .-> E2
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class C,G,S k
    class E1,E2 h
    class D n
```

1. **On a node**, the Collector sends to an Envoy on the same machine. Applications cannot use that Envoy.
2. **At the gateway**, Envoy has a list of names, one for the Collector of each cluster. Every other certificate is refused, and the refusal is recorded.
3. **The gateway's certificate** comes from OpenBao. The deploy job requests it and hands it over with the first settings of the new machine. It lives 30 days, and the machine is replaced before that. The value is a starting point.
4. **The Telemetry zone stays one-way.** No new flow is opened from it.
5. **An alert warns** when the certificate has 10 days left.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Envoy at both ends (Apache-2.0) | No new product. Checks the name. On a node, the key never reaches a disk | One more use of Envoy. The gateway's certificate lives longer |
| [SPIFFE Helper](https://github.com/spiffe/spiffe-helper) writes files for the Collector (Apache-2.0) | Small, and made for this | A new product, keys on disk, and still no check of the name |
| Let Telemetry reach SPIRE in Platform | One method everywhere, with short lifetimes | Telemetry goes blind within hours when Platform is lost, exactly when it is needed. Changes ADR-0015 |
| A certificate authority of its own in Telemetry | Independent | Two roots of trust to protect in one environment |

## Consequences

**Easier:** Keeping the evidence when Platform is lost or stolen. Finding out who sent a false event.

**Harder:** The Telemetry machines must be replaced every month, so that must be routine.

**What we give up:**

- The gateway's certificate is worth 30 days to a thief, not 4 hours. It can only pretend to *be* the gateway, and its machine holds the events anyway.
- Envoy is now in a fourth place, so risk R13 grows. If it fails, events wait in the Collector's queue on disk.

**Not solved:** firewalls and other devices send plain syslog, and prove only their address. How analysts sign in to Grafana is open: [section 8](../arc42/08-integration.md#3-the-telemetry-zone-cannot-fetch-an-identity) names a way to test.

**Adds to:** ADR-0015 and ADR-0018. It reverses neither.

**Changed with it:** the Telemetry layer, sections 5 to 7, and the C4 model.

## Verification

Nothing has been tested.

1. A workload with a valid certificate that is not on the list is refused by the gateway, and the refusal is found.
2. Platform is switched off for a day. Events from the other zones still arrive for as long as their own certificates last.
3. TEL-06 and TEL-07 pass.

## Sources

Read on 2026-12-24.

- [Collector 0.167.0: TLS settings](https://github.com/open-telemetry/opentelemetry-collector/blob/v0.167.0/config/configtls/README.md)
- [SPIFFE: Envoy gets certificates from the SPIRE agent](https://spiffe.io/docs/latest/microservices/envoy/)
- [Envoy: certificates and keys from a service or a file](https://www.envoyproxy.io/docs/envoy/latest/configuration/security/secret)
- [Envoy: RBAC filter](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/rbac_filter)
- [OpenBao: certificates engine](https://openbao.org/docs/secrets/pki/)
- [SPIFFE Helper](https://github.com/spiffe/spiffe-helper)
- The 30 days, and the comparison of the options, are our own assessment.
