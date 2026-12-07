# Ono-Sendai Proxmox — Plugin Specification

Cross-release plugin specification following the KUANG/11 Specification Template of Guidelines 0.2.0. It is the stable plugin-level design. The per-release specifications ([v0.1.0](v0.1.0-foundation/SPEC.md), [v0.2.0](v0.2.0-spatial/SPEC.md)) carry the normative requirement IDs and acceptance gates. Where this document and a release spec differ, the release spec governs its release and this document is corrected.

| Metadata | Value |
|---|---|
| Package ID / repository | `io.github.godspeed-you.proxmox` / https://github.com/godspeed-you/ono-sendai-proxmox |
| Specification version / status | 0.2.0-draft / Draft — reconciled 2026-12-07, not frozen |
| Owner / reviewers | Repository owner / not yet reviewed |
| Target plugin releases | v0.1.0 (discovery), v0.2.0 (spatial); later releases are planning hypotheses ([ROADMAP](../ROADMAP.md)) |
| Guidelines revision | 0.2.0, Ono-Sendai commit `b4e0f2f9769ee3a38201caa35243203f052c35ae` |
| Core minimum / tested versions | `v0.8.0` (`f31bd7a9`) / feasibility only: ono 0.8.0 release binary, 2026-12-07 spikes — no release test yet |
| Core contract baseline | tag `v0.8.0`; `kuang-host/11.3`; `kuang-package/2`; SDK crates by git rev; ADR-0013 |
| Conformance profiles | PVD (all releases); EXE, ANA, VIS, AUT, AIM not applicable in v0.1/v0.2 (§3) |
| Isolation tier / execution tier / platforms | T2 `wasm-component` / `wasm` (ADR-0009); `wasm32-wasip2` artifact; host platforms claimed only when tested |

## 1. Product intent (PSG-001)

Operators of Proxmox VE work across the web UI, `pvesh`, `qm`/`pct` and ad-hoc scripts. Each returns text or JSON that is hard to compose with other systems, to filter consistently across clusters, or to relate to Kubernetes and Linux hosts. Ordinary external execution (`exec:pvesh get /cluster/resources --output-format json | from json`) already works but gives untyped records, no identity, no coverage semantics, no scoping across instances and needs root on a node. This plugin makes PVE resources typed Ono values with scoped identity, coverage and provenance, and from v0.2 places and relations navigable with core verbs.

Representative workflows (proposed syntax; verified at the release gates):
1. Inventory across two homelab clusters: `get pve-vm --instance home | where status == "running" | select vmid name node` and the same for `--instance lab`, with explicit scope and no cross-talk.
2. Pre-maintenance check (v0.2): enter a node, `near` to see guests placed on it, follow each guest to its storage, with visible blind spots where ACLs hide storage.
3. Automation: `get pve-container --instance lab | to json` in a script, with typed fields and a `coverage` value the script can test.

Limitations: read-only; observation identity; filtered visibility is never complete.

## 2. Scope and non-goals (PSG-002)

| Feature/workflow | Release | State | Rationale / prerequisite |
|---|---|---|---|
| Typed inventory of cluster, node, VM, CT, storage views | v0.1 | in scope | ADR-0006, F01–F16 |
| `https-api` backend | v0.1 | in scope if owner selects (recommended) | ADR-0016, D-11 |
| `local-pvesh` backend | — | deferred | core C-01, C-02 |
| `remote-pvesh` backend | — | deferred | core C-03 |
| Places, containment, dependencies, volume and bridge references | v0.2 | in scope; S04 blocked | core C-08 |
| Live status / task feed | v0.3 | deferred | roadmap review |
| Lifecycle operations | v0.4 | deferred | EXE profile, canonical action contract |
| Migration, snapshots, backups | v0.5 | deferred | — |
| Cross-system identity links | v0.6 | deferred | generic core contracts |
| Full API parity, generic API passthrough, guest shell/console/agent, monitoring history, IaC, PBS, PDM | — | excluded | VISION non-goals |

Upstream versions: PVE 8 (8.4 line) and PVE 9 (9.x line), exact patches D-03. A release is complete for its declared families at its declared maturity without upstream parity.

## 3. Classification and contracts (PSG-004, PSG-005)

**Profiles.** PVD applies (external resources, state, topology). EXE does not apply in v0.1/v0.2: no mutation, no `process.exec` in the recommended backend (the deferred `local-pvesh` backend would trigger EXE because it uses `process.exec`). ANA: no derived findings beyond PVD-governed relations. VIS: no views or lenses; presentation hints reviewed under PSG-054. AUT: no workflows or triggers. AIM: no model adapter or assistant contribution.

**Tier.** T2 `wasm-component`: the default for third-party code and validated for both transports (ADR-0009). No T1 artifact.

