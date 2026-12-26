# KINETIC Defence architecture

**KINETIC: open-source defence in depth.** Assume that each layer will fail, and make the next one independent of it.

![KINETIC on one page](assets/diagrams/one-page-overview.svg)

**New to the subject?** Start with [the ideas, explained](arc42/08-concepts-explained.md). It needs no knowledge of security.

This repository holds the architecture: principles, requirements, decisions, C4 model and risks. It contains no deployment code.

## Status and ambition

- **Now: a prototype.** This reference architecture is being built and tested in a test lab. The prototype cannot demonstrate the architecture yet, so do not rely on the design to protect a real environment.
- **Next: examples to try.** Once the prototype can demonstrate the architecture, tangible examples that people can try out will be released.
- **Ambition: the missing glue code.** We also aim to build all the glue code for integrations that are not in place today. [Where our own code is needed](arc42/08-integration.md#where-our-own-code-is-needed) lists what we have found so far.

The design is a first draft, 26 December 2026. The maintainer has decided on 27 of 28 ADRs: 25 are accepted, 0003 is superseded and 0013 is rejected. [0028](adr/0028-guard-the-zone-borders-with-opnsense-and-suricata.md), about the firewall, is proposed. Some connections were [tried on throwaway machines](arc42/08-integration.md#what-the-first-test-showed).

## Principles

- **Reuse first.** Existing open-source projects provide the controls. We mainly write the glue between them ([ADR-0006](adr/0006-reuse-open-source-projects-and-write-mainly-glue-code.md)).
- **Our own code is Rust.** Policy and configuration keep the language of the project that reads them ([ADR-0007](adr/0007-write-our-own-code-only-in-rust.md)).
- **Independent layers.** One failed layer or stolen credential must not open a second layer.

[Section 4](arc42/04-solution-strategy.md) has all nine.

**Want to build it?** [How the parts connect](arc42/08-integration.md) says which joints are proven, and the [architectural runway](arc42/07-runway.md) says what to build first.

## The layers and their projects

The maintainer has confirmed all projects except OPNsense, pfSense CE and Suricata, which are proposed. A place in this list does not mean that a project has been tested here. [What the first test showed](arc42/08-integration.md#what-the-first-test-showed) names those that have.

| | Layer | | Projects |
| :-: | :-- | :-- | :-- |
| **K** | [Kernel](layers/kernel.md) | <a href="https://trivy.dev/"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/logos/trivy-dark.svg"><img src="assets/logos/trivy.svg" alt="Trivy logo" height="32"></picture></a> <a href="https://www.sigstore.dev/"><img src="assets/logos/cosign.svg" alt="cosign logo" height="32"></a> <a href="https://kyverno.io/"><img src="assets/logos/kyverno.svg" alt="Kyverno logo" height="32"></a> <a href="https://tetragon.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/logos/tetragon-dark.svg"><img src="assets/logos/tetragon.svg" alt="Tetragon logo" height="32"></picture></a> <a href="https://kairos.io/"><img src="assets/logos/kairos.svg" alt="Kairos logo" height="32"></a> | Gitleaks, Trivy, cosign, Kyverno, Tetragon, Kairos, SELinux or AppArmor |
| **I** | [Identity](layers/identity.md) | <a href="https://spiffe.io/"><img src="assets/logos/spire.svg" alt="SPIRE logo" height="32"></a> <a href="https://openbao.org/"><img src="assets/logos/openbao.svg" alt="OpenBao logo" height="32"></a> | SPIRE, OpenBao |
| **N** | [Network](layers/network.md) | <a href="https://cilium.io/"><img src="assets/logos/cilium.svg" alt="Cilium logo" height="32"></a> | Cilium, Calico, OPNsense or pfSense CE, Suricata |
| **E** | [Edge](layers/edge.md) | <a href="https://www.envoyproxy.io/"><img src="assets/logos/envoy.svg" alt="Envoy logo" height="32"></a> <a href="https://www.keycloak.org/"><img src="assets/logos/keycloak.svg" alt="Keycloak logo" height="32"></a> | Envoy, Coraza, Keycloak, NetBird, FreeRADIUS |
| **T** | [Telemetry](layers/telemetry.md) | <a href="https://opentelemetry.io/"><img src="assets/logos/opentelemetry.svg" alt="OpenTelemetry logo" height="32"></a> <a href="https://wazuh.com/"><img src="assets/logos/wazuh.svg" alt="Wazuh logo" height="32"></a> <a href="https://perses.dev/"><img src="assets/logos/perses.svg" alt="Perses logo" height="32"></a> | Zeek, Hubble, OpenTelemetry Collector, VictoriaMetrics, VictoriaLogs, vmalert, Alertmanager, Perses, ntfy, Wazuh, Mattermost, restic |
| **I** | [Intent](layers/intent.md) | <a href="https://git-scm.com/"><img src="assets/logos/git.svg" alt="Git logo" height="32"></a> <a href="https://forgejo.org/"><img src="assets/logos/forgejo.svg" alt="Forgejo logo" height="32"></a> <a href="https://fluxcd.io/"><img src="assets/logos/flux.svg" alt="Flux logo" height="32"></a> <a href="https://opentofu.org/"><img src="assets/logos/opentofu.svg" alt="OpenTofu logo" height="32"></a> | Nautobot, Git, Forgejo (or GitLab), Flux, Batfish, Ansible, OpenTofu. For tests only: Atomic Red Team, Chaos Mesh, ARTEX, Strix |
| **C** | [Control](layers/control.md) | <a href="https://www.envoyproxy.io/"><img src="assets/logos/envoy.svg" alt="Envoy logo" height="32"></a> <a href="https://www.openpolicyagent.org/"><img src="assets/logos/open-policy-agent.svg" alt="Open Policy Agent (OPA) logo" height="32"></a> | Envoy, Cilium, Open Policy Agent (OPA) |

[Layers and projects](layers/README.md) gives the purpose and licence of each. A logo is shown only where its owner's published terms allow it, so a missing logo says nothing about the project.

## Where to find what

| Path | Content |
| :-- | :-- |
| [`arc42/`](arc42/README.md) | The architecture in twelve sections. Start with [section 1](arc42/01-introduction-and-goals.md) |
| [`layers/`](layers/README.md) | One document per layer: projects, requirements, failures and limits |
| [`adr/`](arc42/09-architecture-decisions.md) | Architecture decision records, listed in section 9 |
| [`workspace.dsl`](workspace.dsl) | The C4 model in Structurizr DSL, the source of every system diagram |
| [`assets/diagrams/`](assets/diagrams/) | Pictures that explain an idea, drawn by hand |
| [`assets/logos/`](assets/logos/README.md) | Project logos, with source and terms |
| [`site/`](site/) | Style, logo and fonts of the website |
| [`xtask/`](xtask/) | The checks and the website build for this repository, in Rust |

## Checks

```bash
cargo xtask check
```

```bash
cargo xtask model
```

The first checks notes, links, requirement IDs, ADRs, images, logos and workflows. The second validates the model and updates the diagrams in `arc42/`. It needs Docker or Podman.

## Website

<https://kinetic-defence.github.io/kinetic-defence-architecture/> shows the notes, decisions and model of `main`. [structurizr-site-generatr](https://github.com/avisi-cloud/structurizr-site-generatr) (Apache-2.0) makes the pages, as it does for [Linux Hello](https://linuxhello.github.io/linux-hello-architecture/main/). Nothing is written for the website alone.

```bash
cargo xtask site
```

This builds the website in `target/site` and checks its links. It needs Docker or Podman. To read the result, serve `target/site` with any web server and open `/kinetic-defence-architecture/`. The website hosts its own fonts and scripts, so a visitor makes no third-party requests.

## Contributing

Read the [contribution guide](https://github.com/kinetic-defence/.github/blob/main/CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). Report a security problem as the [security policy](https://github.com/kinetic-defence/.github/blob/main/SECURITY.md) describes.

## Licence

[MIT](LICENSE), for documents and code. The project logos are not covered: they belong to their owners, under [these terms](assets/logos/README.md). The fonts in `site/fonts/` are under the SIL Open Font License 1.1. KINETIC Defence is not affiliated with or endorsed by any of the projects.
