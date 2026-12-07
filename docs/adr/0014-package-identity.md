# ADR-0014: Package identity and naming (Q-08)

Date: 2026-12-07
Status: Accepted

## Decision

Validated against `manifest.v1.yaml` §31.5 rules and ADR-0601:

| Item | Value | Rule |
|---|---|---|
| Canonical id | `io.github.godspeed-you.proxmox` | Reverse-DNS, publisher-owned, not `ono.*` |
| Short name (`package.name`) | `proxmox` | Display name; authority never resolves from it; ambiguity is `plugin.reference_ambiguous` |
| Publisher | `io.github.godspeed-you` | Same as the Kubernetes reference |
| Command ids | `io.github.godspeed-you.proxmox.command.<kebab>` | `id.contributions-namespaced` |
| Schema ids | `io.github.godspeed-you.proxmox.<kebab>/<major>` (e.g. `…proxmox.vm/1`) | same |
| Target names | `pve-cluster`, `pve-node`, `pve-vm`, `pve-container`, `pve-storage` (v0.1); `pve-network`, `pve-volume` (v0.2) | Prefixed like `k8s-*`; no core target collides |
| Relation names | Declared as schema shapes `<schema>-><schema>` in the manifest; the bundle's `pve.*` semantic names become documentation labels only (ADR-0015) | Relation ids must be namespaced |
| Crates | `ono-provider-proxmox` (pure domain), `ono-proxmox-plugin` (component) | Reference pattern |

## Verification

F-G01 manifest validation and registry listing. IDs F01, F06.