| Contribution | Profile | Core contract @ `v0.8.0` | Availability at baseline | Release / fallback |
|---|---|---|---|---|
| Targets `pve-*` | PVD | `contributions.v1.yaml` TargetRegistry | declared at handshake in the spike; "answerable, not spellable" without on-disk `contributions.targets` | v0.1 |
| Schemas `….proxmox.<kind>/1` | PVD | SchemaRegistry | verified (spike schema) | v0.1 |
| Commands (provider for `get`, options `--instance`, `--vmid`, `--node`, `--storage`) | PVD | CommandRegistry, ProviderRegistry | commands with declared options verified (spike, invoked as `<name>:<command>`); `get <target>` spelling needs on-disk contribution files and was not exercised | v0.1 |
| Containment `parent`, relation shapes | PVD | `contributions.v1.yaml` target `parent`, `relations`; `relation.write` | contract verified; not spiked | v0.2 |
| Roles, scope dimensions | PVD | target `roles`, schema `scope` | contract verified | v0.2 |
| Brokered TCP | PVD | `network.connect` (`capabilities.v1.yaml`, `protocol.v1.yaml`) | verified (Spike B); C-07 caveat | v0.1 [https-api] |
| Token and CA files | PVD | `filesystem.read` | verified (Spike B) | v0.1 [https-api] |
| Local acquisition time | PVD | `clock.read` | contract verified | v0.1 |
| External program | (EXE) | `process.exec` | verified with mock (Spike A); C-01, C-02 missing | deferred |
| Remote component | PVD | manifest `remote`, `remote.read` | **missing** (C-03) | deferred |
| Credential handle | PVD | `secret.use` / `secrets.request` | **missing** (C-04) | replaced by ADR-0007 |
| Host TLS / HTTP | PVD | `network.connect tls`, `network.request` | **missing** (C-05) | replaced by ADR-0008 |
| Observation identity tier for contributed places | PVD | `spatial.yaml` `contributed_types.identity_tier` | **missing** (fixed `lifetime`, C-08) | v0.2 blocked |

## 4. Architecture and ownership (PSG-003)

See [ARCHITECTURE](../ARCHITECTURE.md). Core owns language, pipeline, registries, presentation, permission flow, broker, lifecycle, places and relation storage. The plugin owns PVE route table, transport backends, normalization, identity, coverage and relation derivation. Credentials are the operator's files; the plugin reads them under scope and keeps no store. No persistent state. Rejected alternatives: a `pvesh`/API passthrough (PSG-010), a native T1 package (ADR-0009), core integration (ADR-0001), backend fallback (ADR-0006). Dependencies: core SDK crates (git rev), rustls + ring, serde_json; build-time wasi-sdk.

## 5. Domain and object model (PSG-011, 012, 015, 016, 024)

| Object/type | Identity and scope | Fields/schema | Source/provenance | Evolution |
|---|---|---|---|---|
| `pve-cluster` | `(instance, cluster, enrollment)` | RESOURCE_MODEL | `/cluster/status`, `/version` | `/1`; additive fields only within a major |
| `pve-node` | `(instance, node, <name>)` | RESOURCE_MODEL | `/cluster/resources` (`/nodes` fallback) | same |
| `pve-vm` | `(instance, qemu, <vmid>)` | RESOURCE_MODEL | `/cluster/resources` | same |
| `pve-container` | `(instance, lxc, <vmid>)` | RESOURCE_MODEL | `/cluster/resources` | same |
| `pve-storage` | `(instance, storage, <node>/<storage>)` | RESOURCE_MODEL | `/cluster/resources` | same |
| `pve-network`, `pve-volume` (v0.2) | node-/storage-scoped locators | RESOURCE_MODEL | guest/node config (S02) | same |

Native fields are kept beside normalized ones (`native_kind`, native status strings). Unknown values stay unknown; no plausible defaults. Every record carries the ADR-0012 metadata. Schema evolution: field additions are minor; renames, removals or type changes need a new major schema id and a migration note; identity fields never change within a major.

## 6. Command and interaction model (PSG-010, 013, 014, 017)

| Contribution | Input / parameters | Output / cardinality | Context | Effect class | Registry |
|---|---|---|---|---|---|
| provider for `get pve-cluster` | `--instance` | `stream<….cluster/1>`, 0..1 per instance | instance | external read (GET) | Command + Target + Schema |
| provider for `get pve-node` | `--instance`, `--node` | `stream<….node/1>` | instance | external read | same |
| provider for `get pve-vm` / `get pve-container` | `--instance`, `--vmid`, `--node` | `stream<….vm/1>` / `stream<….container/1>` | instance | external read | same |
| provider for `get pve-storage` | `--instance`, `--node`, `--storage` | `stream<….storage/1>` | instance | external read | same |

