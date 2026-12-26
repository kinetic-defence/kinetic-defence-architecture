---
type: index
scope: Architecture
subject: "The seven KINETIC layers and the open-source projects used in each"
artifact: layer-index
status: proposed
owner: "@atterdag"
concepts: [defence-in-depth, licensing]
tags: [architecture, kinetic, index]
sources:
  - "The licence file of each project, read in its repository on 2026-12-24"
date: 2026-12-24
---

# Layers and projects

New to the subject? Read [the ideas behind the design](../arc42/08-concepts-explained.md) first.

Each KINETIC layer has one document with its purpose, projects, requirements, failures and limits. This page lists the projects of all seven. They are chosen, but not deployed or tested here.

| Layer | Projects |
| :-- | :-- |
| **K** [Kernel](kernel.md) (layer 5) | [Gitleaks](https://github.com/gitleaks/gitleaks), [Trivy](https://trivy.dev/), [cosign](https://www.sigstore.dev/), [Kyverno](https://kyverno.io/), [Tetragon](https://tetragon.io/), [Kairos](https://kairos.io/), [SELinux](https://github.com/SELinuxProject/selinux) or [AppArmor](https://apparmor.net/) |
| **I** [Identity](identity.md) (layer 2) | [SPIRE](https://spiffe.io/), [OpenBao](https://openbao.org/) |
| **N** [Network](network.md) (layer 4) | [Cilium](https://cilium.io/), [Calico](https://www.tigera.io/project-calico/), [OPNsense](https://opnsense.org/) or [pfSense CE](https://www.pfsense.org/), [Suricata](https://suricata.io/) |
| **E** [Edge](edge.md) (layer 1) | [Envoy](https://www.envoyproxy.io/), [Coraza](https://coraza.io/), [Keycloak](https://www.keycloak.org/), [NetBird](https://netbird.io/), [FreeRADIUS](https://www.freeradius.org/) |
| **T** [Telemetry](telemetry.md) (layer 6) | [Zeek](https://zeek.org/), [Hubble](https://github.com/cilium/hubble), [OpenTelemetry Collector](https://opentelemetry.io/docs/collector/), [VictoriaMetrics](https://victoriametrics.com/), [VictoriaLogs](https://docs.victoriametrics.com/victorialogs/), [vmalert](https://docs.victoriametrics.com/victoriametrics/vmalert/), [Alertmanager](https://prometheus.io/docs/alerting/latest/alertmanager/), [Perses](https://perses.dev/), [ntfy](https://ntfy.sh/), [Wazuh](https://wazuh.com/), [Mattermost](https://mattermost.com/), [restic](https://restic.net/) |
| **I** [Intent](intent.md) (layer 7) | [Nautobot](https://docs.nautobot.com/), [Git](https://git-scm.com/), [Forgejo](https://forgejo.org/) or [GitLab](https://docs.gitlab.com/), [Flux](https://fluxcd.io/), [Batfish](https://batfish.org/), [Ansible](https://docs.ansible.com/), [OpenTofu](https://opentofu.org/). For tests only: [Atomic Red Team](https://github.com/redcanaryco/atomic-red-team), [Chaos Mesh](https://chaos-mesh.org/), [ARTEX](https://github.com/BaaRai/ARTEX), [Strix](https://github.com/usestrix/strix) |
| **C** [Control](control.md) (layer 3) | [Envoy](https://www.envoyproxy.io/), [Cilium](https://cilium.io/), [Open Policy Agent (OPA)](https://www.openpolicyagent.org/) |

## How to read the project tables

- **Choice.** *Initial* projects were named in the starting material. *Added* projects came later, and the maintainer confirmed them on 2026-12-24: NetBird, OpenBao, cosign, Kyverno, Wazuh and restic fill roles that had no project, Kairos builds the hosts, Forgejo hosts Git, the pipeline and the registry, the OpenTelemetry Collector, VictoriaMetrics and VictoriaLogs carry and store telemetry, GitLab is an alternative to Forgejo, and Atomic Red Team, Chaos Mesh, ARTEX and Strix test the layers. The maintainer added SELinux and AppArmor on 2026-12-25; a host uses one of them. They added Perses, vmalert, Alertmanager and ntfy on the same day, in place of Grafana. OPNsense, pfSense CE and Suricata are *proposed*, and wait for the maintainer. [ADR-0009](../adr/0009-build-virtual-machine-hosts-from-immutable-kairos-images.md) says how Kairos is used.
- **Licence.** As stated in the project's repository on 2026-12-24, or 2026-12-25 for SELinux, AppArmor, vmalert, Alertmanager, Perses and ntfy, and 2026-12-26 for OPNsense, pfSense CE and Suricata. All are OSI-approved, except parts of Mattermost and the paid editions of VictoriaMetrics and VictoriaLogs ([Telemetry](telemetry.md#limits)), and parts of GitLab ([Intent](intent.md#limits)). pfSense also has a paid edition, Plus, that is not open source and not used here.
- **Logo.** Shown only where the owner's published terms allow it. A missing logo says nothing about the project. [The logo list](../assets/logos/README.md) has the source and terms of each.

## Roles filled since 24 December 2026

These roles had no project, or a new project was asked for. The maintainer has accepted every choice of a project, except the last, which is proposed.

| Role | Choice | Decision | Status |
| :-- | :-- | :-- | :-- |
| Outbound proxy | Envoy, as a separate deployment | [ADR-0010](../adr/0010-send-outbound-traffic-through-envoy.md) | Accepted |
| Service mesh | Cilium, already in use for the Network layer | [ADR-0017](../adr/0017-use-cilium-service-mesh-between-services.md) | Accepted |
| GitOps controller | Flux | [ADR-0011](../adr/0011-deploy-to-clusters-with-flux.md) | Accepted |
| Git hosting, pipeline and registry | Forgejo | [ADR-0012](../adr/0012-host-git-pipeline-and-registry-with-forgejo.md) | Accepted |
| Export of network intent | Our own Rust program | [Section 5.4](../arc42/05-building-block-view.md#54-our-own-code-the-intent-exporter) | Designed, not written |
| Collection of telemetry | OpenTelemetry Collector | [ADR-0018](../adr/0018-collect-telemetry-with-the-opentelemetry-collector.md) | Accepted |
| Storage of metrics and logs | VictoriaMetrics and VictoriaLogs, instead of Prometheus | [ADR-0019](../adr/0019-store-metrics-and-logs-with-victoriametrics-and-victorialogs.md) | Accepted |
| Alternative to Forgejo | GitLab, under conditions | [ADR-0020](../adr/0020-allow-gitlab-in-place-of-forgejo.md) | Accepted |
| Incident response workflows | None yet. Kogito is the first candidate | [ADR-0021](../adr/0021-leave-kogito-out-until-a-response-needs-a-workflow-engine.md) | Accepted |
| Continuous testing of every layer | Atomic Red Team, Chaos Mesh, and ARTEX with Strix in a closed range | [ADR-0022](../adr/0022-test-every-layer-continuously-in-three-ways.md) | Accepted |
| Limits on every program of a host | SELinux or AppArmor, as the distribution of the host does | [ADR-0026](../adr/0026-confine-programs-with-selinux-or-apparmor.md) | Accepted |
| Dashboards and alerts | Perses shows, vmalert, Alertmanager and ntfy warn, instead of Grafana | [ADR-0027](../adr/0027-show-telemetry-with-perses-and-alert-with-vmalert.md) | Accepted |
| Firewall between zones, and detection of known attacks | OPNsense with Suricata. pfSense CE as an alternative | [ADR-0028](../adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md) | Proposed |

A new project follows [ADR-0006](../adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md): one layer, a stated purpose, and an OSI-approved licence.
