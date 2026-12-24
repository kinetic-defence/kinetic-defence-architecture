/*
 * C4 model of KINETIC: a target design. Nothing here is built.
 * Each container belongs to one layer group. "Undecided" marks a component
 * whose product is not chosen. Every view has a fixed key.
 */
workspace "KINETIC" "Open-source defence in depth in seven layers: Kernel, Identity, Network, Edge, Telemetry, Intent, Control." {

    !identifiers hierarchical

    configuration {
        scope softwaresystem
    }

    model {
        user = person "User" "Uses the protected applications."
        engineer = person "Engineer" "Proposes changes to policy and network intent."
        approver = person "Approver" "Reviews and approves changes. Not the person who proposed them."
        analyst = person "Security analyst" "Receives alerts and leads the response."

        workloads = softwareSystem "Protected workloads" "The applications and data that KINETIC protects." {
            tags "External"
        }
        devices = softwareSystem "Firewalls and network devices" "Enforce the zone rules that KINETIC deploys." {
            tags "External"
        }
        cloud = softwareSystem "Cloud platforms" "Networks, security groups and accounts that KINETIC provisions." {
            tags "External"
        }
        destinations = softwareSystem "External services" "Named destinations that workloads may reach." {
            tags "External"
        }

        kinetic = softwareSystem "KINETIC" "Verifies, limits, watches and governs access to the protected workloads." {
            !adrs adr
            properties {
                // The notes are in arc42/ and layers/. Their frontmatter does not suit !docs.
                "structurizr.inspection.model.softwaresystem.documentation" "ignore"
            }
            group "1. Edge" {
                gateway = container "Edge gateway" "Terminates TLS, filters requests and limits rates." "Envoy, Coraza"
                idp = container "Identity provider" "Signs users in with phishing-resistant methods." "Keycloak"
                access = container "Private access" "The only path to management interfaces." "NetBird"
                egress = container "Outbound proxy" "Allows named destinations only." "Product not chosen" {
                    tags "Undecided"
                }
                nac = container "Network access control" "Admits wired and wireless clients." "FreeRADIUS"
            }
            group "2. Identity" {
                spireServer = container "SPIRE server" "Holds registrations and issues workload identities." "SPIRE"
                spireAgent = container "SPIRE agent" "Proves node and workload, and delivers identities locally." "SPIRE"
                secrets = container "Secrets store" "Holds secrets that a workload identity cannot replace." "OpenBao"
            }
            group "3. Control" {
                proxy = container "Service proxy" "Mutual TLS and service allowlist beside each workload." "Envoy"
                opa = container "Policy engine" "Decides requests that depend on users or data." "Open Policy Agent"
            }
            group "4. Network" {
                cilium = container "Cluster network" "Default deny at L3/L4, and encryption between nodes." "Cilium, eBPF"
            }
            group "5. Kernel" {
                scanners = container "Build checks" "Find secrets and vulnerabilities, and sign images." "Gitleaks, Trivy, cosign"
                admission = container "Admission control" "Refuses unsigned images and unsafe settings." "Kyverno"
                tetragon = container "Runtime enforcement" "Watches and blocks processes, files and connections." "Tetragon, eBPF"
                hosts = container "Host image" "Immutable operating system of virtual machines and cluster nodes. Replaced, not changed." "Kairos"
            }
            group "6. Telemetry" {
                zeek = container "Network sensor" "Records metadata at zone boundaries." "Zeek"
                hubble = container "Flow observer" "Records flows between workloads." "Hubble"
                metrics = container "Metrics and dashboards" "Stores metrics, draws dashboards and raises alerts." "Prometheus, Grafana"
                siem = container "Event correlation" "Correlates logs and events from all layers." "Wazuh"
                chat = container "Alert delivery" "Brings alerts to people." "Mattermost"
                backup = container "Backup" "Keeps copies that production credentials cannot delete." "restic"
            }
            group "7. Intent" {
                nautobot = container "Network source of truth" "Owns sites, devices, prefixes and L4 firewall intent, and reports drift." "Nautobot, Firewall Models, Golden Config" {
                    tags "SourceOfTruth"
                }
                git = container "Policy source of truth" "Owns all policy and code that Nautobot does not." "Git" {
                    tags "SourceOfTruth"
                }
                pipeline = container "CI pipeline" "Renders, tests and deploys approved changes." "CI runners"
                batfish = container "Network validation" "Checks reachability and shadowed rules before deployment." "Batfish"
                ansible = container "Host and device deployment" "Applies configuration to devices, and to hosts without Kairos." "Ansible"
                tofu = container "Cloud deployment" "Applies cloud networks, security groups and virtual machines." "OpenTofu"
                gitops = container "Cluster deployment" "Applies cluster policy from Git." "GitOps controller, product not chosen" {
                    tags "Undecided"
                }
            }

            // Request path
            gateway -> idp "Validates sign-ins with" "OIDC"
            gateway -> proxy "Forwards accepted requests to" "HTTPS, mTLS"
            proxy -> spireAgent "Gets certificates from" "SDS, Unix socket"
            spireAgent -> spireServer "Attests to and gets identities from" "gRPC"
            proxy -> opa "Asks for a decision from" "gRPC, ext_authz"
            tetragon -> workloads "Watches and blocks processes in" "eBPF"
            cilium -> workloads "Limits connections of" "eBPF"
            admission -> workloads "Admits or refuses" "Admission webhook"
            proxy -> workloads "Passes allowed requests to" "HTTP, local"
            hosts -> workloads "Runs" "Linux"
            egress -> destinations "Forwards allowed traffic to" "HTTPS"
            nac -> devices "Admits clients on" "RADIUS"

            // Policy path
            access -> nautobot "Gives administrators access to" "WireGuard"
            access -> idp "Verifies administrators with" "OIDC"
            nautobot -> pipeline "Starts, when intent changes" "Webhook, HTTPS"
            git -> pipeline "Starts, on a merge request" "Webhook, HTTPS"
            pipeline -> nautobot "Reads approved intent from" "REST or GraphQL"
            pipeline -> scanners "Runs" "CLI"
            pipeline -> batfish "Tests rendered configuration with" "API"
            pipeline -> secrets "Gets short-lived credentials from" "HTTPS"
            nautobot -> secrets "Reads device credentials at run time from" "HTTPS"
            pipeline -> spireServer "Applies registrations to" "gRPC"
            pipeline -> ansible "Runs" "CLI"
            pipeline -> tofu "Runs" "CLI"
            pipeline -> hosts "Builds and signs" "OCI image"
            tofu -> hosts "Creates virtual machines from" "Cloud or hypervisor API"
            gitops -> hosts "Upgrades cluster nodes to" "Kubernetes API"
            ansible -> devices "Configures" "SSH, NETCONF"
            nautobot -> devices "Compares intended with actual configuration of" "SSH, NETCONF"
            tofu -> cloud "Provisions" "Cloud APIs"
            gitops -> git "Reads policy from" "HTTPS"
            gitops -> cilium "Applies network policy to" "Kubernetes API"
            gitops -> tetragon "Applies runtime policy to" "Kubernetes API"
            gitops -> admission "Applies admission policy to" "Kubernetes API"
            gitops -> gateway "Applies WAF rules to" "Kubernetes API"
            gitops -> opa "Applies request policy to" "Kubernetes API"

            // Telemetry
            hubble -> cilium "Reads flows from" "gRPC"
            hubble -> siem "Sends flows to" "JSON"
            zeek -> siem "Sends metadata to" "JSON"
            tetragon -> siem "Sends events to" "JSON"
            gateway -> siem "Sends WAF events to" "JSON"
            idp -> siem "Sends sign-in events to" "JSON"
            opa -> siem "Sends decisions to" "JSON"
            metrics -> tetragon "Collects metrics from" "HTTP"
            metrics -> cilium "Collects metrics from" "HTTP"
            metrics -> chat "Sends alerts to" "Webhook, HTTPS"
            siem -> chat "Sends alerts to" "Webhook, HTTPS"
            backup -> nautobot "Backs up" "Database dump"
            backup -> secrets "Backs up" "Snapshot"
            backup -> git "Backs up" "Repository copy"
        }

        user -> kinetic.gateway "Uses applications through" "HTTPS"
        engineer -> kinetic.access "Connects through" "WireGuard"
        engineer -> kinetic.nautobot "Changes network intent in" "HTTPS"
        engineer -> kinetic.git "Changes policy in" "Git, HTTPS"
        approver -> kinetic.pipeline "Approves deployments in" "HTTPS"
        kinetic.chat -> analyst "Notifies" "HTTPS"
        workloads -> kinetic.egress "Reach named destinations through" "HTTPS"
        kinetic.zeek -> devices "Receives mirrored traffic from" "Port mirror"
    }

    views {
        systemContext kinetic "Context" "KINETIC, its people and the systems around it." {
            include *
            autoLayout tb
        }
        container kinetic "Containers" "Every component, grouped by layer." {
            include *
            autoLayout lr
        }
        container kinetic "RequestPath" "The components that a request meets." {
            include user kinetic.gateway kinetic.idp kinetic.proxy kinetic.spireAgent kinetic.spireServer kinetic.opa kinetic.cilium kinetic.tetragon kinetic.admission workloads kinetic.egress destinations
            autoLayout lr
        }
        container kinetic "PolicyPath" "How policy changes reach enforcement." {
            include engineer approver kinetic.access kinetic.nautobot kinetic.git kinetic.pipeline kinetic.scanners kinetic.batfish kinetic.secrets kinetic.ansible kinetic.tofu kinetic.gitops kinetic.hosts devices cloud kinetic.cilium kinetic.tetragon kinetic.admission kinetic.gateway kinetic.opa
            autoLayout lr
        }
        dynamic kinetic "Request" "One user request, from the edge to the application." {
            user -> kinetic.gateway "Sends a request"
            kinetic.gateway -> kinetic.idp "Validates the sign-in"
            kinetic.gateway -> kinetic.proxy "Forwards it over mutual TLS"
            kinetic.proxy -> kinetic.opa "Asks whether the user may do this"
            kinetic.proxy -> workloads "Passes the allowed request"
            autoLayout lr
        }
        dynamic kinetic "PolicyChange" "One firewall change, from intent to device." {
            engineer -> kinetic.nautobot "Changes a firewall rule"
            kinetic.nautobot -> kinetic.pipeline "Starts the pipeline"
            kinetic.pipeline -> kinetic.nautobot "Exports a fixed version of the intent"
            kinetic.pipeline -> kinetic.batfish "Tests the rendered configuration"
            approver -> kinetic.pipeline "Approves that version"
            kinetic.pipeline -> kinetic.ansible "Deploys that version"
            kinetic.ansible -> devices "Configures the firewall"
            kinetic.nautobot -> devices "Checks for drift"
            autoLayout lr
        }
        styles {
            element "Element" {
                color #ffffff
            }
            element "Person" {
                shape person
                background #1f3a5f
            }
            element "Software System" {
                background #2f5d8a
            }
            element "Container" {
                background #3d7ab5
            }
            element "SourceOfTruth" {
                background #1f3a5f
                shape cylinder
            }
            element "External" {
                background #6b7280
            }
            element "Undecided" {
                background #8a94a3
                border dashed
            }
        }
    }
}
