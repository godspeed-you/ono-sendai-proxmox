# Resource and relation catalog

Normative semantic model for v0.1/v0.2, backend-independent (ADR-0006). Public target names are adopted (ADR-0014); exact registered schema identifiers and option types MUST be bound to the pinned SDK before freeze. Use host quantities, timestamps, optional/unknown semantics, references and coverage; do not replace them with display strings.

## Common fields (ADR-0011, ADR-0012, ADR-0020)

The normative v0.1.0 field list, types and units are in the [v0.1.0 SPEC Appendix A](specs/v0.1.0-foundation/SPEC.md#appendix-a--schemas-v010); this section gives the semantics. In v0.1.0 no schema declares host identity fields (ADR-0020); `instance`, `native_kind` and `locator` are ordinary inspectable fields.

Identical for every backend: the same API answer yields the same record whether it came from `https-api` or `local-pvesh` (spike test `both_framings_normalize_identically`); only `backend` and `source_route` differ.

| Field | Semantic type | Rule |
|---|---|---|
| instance | string | stable enrollment ID; alias separate; part of identity |
| native_kind | enum | `qemu`, `lxc`, `node`, `storage`, `cluster`, … ; part of identity |
| locator | string / structured | scoped native locator (`qemu/100`, `node/pve1`, `storage/pve1/local`); part of identity; **not** lifetime proof |
| name | optional string | presentation only; untrusted text |
| backend | enum | `https-api`, `local-pvesh`, `remote-pvesh` |
| source_route | string | API route template, e.g. `GET /cluster/resources` |
| observed_at | UTC timestamp | local acquisition (`clock.read`), not remote event |
| coverage | enum | `visible-to-credential`, `partial`, `unknown`; never `complete` in v0.1/v0.2 |
| identity_assurance | enum | `locator-only` (v0.1/v0.2); `verified-incarnation` only with per-family evidence |
| diagnostics | optional list<string> | sanitized, bounded; no raw remote text beyond allowlisted fields |

The host adds its own provenance stamp (package id); the plugin cannot and does not set host provenance.

## First release targets

| Target | Native locator | Required semantic fields if available | Optional fields |
|---|---|---|---|
| `pve-cluster` | enrollment + remote cluster identity evidence | alias, standalone/clustered/unknown, API version | cluster name, quorum, node count visible |
| `pve-node` | instance + node name | node, status | CPU usage ratio, CPU count, memory used/total bytes, uptime seconds |
| `pve-vm` | instance + qemu + VMID | vmid integer, node, status | name, template bool, cores/configured vCPUs where distinguishable, maxcpu, memory used/limit, disk used/limit with native semantics, uptime, tags |
| `pve-container` | instance + lxc + VMID | vmid integer, node, status | same fields where present and semantically equivalent |
| `pve-storage` | instance + node + storage ID | storage ID, node, status | type, shared flag, capacity/used/available bytes, content types |

Storage views come from `/cluster/resources` rows of type `storage`; the datacenter storage *configuration* route `/storage` is not read in v0.1 (it carries server addresses, paths and user names, P-08). Row types outside the declared families (PVE 8: `pool`, `sdn`, `openvz`; PVE 9 adds `network`, P-05) are counted in diagnostics, never failing the answer. Storage is a node-visible view even when backend is shared. Never sum shared views as independent capacity. `shared=true` alone is not proof of backend identity. Templates are not ordinary running guests; keep explicit flag. CPU ratio is normalized only from documented API fraction; validate range, do not infer CPU count from utilization. Disk metrics differ by backend/guest type: preserve source and semantics, never imply guest filesystem free space. Missing fields are unknown, not zero. VMID integer has checked conversion; no coercion of arbitrary string or float. Preserve explicit zero and false.

## v0.2 additions

| Target | Locator | Fields |
|---|---|---|
| `pve-network` | instance + node + interface name | interface name, kind, active status if known; safe bridge membership/config fields |
| `pve-volume` | instance + node/storage view + native volume ID | native volume ID, storage reference, configured guest attachment slot; size if API supports it |

`pve-volume` v0.2 means a **configured volume reference** resolved from guest config, not an exhaustive datastore inventory or physical disk. Distinguish attached data disk/rootfs, unused disk, CD-ROM/cloud-init and LXC bind/device mount. Unused, none, physical host paths and bind mounts do not produce active storage-volume edges. Do not expose host paths from mounts. Safe source fields may include slot, sanitized storage ID and volume reference, not full config. Parse documented PVE config property grammar using explicit adapters; ambiguous strings produce unknown. If a target is hidden by ACL, emit unresolved edge evidence only if host supports it; never synthesize an existing resource.

## Relations (v0.2, ADR-0015)

Containment is structural (target `parent`, navigated with `up`); dependencies are relation shapes declared in the manifest as `<schema>-><schema>` under the package namespace. The bundle's semantic labels remain as documentation names.

| Label | Shape (schema ids abbreviated `…` = `io.github.godspeed-you.proxmox`) | Kind | Evidence and constraints |
|---|---|---|---|
| contains-node | `….node/1->….cluster/1` | containment (`parent`) | scoped inventory node row |
| runs-on | `….vm/1->….node/1`, `….container/1->….node/1` | containment (`parent`) and placement | inventory guest placement; assigned node, not necessarily running |
| storage-visible-on | `….storage/1->….node/1` | containment (`parent`) | node/storage inventory; visibility, not physical attachment |
| network-configured-on | `….network/1->….node/1` | containment (`parent`) | node network config; not live reachability |
| attached-volume | `….vm/1->….volume/1`, `….container/1->….volume/1` | dependency | parsed active configured slot |
| volume-on-storage | `….volume/1->….storage/1` | containment (`parent`) | parsed storage ID resolved on the guest's placement node |
| attached-network | `….vm/1->….network/1`, `….container/1->….network/1` | dependency | `netN` bridge property + exact node-scoped bridge resolution |

Every edge record carries `evidence_class`, `source_fields`, `observed_at`, `coverage`, `continuity` (ADR-0012).

Reverse traversal uses the same edge/evidence; no contradictory duplicate edges. `pve.runs-on` name means placement; never infer power state from it. On migration, old placement and node-local edges are stale; recompute from consistent observations. If inventory/config node or locator disagree, re-read once within budget or expose conflict. No pool membership, HA, snapshot, backup, physical NIC path or cross-OS identity edge in v0.2. Later families: `pve-task`, `pve-snapshot`, `pve-backup`, `pve-pool`, `pve-ha`, `pve-firewall` need dedicated schemas and evidence specs. PBS remains separate.
