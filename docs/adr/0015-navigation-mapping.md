# ADR-0015: Containment, dependencies and navigation on core contracts (Q-09, Q-10)

Date: 2026-12-07
Status: Accepted as design; bound to the registry at v0.2 Phase A

## Decision

- **Containment** uses the target `parent` field (`contributions.v1.yaml`) with the required relation shape `<child-schema>-><parent-schema>`, contributed under `relation.write` scoped to the package's own shapes. `up` follows it. Chains: `pve-vm`/`pve-container` → `pve-node` → `pve-cluster`; `pve-storage`, `pve-network` → `pve-node`; `pve-volume` → `pve-storage` (view on the guest's node).
- **Dependencies** are separate relation shapes: guest → node (`runs-on`, placement), guest → volume (`attached-volume`), volume → storage view (`volume-on-storage`), guest → network (`attached-network`). They are never `parent`.
- **Semantic roles:** `pve-vm`, `pve-container` → `workload`; `pve-node` → `compute-node`; `pve-storage` → `storage`.
- **Scope dimensions:** schemas declare `scope: [instance, node]` where applicable so places nest as `plugin:instance=<id>/node=<name>`.
- **Navigation verbs are core's:** `enter`, `leave`, `up`, `back`, `trail`, `look`, `map`, `near`, `follow`, `inspect`. There is no `history` verb; the bundle's "history" means `back` (one step) and `trail` (the visited path). No plugin verb.
- v0.1 declares targets **without** `parent` (no relation publication, no `relation.write`); v0.2 adds them.

## Consequences

The bundle's `pve.contains-node` disappears (containment is structural); `pve.storage-visible-on` and `pve.network-configured-on` become `parent` links of node-scoped views. Identity limits of ADR-0011 constrain re-entry.

## Verification

S-G01, S-G03. IDs S01, S03.