No new verbs; core verbs and operators only; no shadowing. Help, completion, `inspect` and `explain` come from the same declarations (on-disk contribution files plus handshake, verified equal by a drift test). Collision: target names are `pve-` prefixed; commands are package-namespaced. Output is typed and serializable with `to json`; no prompts.

## 7. Spatial and context integration (PSG-020, 021)

Context: exactly one instance per invocation (`--instance` or host-selected); ambiguity is an error before I/O; no fan-out. v0.1: no navigation claims. v0.2: ADR-0015 mapping (parent chains, dependency shapes, roles, `scope: [instance, node]`), unavailable neighbours shown as unresolved, cross-instance edges never created. Identity limits: ADR-0011; S04 blocked by C-08.

## 8. Temporal and evidence integration (PSG-022, 023)

Fresh reads; `observed_at` is local acquisition; request-scoped reuse only; no watch, history or persistent cache in v0.1/v0.2. Coverage values `visible-to-credential`, `partial`, `unknown`. Pagination: the four v0.1 routes are unpaginated single responses (bounded at 16 MiB); a truncated or failed response is an error, never an empty list. Stale data is never relabelled fresh.

## 9. Change and execution model (PSG-030–034)

| Operation | Effects / target | Required permission | Plan/approval | Timeout/retry/cancel | Verify / recovery / limits |
|---|---|---|---|---|---|
| Read route (https-api) | External read: discloses inventory to the operator; no upstream side effect beyond PVE access logging | `network.connect` (host+port), `filesystem.read` (token, CA), `clock.read` | none (read) | 15 s per request, 30 s per command, ≤1 bounded retry on transient GET, cancel closes connection | n/a |
| Read route (local-pvesh, deferred) | External program execution as root via core mediation | `process.exec` + core C-02 | owner approval of privileged path | deadline + kill on cancel (C-01) | n/a |
| Install / load | Local only; no PVE contact | K11P install flow | K11P consent | — | — |

Read-only is enforced per ADR-0010 layers; no operation mutates. Unavailable capability → refusal naming it (PSG-034); never a substitute path.

## 10. Security and trust (PSG-040–047)

Threat model, enforcement matrix, credential and privilege lifecycle, data classification: [SECURITY](../../SECURITY.md). Permission table:

| Permission / capability | Scope | Required / optional | Default / phase | Revocation / denial | Enforcement / upstream role |
|---|---|---|---|---|---|
| `network.connect` | `hosts: [<instance host>]`, `ports: [8006]` | required [https-api] | install (recommended profile), explicit ports | broker refuses on next call; plugin reports `capability.denied` | broker (name + port); token role upstream |
| `filesystem.read` | token file, CA file of each instance | required [https-api] | install, exact paths | broker refuses | broker |
| `clock.read` | — | required | automatic | — | broker |
| `process.exec` | absolute `pvesh` path | [local-pvesh] only, deferred | JIT (core) | broker | broker for program; argv plugin-only (C-01) |
| `relation.write` | package's own shapes | v0.2 | derived scope | broker | broker |

Security claims with level and availability: SECURITY "Enforcement matrix". Missing prerequisites: DEPENDENCIES.

## 11. Configuration and lifecycle (PSG-050, 051)

Package: signed `.kuang` with manifest, on-disk contributions and the component. Configuration: one file under the package's configuration location listing instances (`id`, `alias`, `backend`, backend settings); read under scoped access; validated strictly at first use; no defaults for `backend`. Install, enable, load: no PVE contact. Unload/remove: no state of its own to clean; grants are removed by core; operator files (configuration, token, CA) are kept and documented as the operator's. Upgrade: grants never widen automatically (K11P). Unexpected restart: no persistent state, next call re-reads. The exact host-supported configuration location is bound at Phase A (open item O-04 in the feasibility review).

## 12. Failure semantics (PSG-023, 034, 053)

| Failure | Result/error and coverage | Retry? | Operator remedy | Test |
|---|---|---|---|---|
| Ambiguous instance | refusal before I/O | no | name `--instance` | F-G02 |
| Missing grant | `capability.denied` / `permission.required` | no | grant | F-G04 |
| TLS failure | `provider.unavailable` (TLS class) | no | fix CA / certificate | F-G03 |
| 401 / 403 | `provider.authentication_failed` / `provider.authorization_denied` | no | token / ACL | F-G06 |
| 404 | not-found diagnostic | no | — | F-G06 |
| 429 | `provider.rate_limited` | once within deadline | wait | F-G06 |
| 5xx / unreachable | `provider.unavailable` | once within deadline | check node | F-G06 |
| Malformed / oversize | `provider.schema_violation` / ceiling error | no | report | F-G06, F-G08 |
| Partial rows then failure | rows + `coverage: partial` | no | — | F-G06 |
| Deadline / cancel | `runtime.timeout` / cancelled | no | — | F-G08 |

