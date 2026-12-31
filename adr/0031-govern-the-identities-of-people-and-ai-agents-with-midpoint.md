# 31. Govern the identities of people and AI agents with midPoint

Date: 2026-12-30

## Status

Proposed

## Context

[ADR-0030](0030-separate-everyday-privileged-and-root-access-into-three-trust-chains.md) says how people prove who they are. It does not say who decides that an account *exists*, what it may do, or when it ends. In KINETIC nothing does. This leaves four gaps:

1. **Leavers.** A person can have accounts in two chains. If one is forgotten, it stays open.
2. **Growing rights.** People change tasks and keep what they had. Nobody is asked whether it is still needed.
3. **AI agents.** They act like people, choosing their own steps, but have no owner on record and no end date.
4. **Reauthorisation.** [ADR-0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md) needs to know which accounts and agents belong to the same person.

This task is called **identity governance**: to decide and record who should have which access, why, and until when. It is identity management, and stays apart from access management ([ADR-0033](0033-separate-identity-management-from-access-management.md)).

## Decision

**midPoint is the source of truth for the identities of people and AI agents, their roles and their owners. It may close privileged access by itself, and may open it only with a second person.**

```mermaid
flowchart LR
    S["The organisation's<br/>list of people"] --> M["<b>midPoint</b><br/>who, which role,<br/>which owner,<br/>until when"]
    M -- "create, change,<br/>close" --> E["Everyday<br/>sign-in service"]
    M -- "prepare, close" --> D["Internal<br/>directory"]
    A["A second person"] -- "opens" --> D
    E --> K1["Everyday realm"]
    D --> K2["Privileged realm"]
    M -- "client of an agent" --> K1
    M -. "who belongs to whom,<br/>read only" .-> C["Suspension<br/>controller"]
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef d fill:#162436,stroke:#A5C0FF,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class M h
    class S,E,D n
    class K1,K2,C k
    class A d
```

### Who owns which identity

Each identity has one source of truth (INT-01), and each has a human owner.

| Identity | Source of truth | midPoint's part |
| :-- | :-- | :-- |
| **Human:** employees, contractors | midPoint, fed by the organisation's own list of people | All of it |
| **Human, privileged:** the separate account of ADR-0030 | midPoint | Prepares and closes. Does not open |
| **Non-human that acts:** AI agents | midPoint | Role, owner, purpose and end date |
| **Non-human that serves:** workloads | SPIRE registrations in Git, as today | Knows whether the owner still exists |
| **Machine:** nodes, devices | Nautobot, as today | Knows whether the owner still exists |
| **Emergency account** | None, on purpose. Kept offline | Must not know or touch it |

### Rules

1. **Roles, not single rights.** A role names what a task needs. midPoint gives the role, Keycloak puts it in the token, and OPA decides with it.
2. **The two chains stay apart.** midPoint uses separate credentials for the two account sources. In the internal directory it may create an account that is switched off, propose its groups, and switch an account off. A second person, with an account of their own in that directory, switches it on and adds it to a group. The directory enforces this, not midPoint.
3. **Closing is always automatic.** When a person leaves, the accounts in both chains are closed in the same run, and their agents with them.
4. **An AI agent is treated like a new colleague.** It has a human owner, a stated purpose, the smallest role for one task, and an end date of at most 90 days. If the owner leaves, the agent stops. It never gets a privileged role, and a harmful action needs a person's approval.
5. **Rights are reviewed.** Privileged roles every three months, all others once a year. A right that nobody confirms ends.
6. **A limit stops mass changes.** A run that would close more than 5% of the accounts stops and asks. midPoint calls this a *threshold*.
7. **midPoint does not lift a suspension.** ADR-0029 decides on trust now, and midPoint on access in general. An account can be right in midPoint and still suspended.
8. **Configuration is in Git,** as midPoint's own XML, with the usual approval. Scripts in it stay at simple mappings, because larger logic would be our own code in another language ([ADR-0007](0007-write-our-own-code-only-in-rust.md)).
9. **Place.** It belongs to the Intent layer, runs in the Platform zone, and is reached through the privileged realm. That realm must therefore exist first: two people make the first privileged accounts by hand, and midPoint takes them over.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **midPoint** (EUPL-1.2, OSI-approved) | Made for this: roles, approvals, reviews, limits for mass changes. Stable, supported connector for LDAP | A large Java system with a database, and a lot to learn. Its Google connector is described as dormant and limited |
| Apache Syncope (Apache-2.0) | Also made for identity management, at an open foundation | Not compared in depth here. The first alternative if midPoint fails its test |
| Accounts as files in Git, applied by the pipeline | No new product. Approval exists already | No reviews, end dates or link to the list of people without our own code. Personal data in Git history cannot easily be removed |
| Keycloak alone | Already in the design | Manages accounts and sign-in, but we found no reviews of rights and no owners. One product would decide and enforce, against P1 |
| Procedures by hand | Nothing to run | Leavers are forgotten, which is the gap that we want to close |

