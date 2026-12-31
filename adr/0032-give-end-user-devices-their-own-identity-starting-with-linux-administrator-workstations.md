# 32. Give end-user devices their own identity, starting with Linux administrator workstations

Date: 2026-12-30

## Status

Proposed

## Context

An administrator works on a computer. [ADR-0030](0030-separate-everyday-privileged-and-root-access-into-three-trust-chains.md) asks the *person* for proof, and nothing asks the *computer*. KINETIC knows it only by its address in the private network. This leaves three gaps:

1. A stolen session works from any computer that can join the private network.
2. A suspect computer cannot be suspended by itself ([ADR-0029](0029-suspend-a-suspect-identity-until-it-is-reauthorised.md)).
3. Nothing reports what happens on the computer from which everything else can be changed.

We assume that any end-user device may already be compromised. No tool on the device can prove the opposite.

## Decision

**A device has an identity of its own, rooted in its TPM. A management interface accepts a person only together with a known device. Linux administrator workstations come first.**

```mermaid
flowchart LR
    subgraph W["Administrator workstation"]
        U["Person with a<br/>hardware key"]
        S["SPIRE agent<br/>and TPM"]
        T["Tetragon"]
    end
    U -- "who" --> K["Keycloak,<br/>privileged realm"]
    K --> E["Envoy and OPA<br/>person <b>and</b> device"]
    S -- "which device" --> E
    E --> M["Management<br/>interface"]
    T -- "evidence" --> A["Alerts"] --> L["List of suspended<br/>identities"] --> E
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef n fill:#475569,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class U,S,T n
    class K,E,A k
    class L h
```

### What each part proves

| Part | Proves | Does not prove |
| :-- | :-- | :-- |
| **SPIRE agent**, with the TPM (`tpm_devid`) | Which device this is. The key cannot be copied to another one | That the device is clean |
| **Hardware key** | That the person is there and touched it | What the computer does with the session afterwards |
| **Tetragon** | What the kernel saw | Anything certain, once an attacker is root: they can stop it or mislead it |
| **Linux Hello**, later | That the person unlocked this device | That a separate key was used |

### Rules

1. **Nautobot lists the devices, and each has an owner.** OPA refuses a device that is not listed, or that is used by somebody else. This is the division of [ADR-0033](0033-separate-identity-management-from-access-management.md).
2. **Devices have a trust domain of their own.** This adds to [ADR-0014](0014-one-spiffe-trust-domain-per-environment.md). Only the entrance to the management interfaces accepts it, and no workload does.
3. **Both identities must be good.** Person and device are suspended and reauthorised separately.
4. **Tetragon is one source, never two.** ADR-0029 asks for two different sources, so the second must come from outside the device, for example Envoy. A device that falls silent raises an alert.
5. **Tetragon watches a short, published list of events:** changes to the SPIRE agent, to Tetragon and to the confinement of programs, and programs that read keys. It does not record what a person types, reads or visits. It reports first, and refuses only after a full business cycle.
6. **Events travel like all others,** through an Envoy at the zone border ([ADR-0024](0024-put-envoy-on-the-telemetry-road.md)), and carry the identity of the device.
7. **A workstation can be installed again at any time,** from a signed image. Nothing is kept only there.
8. **Linux Hello stays out of the privileged realm.** Websites see it as a security key, although it lives inside the computer. Keycloak must therefore ask for attestation there, and accept only listed key models (*Acceptable AAGUIDs*).

### When Linux Hello may be used

It could replace a separate key in the *everyday* realm. Today it is pre-alpha, passkeys in the browser are not built, and nobody independent has audited it. It may be used when all three have changed. Until then a hardware key does the task. It and SPIRE may share a TPM, with separate keys, and neither needs the other.

### How a device is reauthorised

