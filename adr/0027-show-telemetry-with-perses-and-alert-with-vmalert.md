# 27. Show telemetry with Perses, and raise alerts with vmalert and Alertmanager

Date: 2026-12-25

## Status

Accepted

Amends [19. Store metrics and logs with VictoriaMetrics and VictoriaLogs](0019-store-metrics-and-logs-with-victoriametrics-and-victorialogs.md)

## Context

The maintainer asked on 2026-12-25 to include [Perses](https://perses.dev/), an open-source project for dashboards.

[ADR-0019](0019-store-metrics-and-logs-with-victoriametrics-and-victorialogs.md) gives Grafana two tasks: to *show* people what is in the stores, and to *warn* them. Perses does only the first. It has no function that raises an alert, and its roadmap names only a *view* of alerts, as an idea for later. So Perses cannot simply take Grafana's place. Something else must warn, or Grafana must stay for that.

Perses can read what we store. The supplier of our stores documents both connections: VictoriaMetrics through the Prometheus plug-in of Perses, and VictoriaLogs through a plug-in of its own, first in Perses 0.53.

## Decision

**Perses shows. vmalert and Alertmanager warn. Grafana leaves the design.**

| Task | Done by | Licence |
| :-- | :-- | :-- |
| Show me | Perses | Apache-2.0 |
| Is something wrong? | vmalert, a program of VictoriaMetrics. It asks both stores the questions in our alert rules | Apache-2.0 |
| Whom do we tell, and how often? | Alertmanager, a program of the Prometheus project. It groups alerts, drops repeats, and passes them to ntfy | Apache-2.0 |
| Reach that person | ntfy, on a server of our own. It shows a message on a phone or a computer | Apache-2.0 or GPL-2.0, as the user chooses |
| Do these events together mean an attack? | Wazuh, when alert rules are not enough | As before |

```mermaid
flowchart LR
    M["Numbers<br/>VictoriaMetrics"] --> P["Show<br/>Perses"]
    L["Events<br/>VictoriaLogs"] --> P
    M --> V["Check the rules<br/>vmalert"]
    L --> V
    V --> A["Group and send<br/>Alertmanager"] --> N["Reach the phone<br/>ntfy"] --> H["A person"]
    P -. "looks, when needed" .-> H
    classDef k fill:#1D4ED8,stroke:#162436,color:#FFFFFF
    classDef h fill:#0F766E,stroke:#162436,color:#FFFFFF
    class M,L,P,V,A,N k
    class H h
```

1. **Warning does not depend on showing.** If Perses stops, is attacked or is being updated, alerts still go out.
2. **Everything comes from Git.** Dashboards, alert rules and routes are files that are reviewed like other policy. Perses loads its files at start and again at intervals, and runs with `readonly` switched on, so nobody changes a dashboard in the browser.
3. **Least access.** Perses and vmalert read the stores through `vmauth` with separate read-only accounts. vmalert has one more right: to write the state of its alerts to VictoriaMetrics, so that a restart does not forget them.
4. **Perses can reach `vmauth` and nothing else.** It passes queries on, and a user who may create a data source can make it call any address that it can reach. Its documentation advises limits in the network as well. In version 0.55.2, `readonly` does not close that road.
5. **Two copies of vmalert,** one for each store, as the supplier recommends.
6. **Fixed releases only,** no alpha or beta versions.
7. **Our own ntfy server,** in the Telemetry zone. ntfy.sh, the public service of the project, would hold the text of every alert outside our control, and would tell a third party when and where we are under attack.
8. **Closed topics.** A topic is the named channel that a phone listens to. ntfy lets everyone read and write by default, so ours refuses by default (`deny-all`). Alertmanager gets a token that may only write, and each person an account that may only read.

Mattermost keeps its other tasks: approvals, and the alerts of Wazuh.

ADR-0019 stays in force in all other points.

## Options considered

| Option | For | Against |
| :-- | :-- | :-- |
| **Perses, with vmalert and Alertmanager** | Showing and warning fail separately. All parts under Apache-2.0. The supplier documents vmalert for both of our stores | Three programs in place of one. Perses is young. Sign-in is harder (see below) |
| Perses beside Grafana, which keeps the alerts | Smallest change. Grafana's alerting stays | Two programs that draw dashboards, two sign-ins, two sets of plug-ins to update. Risk R1 is already too many components |
| Grafana alone, as now | One program. Widely known. Can check a sign-in against a local file of keys | Does not do what the maintainer asked. One failure stops showing and warning together. AGPL-3.0 |
| Perses alone | Fewest programs | Nobody is warned: TEL-02, TEL-03 and TEL-09 fail |

Where alerts go. The maintainer chose ntfy, on a server of our own, on the same day:

| Option | For | Against |
| :-- | :-- | :-- |
| **ntfy on our own server** | Alertmanager needs no extra program: ntfy has a template for its messages. The text of an alert stays with us. Fully open source | One more program. iPhones still need ntfy.sh to be woken (see below) |
| ntfy.sh, the public service | Nothing to run | Alert texts are held by a third party. Alerting depends on the internet and on that service |
| Mattermost, as before | Already in the design | Open core, and made for conversation. A person must have it open or be notified by it |

## Consequences

**Easier:** Reviewing a dashboard, because it is a file with a published form that tools can check. Keeping the warning alive when the screens are down. Answering questions about licences, because the parts that show and warn are all under Apache-2.0.

**Harder:**

- **Running it.** Four programs in place of one, though only Perses and ntfy have screens that people need daily.
- **Trusting its age.** Perses is a *sandbox* project of the CNCF, which describes that level as experimental and not yet widely tested in production. Its versions still begin with 0, and the plug-in for VictoriaLogs is at 0.5.2. If it fails us, only the screens are lost, and the stores and alerts stay.
- **Signing in.** Perses finishes a sign-in by calling Keycloak itself. The Telemetry zone may not open that connection ([finding 3](../arc42/08-integration.md#3-the-telemetry-zone-cannot-fetch-an-identity)). We found no setting that checks a token against a local file of keys, which Grafana has.
- **iPhones still depend on an outside service.** Apple does not let an app keep listening. Without help, a message can take 20 to 30 minutes, or hours. ntfy can ask ntfy.sh to wake the phone. That request holds only the number of the message and a hash of the topic's address, and the phone then fetches the text from our server. It leaves through the outbound proxy, which lists ntfy.sh as a destination. Android phones need none of this: the app keeps its own connection.
- **Reaching our server.** A phone must reach ntfy from anywhere, through the Edge zone.
- **Knowing that somebody read it.** We found no way in ntfy to confirm an alert. TEL-09 needs one, so a person confirms in another place until this is solved.
- **Taking rights away.** Perses keeps the roles it read from Keycloak until the session ends. A person who loses a role there can keep it in Perses until then, so sessions must be short.

**What Perses does not show:** Wazuh keeps its own screens. We have not checked whether Perses can read Wazuh's store. Traces are possible, with plug-ins for Tempo and Jaeger, but KINETIC stores none yet.

**Changed with it:** the Telemetry layer, sections 1, 4, 5, 7, 8, 9, 11 and 12, the C4 model, and joints J33, J34, J44, J47 and J49 to J51.

## Verification

TEL-01 to TEL-03, TEL-06, TEL-08 and TEL-09 pass. The maintainer accepted this record on 2026-12-25, before any test. To be shown before this counts as working:

- One alert rule for each store reaches a phone, also **while Perses is stopped**. Measure the time on Android and on iPhone.
- A stranger, and the account of Alertmanager, cannot read a topic.
- The request to ntfy.sh holds no text of an alert.
- Perses shows metrics and logs through `vmauth`, and cannot change either.
- Perses cannot reach any address besides `vmauth`, also when a user tries on purpose.
- Dashboards from Git appear in Perses while `readonly` is on.
- **Sign-in (J44).** To try first: the edge gateway signs the analyst in, and an Envoy in front of Perses checks the token against a local file of keys. Perses' own sign-in then stays off, and everyone who passes sees the same dashboards. If different people must see different things, this is not enough, and the question comes back to the maintainer.

## Sources

Read on 2026-12-25, for Perses 0.55.2, vmalert 1.159.0, Alertmanager 0.35.1 and ntfy 2.39.0.

- Perses: [licence and CNCF level](https://github.com/perses/perses/blob/v0.55.2/README.md), [roadmap](https://github.com/perses/perses/blob/9b8f33093e4de183cec4fc9d1a037639c405b804/ROADMAP.md), [migration from Grafana, which leaves alerts out](https://github.com/perses/perses/blob/v0.55.2/docs/migration.md), [plug-ins of 0.55.2](https://github.com/perses/perses/blob/v0.55.2/scripts/plugin/plugin.yaml)
- Perses: [security](https://github.com/perses/perses/blob/v0.55.2/docs/security.md), [sign-in](https://github.com/perses/perses/blob/9b8f33093e4de183cec4fc9d1a037639c405b804/docs/concepts/authentication.md), [settings](https://github.com/perses/perses/blob/v0.55.2/docs/configuration/configuration.md), [files loaded at start](https://github.com/perses/perses/blob/v0.55.2/docs/configuration/provisioning.md), and [the code that passes queries on](https://github.com/perses/perses/blob/v0.55.2/internal/api/impl/proxy/proxy.go)
- [CNCF: Perses, and what the levels mean](https://www.cncf.io/projects/perses/)
- Perses with [VictoriaMetrics](https://docs.victoriametrics.com/victoriametrics/integrations/perses/) and [VictoriaLogs](https://docs.victoriametrics.com/victorialogs/integrations/perses/)
- [vmalert](https://docs.victoriametrics.com/victoriametrics/vmalert/), and [vmalert with VictoriaLogs](https://docs.victoriametrics.com/victorialogs/vmalert/)
- Alertmanager: [sending to a webhook](https://prometheus.io/docs/alerting/latest/configuration/#webhook_config) and [licence](https://github.com/prometheus/alertmanager/blob/main/LICENSE)
- ntfy: [licences](https://github.com/binwiederhier/ntfy/blob/v2.39.0/README.md#license), [template for Alertmanager](https://docs.ntfy.sh/publish/#pre-defined-templates), [access control](https://docs.ntfy.sh/config/#access-control), [iPhones and ntfy.sh](https://docs.ntfy.sh/config/#ios-instant-notifications), [Android](https://docs.ntfy.sh/subscribe/phone/#instant-delivery), and [what ntfy.sh says about sensitive messages](https://docs.ntfy.sh/privacy/)
- [Grafana: sign-in with a signed token](https://grafana.com/docs/grafana/latest/setup-grafana/configure-access/configure-authentication/jwt/)
- [Envoy: checking tokens](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/jwt_authn_filter)
