# 4. OpenTofu replaces Terraform, and Consul is left out

Date: 2026-12-24

## Status

Accepted

## Context

The starting material names Terraform and Consul as open source. HashiCorp moved both to the Business Source Licence in 2023, which is not an open-source licence. Principle P7 requires open source.

## Decision

**Use OpenTofu for cloud provisioning. Do not use Consul.**

1. Nautobot, DNS and Kubernetes provide service locations.
2. Dynamic services outside Kubernetes need a new ADR.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| OpenTofu, no Consul | Meets P7, with fewer parts to run | Differences from Terraform need checking when migrating |
| Terraform and Consul | Widely known | Does not meet P7 |

## Consequences

**Easier:** Keeping the whole design open source.

**Harder:** Finding dynamic services outside Kubernetes.

## Verification

No BSL-licensed component in `workspace.dsl`. Checked on 2026-12-24: the licence files of Terraform and Consul both state the Business Source License, and OpenTofu's states MPL-2.0.

## Sources

- [Terraform: LICENSE](https://github.com/hashicorp/terraform/blob/main/LICENSE)
- [Consul: LICENSE](https://github.com/hashicorp/consul/blob/main/LICENSE)
- [OpenTofu: LICENSE](https://github.com/opentofu/opentofu/blob/main/LICENSE)
- [HashiCorp licensing FAQ](https://www.hashicorp.com/license-faq)