## Consequences

**Easier:** Closing everything that belongs to one person at once. Answering "who has access, and why?". Giving AI agents a limit before there are many.

**Harder:**

- **midPoint becomes a target.** Whoever controls it can give everyday roles, and close anybody's access. Rule 2 keeps privileged access out of reach.
- **Opening privileged access takes two steps,** and a second person must be available.
- **One more large system** (risk R1), and the first that holds personal data on purpose. How long it is kept must be decided.
- **Roles must be designed.** With poor roles, governance only makes disorder official.

**When it fails:** nothing changes for people who are signed in or have an account (*static*, [ADR-0016](0016-fail-closed-fail-static-or-fail-loud.md)). New accounts wait, and leavers must be closed by hand. That procedure must exist.

**Not solved:**

- **The internal directory is not chosen.** It must be able to enforce rule 2: midPoint may switch off, but not on. OpenLDAP is the first candidate, because its access rules treat *adding* a value and *deleting* one as two separate rights. It [passed the first test](#what-the-test-showed-on-30-december-2026), under conditions. Running it in earnest has not been tried.
- **The connection to the everyday sign-in service** depends on which one the organisation has.
- **How an agent's token shows for whom it acts.** Keycloak supports this kind of delegation only as a preview. Revoking a token does not revoke one that was exchanged for it, so the suspension list must name both the agent and the person.

**Would change if accepted:** the Intent, Edge and Control layers, the ownership table, sections 3 and 5 to 8, the flow matrix (Platform to the everyday sign-in service, through the outbound proxy), a new risk for midPoint, the runway (after EN4, see the [proposed order](../arc42/07-runway.md#proposed-six-more-enablers)), and the C4 model. None of these has been changed yet.

## Verification

Only the directory was tried, on throwaway containers ([results](#what-the-test-showed-on-30-december-2026)). Before this counts as working, show that:

1. a person who is marked as leaving can no longer sign in to either realm, and their agents are refused, within a time that is measured;
2. midPoint's own credentials cannot switch on a privileged account or add it to a group, tried directly against the directory;
3. a run that would close too many accounts stops;
4. an agent without an owner, or past its end date, gets no token;
5. a role that nobody confirms in a review is gone afterwards;
6. a suspended person stays suspended after midPoint has run;
7. midPoint is restored from a backup, and its first run changes nothing;
8. the emergency account is unknown to midPoint.

Checks 1 to 4 and 6 become numbered requirements if this record is accepted.

### The first test: off, but not on

This test comes first, because it can overturn this record. It needs three throwaway machines: OpenLDAP, midPoint and Keycloak. The lock is a value that is *added* to the account. midPoint gets the right to add it (`=a`) and not to delete it (`=z`). For groups it is the reverse: it may delete a member, and not add one.

| | Try with midPoint's own credentials | Must be |
| :-: | :-- | :-- |
| 1 | Lock an account, and remove it from a group | Allowed |
| 2 | Remove the lock, or replace its value | Refused |
| 3 | Add an account to a group | Refused |
| 4 | Delete an account and make it again without the lock, or rename it | Refused, or the new account is in no group |
| 5 | Set a password or a key of an account | Refused |
| 6 | Change the access rules themselves | Refused |

Then, with the parts together:

| | Try | Must be |
| :-: | :-- | :-- |
| 7 | A second person removes the lock with their own account | Allowed, and recorded |
| 8 | A locked person signs in to Keycloak with a hardware key | Refused. **This is the most doubtful one:** the key is checked by Keycloak and not by the directory, so Keycloak may not notice the lock |
| 9 | midPoint runs its normal comparison with the directory twice | No errors, and no attempt to undo the lock |

**Passed** when all nine are as expected. If 2 to 6 fail, try the next directory: 389 Directory Server is the second candidate, and its access rules have not been read yet.

### What the test showed on 30 December 2026

Tried with OpenLDAP 2.6.10, midPoint 4.11.1 and Keycloak 26.8.4 in throwaway containers, with invented accounts. The hardware key was a virtual one in a browser. The test was stopped before step 9 was complete.

**OpenLDAP can let midPoint switch an account off, and not on.** The choice of midPoint does not have to be looked at again for this reason.

| | Result |
| :-: | :-- |
| 1 to 3 | **As expected.** Six ways to remove the lock and four ways into a group were refused |
| 4 | **Failed at first, then passed.** If somebody deletes an account and leaves its name in a group, midPoint can make the account again, and it is back in the group. The directory must clean up its groups by itself (the overlay `refint`). With it, the new account was in no group |
| 5, 6 | **As expected.** The test used the setting `add_content_acl on`, so that the content of *new* accounts is checked too. Without it was not tried |
| 7 | **As expected.** The log names who removed the lock |
| 8 | **The doubt was right.** With default settings, a locked person signed in to Keycloak with the key, and a running session went on. Two ways refuse the sign-in. A *filter* that hides locked accounts works, but Keycloak then forgets the registered key. A *check of the lock in the sign-in flow* also works, and the key stays registered |
| 9 | **Partly.** midPoint made an account, and two comparisons after a lock from outside gave no error and no attempt to undo it. Not tried: midPoint closing an account by itself, and groups |

**Not shown:** that a person can sign in again with the same key after the lock is removed. The test did not reach a clean answer.

Four rules follow:

1. The directory cleans up its groups, and checks the content of new accounts.
2. Keycloak checks the lock in its sign-in flow, and does not hide locked accounts.
3. A lock must also **end running sessions**. The directory cannot do that ([ADR-0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md)).
4. **The directory does not enforce "a second person".** An account that may open access could also open it for itself, and midPoint could lock everybody who may open. So requests need an approval outside the directory, and the root realm needs a way back in.

## Sources

Read on 2026-12-30.

- midPoint 4.10: [approval](https://docs.evolveum.com/midpoint/reference/support-4.10/cases/approval/), [reviews of access](https://docs.evolveum.com/midpoint/reference/support-4.10/roles-policies/certification/), [thresholds](https://docs.evolveum.com/midpoint/reference/support-4.10/tasks/thresholds/) and [kinds of identity](https://docs.evolveum.com/midpoint/reference/support-4.10/schema/archetypes/)
- midPoint connectors: [LDAP](https://docs.evolveum.com/connectors/connectors/com.evolveum.polygon.connector.ldap.LdapConnector/) and [Google Apps](https://docs.evolveum.com/connectors/connectors/com.evolveum.polygon.connector.googleapps.GoogleAppsConnector/)
- [midPoint: licence](https://github.com/Evolveum/midpoint/blob/master/LICENSE), and [EUPL-1.2 at the Open Source Initiative](https://opensource.org/license/eupl-1-2)
- [Keycloak: token exchange, and what is preview](https://www.keycloak.org/securing-apps/token-exchange)
- [Apache Syncope](https://syncope.apache.org/)
- [OpenLDAP 2.6: `slapd.access`, separate rights to add and to delete values](https://www.openldap.org/software/man.cgi?query=slapd.access&sektion=5&apropos=0&manpath=OpenLDAP+2.6-Release)
- The rules, the numbers and the comparison of the options are our own assessment. The numbers are starting points.
