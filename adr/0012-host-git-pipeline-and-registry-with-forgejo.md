# 12. Host Git, the pipeline and the registry with Forgejo

Date: 2026-12-24

## Status

Accepted

## Context

[ADR-0002](0002-nautobot-is-the-network-source-of-truth.md) gives Git all policy except network facts, and [ADR-0005](0005-ci-pipeline-not-awx.md) lets a pipeline deploy it. Neither names a product. Three roles are open: a place for repositories and approvals, a pipeline, and a registry for signed artefacts.

These roles hold the power to change every layer. A small team must be able to run them itself, and one failure must not be enough to change production.

## Decision

**Forgejo hosts the repositories, records approvals, starts the pipeline and stores the artefacts. It holds none of the keys.**

1. Protected branches require checks and the approval of a second person. **That approval is the record** that ADR-0002 and ADR-0005 need.
2. Runners are Forgejo Runners in two separate groups. *Test runners* handle proposed changes, and have no secrets and no path to production. *Deploy runners* accept only approved versions.
3. Jobs hold no stored credentials. A deploy job proves itself to OpenBao with a short-lived token from Forgejo, and gets a credential for that job only.
4. Images and bundles are signed through OpenBao's transit engine. The signing key never leaves OpenBao.
5. Clusters and hosts verify the signature themselves, so a changed registry cannot deliver software.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Forgejo (GPL-3.0) | One small service for all three roles, developed in the open by a community | Three roles in one product |
| Gitea (MIT) | Close relative with similar functions | Not compared in depth here |
| GitLab, self-managed | Broad and widely known | Open core: some functions are not open source. Heavier to run |
| GitHub or another hosted service | Nothing to run | Not open source, and control of every layer depends on an outside party |
| Separate products, such as Woodpecker and zot | One failure affects one role | Three products to connect, patch and protect |

## Consequences

**Easier:** Following one change from proposal to signed artefact in one place.

**Harder:** Protecting Forgejo. An administrator of Forgejo can change branch rules, so export the audit trail and review that role. This is R14 in [section 11](../arc42/11-risks-and-technical-debt.md).

**Not solved:** an approver and the author who work together, or a stolen session of each.

## Verification

INT-03, INT-04, INT-08 and KRN-02 pass. **Not verified:** that OpenBao's JWT sign-in accepts the tokens that Forgejo issues. Both sides document the standard (OpenID Connect), but we found no published test of the pair. This was still open at acceptance. Test it before the pipeline is built.

## Sources

Read on 2026-12-24.

- [Forgejo: licence and source](https://codeberg.org/forgejo/forgejo)
- [Forgejo: protected branches](https://forgejo.org/docs/latest/user/protection/)
- [Forgejo Actions: OpenID Connect](https://forgejo.org/docs/latest/user/actions/security-openid-connect/)
- [Forgejo: container registry](https://forgejo.org/docs/latest/user/packages/container/)
- [OpenBao: JWT and OIDC sign-in](https://openbao.org/docs/auth/jwt/) and [transit engine](https://openbao.org/docs/secrets/transit/)
- [cosign: key management](https://docs.sigstore.dev/cosign/key_management/overview/)
