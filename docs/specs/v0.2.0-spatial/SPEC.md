# v0.2.0 — Spatial integration

Status: proposed detailed spec. Open reconciliation items that must be resolved before freeze: [bootstrap reconciliation](../../reviews/2026-12-07-bootstrap-reconciliation.md) §6. Prerequisite: accepted v0.1.0 candidate/release and review of actual SDK and PVE behavior. Freeze independently after reconciliation. Normative requirements S01–S12; all v0.1 behavior remains supported. Target maturity: relationships/navigation for explicitly covered families, not live or mutation. Strictly read-only.

## S01 — Host spatial binding

Register PVE places and relations using actual KUANG/11 host registry. Implement enter/leave/history, `near`, `follow`, inspect and context projection where generic contract supports them. No PVE-specific navigation parser, private graph UI, fake location prompt or core domain patch. Host shows provider instance and relevant node/guest scope. A guest place must support its relationships and safe inspection; no guest shell. Any missing required host capability is a generic upstream blocker with minimal reproducer; no mock-only substitute.

## S02 — Discovery extension

Add `pve-network` and `pve-volume` per RESOURCE_MODEL. Read guest config only for explicitly selected guest/needed relationship, network for explicitly selected node, reuse inventory in request. Extend route allowlist only with these version-verified GET routes:

| Route relative to `/api2/json` | Purpose | Candidate ACL (verify) |
|---|---|---|
| `/nodes/{node}/qemu/{vmid}/config` | VM safe attachment fields | VM.Audit on guest scope |
| `/nodes/{node}/lxc/{vmid}/config` | CT safe attachment fields | VM.Audit on guest scope |
| `/nodes/{node}/network` | node interface/bridge inventory | Sys.Audit or version-specific requirement |

No node shell, guest agent, console, raw config, `/storage/.../content` exhaustive inventory or automatic all-guest detail sweep. Validate node and VMID from resolved native locator; stale placement checked against inventory. Refuse paths outside approved instance. Read safe fields only: documented active config slot keys and bridge properties, safe normalized identity/status; omit arbitrary args, user data, passwords, cloud-init and hook content. v0.2 config reflects API-returned configuration, not guaranteed effective running config; pending vs active distinguished only when verified supported by API. If semantics ambiguous mark uncertainty.

## S03 — Relation registry

Implement all seven relations in RESOURCE_MODEL with namespaced IDs, source/target schemas, direction and documented semantics; bind exact names to host registry. Relation publication must be scoped by instance and actual authorized shape. Provide typed evidence via host and `pve-relation` target only if needed by host contract; do not duplicate graph. `near` shows adjacent edges and their status; `follow` resolves chosen relation/target unambiguously. Reverse direction uses same source evidence. Avoid duplicate relations; deterministic output on explicit ordering. Containment vs dependency distinct.

## S04 — Identity and place lifecycle

Honor master identity rules. Guest migration/rename does not change native locator; do not claim lifetime continuity without evidence. Preserve current place only when host can represent adequate assurance; otherwise explicit stale/unverified refusal and reselection. A disappeared guest retires reference only with confirmed absence under sufficient coverage; a later same-VMID guest cannot be entered through old handle. Gap, lost auth, restart or conflicting observation invalidates continuity; no automatic rebind. Test repeated polling can miss instant replacement, so locator-only evidence cannot certify incarnation. Node, bridge and storage aliases scoped by placement and instance. Never fabricate host identity from MAC/IP/SMBIOS. If host cannot prevent unsafe re-resolution, block relevant gate.

## S05 — Coverage and edge uncertainty

Every relation includes instance, source field(s), endpoint template, observation time, origin class and coverage. Distinguish upstream assertions from deterministic parsing; neither is host attestation. If config not accessible, no attachment absence claim. Unresolved target stays an unresolved reference only where host supports it; no placeholder node presented as existing. Stale or conflicting edges cannot be advertised current. Restricted visibility, 404, partial, missing bridge, malformed slot and stale cache surfaced through host. No inferred causal/topology edges without evidence.

## S06 — Storage dependency parsing

Parse documented QEMU disk slot families and LXC rootfs/mpN using version-tested grammar; checked storage ID and native volume ID, no arbitrary path access. Distinguish active configured data disk/rootfs, unused disk, CD-ROM/cloud-init, none, physical host path and LXC bind/device mount. Only resolved active supported data volumes produce attached-volume/volume-on-storage edges. Bind/device paths not exposed; unknown type or grammar yields incomplete coverage. Storage view scoped to node, not deduplicated globally by name or `shared` flag. No claims of physical placement, replicated data, backup coverage or free guest filesystem bytes.

## S07 — Network dependency parsing

Parse documented QEMU netN and LXC netN structured grammar; identify configured bridge name where present, resolve only on guest's observed node. No implicit match across nodes, no network reachability or physical NIC dependency claim. MAC/IP may be sensitive; do not expose unless separately justified and allowed in future spec. VLAN/SDN details outside scope unless represented as safe explicitly verified native metadata. Missing or unsupported bridge/malformed config yields unknown/unresolved, not an invented network. A configured edge does not prove a running interface or current connectivity.

## S08 — Migration consistency

When guest placement differs across inventory/config observations, re-read inventory once within budget, then recompute or return partial/conflict; no endless retry. Never combine config from old node with target on new node as current. On migration, stale old placement/network/storage view edges no longer current, new observations carry timestamps. In live lab migrate externally under admin authorization; plugin remains GET-only. If same storage ID on different nodes, graph targets correct view after migration. No cross-instance migration.

## S09 — Graph scope, traversal and bounds

No unbounded recursive scan. Use host depth/limit/cancel controls where available; provider resolver bounds fanout to requested scope and deduplicates reads, never implicitly reads another instance. Respect TESTING budgets. `near` and reverse walk may require targeted or visible inventory; when full reverse coverage would need many guest configs, require explicit scoped query and return partial or unsupported, do not claim complete reverse graph. Detect cycles, return bounded diagnostics. No persistent background graph; use request-scoped snapshot plus explicit refresh. Session invalidation on auth/grant/config change clears visibility.

## S10 — User-facing scenarios

After v0.1 typed list, demonstrate actual host navigation from instance to node to guest and guest to node/volume/storage/bridge; inspect edge evidence; return through host history. Intended examples (syntax must be reconciled, no new grammar):

```text
get pve-vm --instance lab | where vmid == 101 | enter
near
follow <registered relation or selected target>
```

Demonstrate restricted ACL where storage edge unresolved, stopped guest placement with no power-state claim, migration, stale place and explicit reselection. Document reverse walk cost and limits. No implication of console or SSH access. Reference generated from package where supported.

## S11 — Permissions and regression

Add only necessary narrowly scoped relationship capability to read-only profile; grant expansion must be explicit, upgrade must not activate additional authority automatically. Check denied relation publication and config access distinctly. No mutation or new secret channels. All F gates rerun against v0.2, allowing expanded GET list only for S02 and explicit graph queries. Package and real host upgrade/remove, old handles not silently re-bound. Audit/security/scale regression and failure isolation mandatory.

## S12 — Review and handover

All S gates PASS plus F regression before readiness. Report actual resource-family maturity, graph coverage limits, cost, identity assurance and core gap evidence. Review proposed v0.3–1.0 scope and plugin guideline feedback; document proposed generic improvements but do not implement later releases. Owner approves next spec freeze and publication independently.