Fault containment: T2 runtime; a crash affects only this instance; the host survives (F-G01).

## 13. Performance and resource limits (PSG-052)

Budgets in [TESTING](../TESTING.md) (timeouts, concurrency, 16 MiB response, 1 s cancellation, ≤3 requests per list, 10,000-row fixture ≤ 5 s, ≤256 MiB). Enforced: component memory (`memory_max`, runtime), broker scopes. Advisory (plugin code): timeouts, request counts, response ceiling, concurrency. Spike observation (not a benchmark): 1.2 MiB instance memory after a 10-row read (W-07).

## 14. Presentation and Deck integration (PSG-054)

Core presentation only; default columns via schema field order; unknown values rendered by core as unknown; `to json` for machines. No views or lenses; Deck compatibility is whatever core renders for typed records (checked at F-G09).

## 15. Automation and AI compatibility (PSG-060–062)

All v0.1/v0.2 operations are non-interactive reads with explicit `--instance`, typed results and documented errors; suitable for scripts. Assistants may call them under core's policy; outputs are untrusted external content and confer no authority (F16). No model access, assistant contribution, approval system or secret store; nothing depends on core v0.10 or Security Specification 01, which remain explicitly deferred.

## 16. Compatibility, versioning and documentation (PSG-046, 055, 056, 074)

| Plugin version | Core/SDK/protocol | External version | Platform | Support state |
|---|---|---|---|---|
| 0.1.0 (planned) | ono `>=0.8.0 <0.9.0`, `kuang_api >=11.3 <12` | PVE 8.4.x, 9.x (patches D-03) | wasm32-wasip2 on linux-amd64 (arm64 when tested) | not released |

Version detection: `kuang_api` negotiation at load; PVE `/version` checked per instance; unsupported → `provider.unsupported`. Signing via core trust model; publisher and public signing D-04. Documentation: README, user reference generated from registry, setup guide (token, role, CA export), troubleshooting, SECURITY, release notes; executable examples tested (F-G09). Changes: HISTORY, ADRs, release notes; SHOULD deviations by ADR; past guarantees never rewritten.

## 17. Requirements, tests and acceptance (PSG-070–072)

Requirement IDs: F01–F16 (v0.1), S01–S12 (v0.2). Gates: [v0.1 ACCEPTANCE](v0.1.0-foundation/ACCEPTANCE.md), [v0.2 ACCEPTANCE](v0.2.0-spatial/ACCEPTANCE.md). Test tiers: [TESTING](../TESTING.md). Guideline/profile traceability and external-system-provider invariant mapping: [COVERAGE](../COVERAGE.md). Specification readiness and release conformance are reported separately ([architecture and feasibility review](../reviews/2026-12-07-architecture-feasibility.md) §10).

## 18. Release roadmap (PSG-073)

See [ROADMAP](../ROADMAP.md). v0.1: typed inventory via the owner-selected backend; gate set F-G00–F-G14. v0.2: spatial; blocked on C-08 for S04. Later releases are hypotheses reviewed after v0.2.

## 19. Decision and dependency ledger (PSG-004, 047, 074)

| ID | Decision / conflict / missing prerequisite | State | Reference | Affected | Resolution / safe behaviour |
|---|---|---|---|---|---|
| D-11 | Backend(s) for v0.1.0 | open (owner) | ADR-0016 | F03, F04, F15 | Recommendation: https-api only |
| D-03 | PVE patch versions and lab | open (owner) | COMPATIBILITY | F-G10 | — |
| D-04 | Publisher, signing, publication | open (owner) | — | release | test signatures only |
| D-10 | Security reporting channel | open (owner), prerequisite of first public release | SECURITY | release | — |
| C-01…C-14 | Core capabilities | see DEPENDENCIES | DEPENDENCIES | per entry | per entry |
| SD-01 | Spec deviation: host fixes contributed places at `lifetime` vs ADR-0011 `observation` | open (core) | ADR-0011, C-08 | F05, S04 | v0.1 no navigation claim; v0.2 gate blocked |
| SD-02 | SHOULD deviation: commands declare `risk: mutate` though read-only | accepted (forced by core) | C-14 | F04, F11 | documented in help |

## 20. Review record and revision history

| Revision / date | Change | Reviewer / decision | Evidence / ADR |
|---|---|---|---|
| 0.1.0-draft / 2026-12-07 | Bootstrap design bundle imported | owner accepted import | bootstrap reconciliation |
| 0.2.0-draft / 2026-12-07 | Architecture reconciliation: backends, credentials, TLS, tier, read-only layers, identity, metadata, pins, naming, navigation; template completed | pending owner review | ADR-0006–0016, feasibility evidence |

Specification approval is not implementation certification. The conformance checklist §B is completed per release candidate.