| Violation | Way back (levels of ADR-0029) |
| :-- | :-- |
| Unusual, with no sign of an intruder | **1.** The owner signs in again with the key |
| A harmful action was refused, or Tetragon fell silent | **2.** A second person checks the device and approves |
| Signs of an intruder, or the device was lost | **3.** Installed again, with a new TPM key and certificate, then level 2 |

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **SPIRE on the device, with the TPM** | Same system and same short lifetimes as workloads. A node can be banned | Each device must be prepared by hand or by a tool. Browsers do not use it by themselves |
| A certificate in the TPM from our own certificate authority, without SPIRE | Simpler, and closer to what browsers support | Lives long, so it needs its own renewal and revocation. **The way back if the first check below fails** |
| The NetBird key only, as now | Nothing to build | Shows that a device was once allowed in. The service behind it does not see which one |
| No check of the device | No cost | The three gaps remain |

## Consequences

**Easier:** Stopping a stolen session, because it does not work from another computer. Suspending a device without stopping the person. Seeing which device made a change.

**Harder:**

- **Preparing each device.** An internal certificate authority must sign its TPM key before it can be used. It is one more root of trust to protect.
- **Not every TPM works.** SPIRE needs the manufacturer's certificate in the TPM, and its documentation says that some firmware TPMs have none. Check the models before buying or enrolling.
- **Watching a computer that a person uses is monitoring of staff.** Legal advice, and talks with those who represent the staff, come before the first installation.
- **A broken workstation stops an administrator.** Each needs a second listed device, or access to a shared one. The emergency way in must need neither.

**Not solved:**

- **How a browser shows the device identity.** SPIRE gives it to programs, not to browsers. The likely answer is a small Envoy on the device, which adds it. How the entrance then joins device and person safely is open, and is the first thing to test.
- **Malware in the person's own session** can use both identities while the person works. A key that cannot be copied keeps the attacker on that device. Harmful changes still need a second person in Git.
- **SSH** and other access without HTTP.
- **Windows and macOS.** Section 3 lists Windows as not covered yet, and this record does not change that. Linux Hello is for Linux only, and the Tetragon set-up described here is too.
- **Everyday devices and phones.** They keep access to applications only, as in ADR-0030.

**Would change if accepted:** sections 2, 3 and 5 to 8, the Kernel, Identity and Edge layers, ADR-0014's list of trust domains, the ownership table, the runway (after EN4, EN7 and EN9), and the C4 model. None of these has been changed yet.

## Verification

Nothing has been built or tested. Show, in this order, that:

1. an administrator opens a management interface in a normal browser, and the entrance sees both the person and the device;
2. the same person with a valid session is refused from a device that is not listed, and from one that belongs to somebody else;
3. the device's files, copied to another computer, give no identity there;
4. a suspended device is refused while its owner can work from another one;
5. a device identity is refused by a workload;
6. a virtual security key cannot be registered in the privileged realm;
7. stopping Tetragon as root raises an alert within a time that is measured;
8. a workstation is installed again and back in use, with the time written down;
9. the emergency way in works without any listed device.

Checks 1 to 6 become numbered requirements if this record is accepted.

## Sources

Read on 2026-12-30.

- SPIRE: [TPM attestation](https://github.com/spiffe/spire/blob/main/doc/plugin_server_nodeattestor_tpm_devid.md), [preparing devices, and which TPMs work](https://github.com/spiffe/spire/blob/main/doc/tpm_deployment_walkthrough.md), and [banning a node](https://github.com/spiffe/spire/blob/main/doc/spire_server.md)
- [Keycloak: attestation and acceptable key models](https://www.keycloak.org/docs/latest/server_admin/index.html)
- Tetragon: [as a service without Kubernetes](https://tetragon.io/docs/installation/package/), and [enforcement](https://tetragon.io/docs/concepts/enforcement/)
- [Linux Hello: status, and how websites see it](https://github.com/LinuxHello/linux-hello)
- The rules, the list of events and the comparison of the options are our own assessment.
