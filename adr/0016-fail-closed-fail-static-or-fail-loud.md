# 16. Decide for each kind of component how it fails

Date: 2026-12-24

## Status

Proposed

## Context

Every component fails at some time. Principle P5 says "fail closed where the risk warrants it", but not where that is. Left undecided, the default of each product decides, and nobody finds out until the day it happens.

## Decision

**Enforcement fails closed, management fails static, and telemetry fails loud.**

| Kind | When it fails | Applies to |
| :-- | :-- | :-- |
| **Closed** | The request is refused | Edge gateway, service proxy, OPA, outbound proxy, admission control in production |
| **Static** | The last approved state stays in force. Nothing new is accepted | Nautobot, Forgejo, Flux, SPIRE servers until identities expire, Cilium's control part |
| **Loud** | Traffic continues, and a person is told | Zeek, Hubble, Wazuh, Prometheus, and any agent that goes silent |

1. Envoy refuses when OPA does not answer: `failure_mode_allow: false`.
2. Kyverno's webhook uses the failure policy `Fail` in production namespaces. The namespaces that Kyverno, Cilium and Flux need to start are exempt, so that a cluster can recover.
3. A watcher outside the environment checks that alerts still arrive.
4. Each exception is written in the layer document, with its reason.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Three behaviours by kind | One rule that people can remember | Exceptions must be written down |
| Everything fails closed | Strictest | Losing a log server would stop the business |
| Everything fails open | Best availability | An attacker only needs to break the control |

## Consequences

**Easier:** Knowing beforehand what an outage does, and testing it.

**Harder:** Parts that fail closed must be redundant, because they can now stop a service.

## Verification

CTL-04, TEL-03, KRN-09 and INT-09 pass. Test each row by stopping the component in a test environment.

## Sources

Read on 2026-12-24.

- [Envoy: external authorisation filter](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/ext_authz_filter)
- [Kubernetes: admission webhooks and their failure policy](https://kubernetes.io/docs/reference/access-authn-authz/extensible-admission-controllers/)
- The three kinds are our own summary.
