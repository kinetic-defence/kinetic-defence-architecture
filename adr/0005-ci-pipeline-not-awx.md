# 5. The CI pipeline runs deployments, not AWX

Date: 2026-12-24

## Status

Accepted

## Context

The starting material uses AWX to run Ansible and OpenTofu. The latest AWX release is 24.6.1 of 2 July 2024, and its README says that releases are paused during a large refactoring. A tool that can change every device needs regular security updates.

## Decision

**The CI pipeline renders and tests everything, and deploys to devices and clouds. AWX is not used.**

1. Runners that deploy are separate from runners that test.
2. Deploying needs approval from a second person where there is one. The approval is recorded on the pull request ([ADR-0012](0012-host-git-pipeline-and-registry-with-forgejo.md)).
3. Deploy runners get short-lived credentials from OpenBao. Test runners get none.
4. Clusters are not deployed to. Flux pulls from inside them ([ADR-0011](0011-deploy-to-clusters-with-flux.md)).

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| CI pipeline | Already needed for tests, and one audit trail | No ready-made job console |
| AWX | Job console and Ansible inventory | No current release |
| Nautobot Jobs | Close to the data | Gives the source of truth power to deploy, against P4 |

## Consequences

**Easier:** Tracing a change from request to deployment.

**Harder:** Running unplanned jobs from a web page.

## Verification

INT-03 and INT-04 pass. The AWX status was checked in its own repository on 2026-12-24.

## Sources

- [AWX: README and releases](https://github.com/ansible/awx)
- [Nautobot: webhooks](https://docs.nautobot.com/projects/core/en/stable/user-guide/platform-functionality/webhook/)
