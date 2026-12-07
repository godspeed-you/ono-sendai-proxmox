# Resource and relation catalog

Normative semantic model for v0.1/v0.2. Public target names are proposed stable names; exact registered schema identifiers and option types MUST be bound to the pinned SDK before freeze. Use host quantities, timestamps, optional/unknown semantics, references and coverage; do not replace them with display strings.

## Common fields

| Field | Semantic type | Rule |
|---|---|---|
| instance | instance reference | stable enrollment ID; alias separate |
| native_id | string/integer or structured locator | inspectable, scoped; not immutable lifetime proof |
| name | optional string | presentation only |
| observed_at | UTC timestamp | acquisition, not remote event |
| freshness, coverage | host metadata | distinguish visible/partial/stale/unknown |
| provenance | host evidence | endpoint template + field path + acquisition |
| identity assurance | host-compatible metadata | verified incarnation or locator-only/unverified |

## First release targets

| Target | Native locator | Required semantic fields if available | Optional fields |
|---|---|---|---|
| `pve-cluster` | enrollment + remote cluster identity evidence | alias, standalone/clustered/unknown, API version | cluster name, quorum, node count visible |
| `pve-node` | instance + node name | node, status | CPU usage ratio, CPU count, memory used/total bytes, uptime seconds |
| `pve-vm` | instance + qemu + VMID | vmid integer, node, status | name, template bool, cores/configured vCPUs where distinguishable, maxcpu, memory used/limit, disk used/limit with native semantics, uptime, tags |
| `pve-container` | instance + lxc + VMID | vmid integer, node, status | same fields where present and semantically equivalent |
| `pve-storage` | instance + node + storage ID | storage ID, node, status | type, shared flag, capacity/used/available bytes, content types |

Storage is a node-visible view even when backend is shared. Never sum shared views as independent capacity. `shared=true` alone is not proof of backend identity. Templates are not ordinary running guests; keep explicit flag. CPU ratio is normalized only from documented API fraction; validate range, do not infer CPU count from utilization. Disk metrics differ by backend/guest type: preserve source and semantics, never imply guest filesystem free space. Missing fields are unknown, not zero. VMID integer has checked conversion; no coercion of arbitrary string or float. Preserve explicit zero and false.

## v0.2 additions

| Target | Locator | Fields |
|---|---|---|
| `pve-network` | instance + node + interface name | interface name, kind, active status if known; safe bridge membership/config fields |
| `pve-volume` | instance + node/storage view + native volume ID | native volume ID, storage reference, configured guest attachment slot; size if API supports it |

`pve-volume` v0.2 means a **configured volume reference** resolved from guest config, not an exhaustive datastore inventory or physical disk. Distinguish attached data disk/rootfs, unused disk, CD-ROM/cloud-init and LXC bind/device mount. Unused, none, physical host paths and bind mounts do not produce active storage-volume edges. Do not expose host paths from mounts. Safe source fields may include slot, sanitized storage ID and volume reference, not full config. Parse documented PVE config property grammar using explicit adapters; ambiguous strings produce unknown. If a target is hidden by ACL, emit unresolved edge evidence only if host supports it; never synthesize an existing resource.

## Relations (v0.2)

| Semantic ID (bind to host registry) | From → to | Evidence and constraints |
|---|---|---|
| `pve.contains-node` | instance → node | scoped inventory node row |
| `pve.runs-on` | VM/CT → node | same scoped inventory guest placement; means assigned host, not necessarily running |
| `pve.storage-visible-on` | storage view → node | node/storage inventory; visibility not physical attachment |
| `pve.network-configured-on` | interface → node | node network config; not live reachability |
| `pve.attached-volume` | VM/CT → volume ref | parsed active configured slot |
| `pve.volume-on-storage` | volume ref → storage view | parsed storage ID resolved on guest placement node |
| `pve.attached-network` | VM/CT → interface | netN bridge property + exact node-scoped bridge resolution |

Reverse traversal uses the same edge/evidence; no contradictory duplicate edges. `pve.runs-on` name means placement; never infer power state from it. On migration, old placement and node-local edges are stale; recompute from consistent observations. If inventory/config node or locator disagree, re-read once within budget or expose conflict. No pool membership, HA, snapshot, backup, physical NIC path or cross-OS identity edge in v0.2. Later families: `pve-task`, `pve-snapshot`, `pve-backup`, `pve-pool`, `pve-ha`, `pve-firewall` need dedicated schemas and evidence specs. PBS remains separate.
