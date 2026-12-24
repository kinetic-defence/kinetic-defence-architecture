# 20. Allow GitLab in place of Forgejo

Date: 2026-12-24

## Status

Proposed

## Context

[ADR-0012](0012-host-git-pipeline-and-registry-with-forgejo.md) chose Forgejo for Git, the pipeline and the registry. On the same day the maintainer asked to add GitLab, which fills the same three roles. An organisation that already runs GitLab will not want a second product for them.

The difficulty is one function. ADR-0012 depends on the approval of a second person, *enforced* by the host. GitLab's documentation says that approvals in the Free tier "are optional and don't prevent merging without approval". Required approvals need the Premium tier, whose code is not open source.

| What the design needs | Forgejo | GitLab, open-source code | GitLab Premium |
| :-- | :-: | :-: | :-: |
| Merging needs a second person's approval | Yes | **No** | Yes |
| Short-lived sign-in tokens for jobs | Yes | Yes | Yes |
| Container registry | Yes | Yes | Yes |
| Complete audit trail | Not compared | Few events | Yes |
| All parts open source | Yes | Yes | **No** |

## Decision

**Forgejo stays the reference. An environment that already runs GitLab may use it in place of Forgejo, if it meets the conditions below.**

1. **One host for each environment.** The same policy is never in both, because each item has one source of truth (INT-01).
2. **The approval is enforced.** With Premium, use required approvals, and record the exception to principle P7. With the open-source code, only the *Maintainer* role may merge, nobody may push, and people who propose changes do not have that role.
3. **That second way is weaker**, and the environment records it as a known gap: a maintainer can still merge their own change.
4. **The rest of ADR-0012 applies unchanged:** separate test and deploy runners, no stored credentials, signing through OpenBao, and signatures checked by clusters and hosts. GitLab's own Secrets Manager does not replace OpenBao.
5. **Flux still deploys to clusters** ([ADR-0011](0011-deploy-to-clusters-with-flux.md)), and the pipeline still deploys the rest ([ADR-0005](0005-ci-pipeline-not-awx.md)).

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| Forgejo as reference, GitLab allowed | Open source by default, and usable where GitLab exists | Two products to keep correct in the documents |
| GitLab replaces Forgejo, open-source code | One widely known product, without a licence question | The second approval is not enforced, so INT-04 rests on roles |
| GitLab Premium replaces Forgejo | Enforced approvals and a full audit trail | Not open source, against P7. Costs money |
| Both in one environment, with different tasks | Each used for its strength | Two systems that can change every layer, and twice the protection |

If the maintainer wants GitLab as the reference, this record is rejected, and a new one supersedes ADR-0012 and decides the exception to P7.

## Consequences

**Easier:** Using KINETIC where GitLab is already in place.

**Harder:** GitLab needs more machine: its documentation gives 8 vCPU and 16 GB of memory as the baseline for one server.

**Better than with Forgejo:** the open question about OpenBao. GitLab's own Secrets Manager is built on OpenBao, and its jobs sign in to it. That shows that the two can work together. Our own set-up of the pair is still untested.

**Changed with it:** the Intent layer and the build order. The C4 model shows the reference, so it keeps Forgejo.

## Verification

INT-03, INT-04, INT-08 and KRN-02 pass with GitLab too. Try to merge a change without a second person: as its author, and as a maintainer.

## Sources

Read on 2026-12-24, for GitLab 19.7.

- [GitLab: licence, and the directories it does not cover](https://gitlab.com/gitlab-org/gitlab/-/blob/master/LICENSE)
- [Merge request approvals: optional in Free, required in Premium](https://docs.gitlab.com/user/project/merge_requests/approvals/)
- [Protected branches: roles that may merge](https://docs.gitlab.com/user/project/repository/branches/protected/)
- [Sign-in tokens for jobs, all tiers](https://docs.gitlab.com/ci/secrets/id_token_authentication/)
- [Container registry, all tiers](https://docs.gitlab.com/user/packages/container_registry/)
- [Audit log: few events in Free](https://docs.gitlab.com/administration/logs/#audit_jsonlog)
- [Secrets Manager, built on OpenBao, Premium](https://docs.gitlab.com/administration/secrets_manager/)
- [Installation requirements](https://docs.gitlab.com/install/requirements/)
- The entries for Forgejo come from the sources of ADR-0012.
