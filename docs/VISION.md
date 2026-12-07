# Vision

Proxmox VE should become an infrastructure space Ono can inspect and traverse, not a command namespace. An operator can start at a datacenter, navigate to a guest, learn what physical node, storage and bridge it depends on, and eventually reach an independently authenticated guest OS. The same typed queries and evidence discipline apply to Kubernetes, Linux and other systems.

## Users and jobs

| User | Job | Success |
|---|---|---|
| Homelab operator | Inspect two independent installations | Explicit scopes, no accidental cross-site access |
| Infrastructure admin | Investigate affected guests before host maintenance | Evidence-backed topology and visible blind spots |
| Platform engineer | Correlate Kubernetes nodes with underlying VMs | Verified identity links, not IP guesses |
| Automation author | Compose inventory and bounded changes | Stable typed fields, machine-readable coverage and outcomes |
| AI-assisted operator | Ask questions and plan changes | No raw credentials, no ambient mutation authority |

## Principles

Keep PVE-native semantics inspectable. Model management-plane and guest-plane separately. Preserve uncertainty, partial results and acquisition time. Never present an inventory as complete merely because HTTP returned 200. Use the same language, rendering, policy and package lifecycle as core. No provider-specific syntax, TUI or permanent inventory service. Provide an independently releasable Rust plugin.

## Explicit non-goals

No full API parity, monitoring database, Proxmox replacement, IaC controller, backup engine, hypervisor scheduler, network orchestrator, guest agent replacement, arbitrary shell or API passthrough. Proxmox Backup Server and Datacenter Manager are separate systems, not implicit extensions of PVE access. Cross-provider integrations must remain optional and based on generic contracts.

## v1.0 outcome

A documented, independently installable production-grade provider for declared PVE versions and resource families: read, navigate, observe time, operate selected resources safely, and export evidence for cross-system links. Every advertised capability has an acceptance witness. Unsupported paths are named, not hidden. This is a target, not a current claim.
