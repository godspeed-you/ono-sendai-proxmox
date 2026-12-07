# v0.1.0 — HTTPS Foundation & Discovery

Status: **final specification candidate — not frozen** (2026-12-07). Freezing requires explicit owner approval; the freeze records the SHA-256 of this file and of ACCEPTANCE.md. Owner decisions applied: D-11 (`https-api` only, T2 mandatory, no T1 fallback, no implicit backend fallback), D-03 (dedicated PVE 8.x/9.x lab, [TEST-LAB](../../TEST-LAB.md)), D-04 (signing mandatory before publication, ADR-0018), D-10 (private vulnerability reporting before the first public release). Normative requirements F01–F16. Release scope: read-only typed discovery of cluster, nodes, QEMU VMs, LXC containers and storage views through the `https-api` backend. Not in scope: spatial navigation or places, relationship publication, watch, task history, guest access, mutation, background discovery, the `local-pvesh` and `remote-pvesh` backends (deferred requirements in Appendix D). Target maturity: external-system-provider Level 1 for those families; mutation Level 0. Plugin-level design: [PLUGIN-SPECIFICATION](../PLUGIN-SPECIFICATION.md). Baselines: development on core v0.8.0; public release on a stable core that resolves the release-blocking findings (ADR-0017).

## F01 — Runtime, package and registration

- Package `io.github.godspeed-you.proxmox`, short name `proxmox`, publisher `io.github.godspeed-you`, license `Apache-2.0`, manifest `kuang-package/2` (Appendix B). Runtime `wasm-component` (T2, execution tier `wasm`), `memory_max: 128MiB`, `startup: lazy`, `max_concurrent_invocations: 2`. No native artifact, no T1 fallback (ADR-0009).
- Contributions: five **targets with provider handlers** (`pve-cluster`, `pve-node`, `pve-vm`, `pve-container`, `pve-storage`) and their five schemas, declared both in the handshake and in on-disk contribution files (`contributions/targets.yaml`, `contributions/schemas.yaml`), checked equal by a drift test. **No commands, no verbs, no relations, no views.** Reads are target providers, which declare no capability and no risk (core ADR-1000).
- Installation, verification, trust, permissions, activation, shutdown and removal use core lifecycle; installing, enabling and loading make no network request and read no file. Works without any PVE CLI tool installed. Plugin failure does not affect unrelated Ono commands.

## F02 — Configuration, instances and selection

- Configuration file, credential and CA layout, format, validation and selection rules: ADR-0021 (`~/.config/ono-proxmox/instances.toml`, `credentials/<id>.token`, `ca/<id>.pem`).
- Each instance: `id`, `alias`, `backend`, `endpoint`. `backend` is required and has no default; the only supported value is `https-api`; `local-pvesh` and `remote-pvesh` are rejected at validation with `provider.unsupported` naming the deferred backend (F15).
- Validation happens before any network request; errors name instance and key and never echo values or secrets.
- Selection: option `--instance <id>` on every target. One configured instance → used implicitly; more than one and no `--instance` → ambiguity error listing the ids, no I/O. Never fan out across instances, never auto-enroll. Every record names its `instance`.
- The configuration is read freshly on each invocation; a change takes effect on the next invocation; nothing derived from an older configuration is reused.

## F03 — Endpoint allowlist and transport

**Route allowlist (the complete set for v0.1.0):**

| Route (relative to `/api2/json`) | Used by | Upstream permission (source-verified P-04/P-06/P-07/P-10; live-verified at F-G10) |
|---|---|---|
| GET `/version` | every target (version gate, once per invocation) | any authenticated token |
| GET `/cluster/status` | `pve-cluster` | `Sys.Audit` on `/` |
| GET `/cluster/resources` | `pve-node`, `pve-vm`, `pve-container`, `pve-storage`, and `pve-cluster` counts | any token; rows filtered per object (`Sys.Audit` `/nodes/{node}`, `VM.Audit` `/vms/{vmid}`, `Datastore.Audit` `/storage/{id}`) |
| GET `/nodes` | `pve-node` only when `/cluster/resources` returns no node rows but succeeds | any token; entries filtered by `Sys.Audit` |

No query parameters, no other route, no route parameter from provider data. The route table lives in the domain layer; the backend refuses anything else before I/O.

**Transport (`https-api`):** brokered `network.connect` (TCP) to the instance endpoint host and port only; TLS 1.3 preferred, 1.2 allowed, rustls safe defaults, ring provider (ADR-0019); chain and hostname verification against the instance CA file only (ADR-0008); SNI = endpoint host; no insecure mode; no request before verification; HTTP/1.1, one request per connection (`Connection: close`), `Host` = endpoint authority, `Accept: application/json`, `Authorization: PVEAPIToken=<token>` built in memory per request (ADR-0007); no redirects followed (3xx → `provider.unavailable` with redirect class); no HTTP fallback; no proxy; no connection to any node other than the endpoint. Response: `Content-Length` or chunked, ≤16 MiB decoded, JSON depth ≤64, `{"data": …}` envelope required.

**Version gate:** `/version.version` major must be 8 or 9; otherwise `provider.unsupported` ("PVE <major> not supported by this release"); missing or malformed → `provider.schema_violation`. Exact tested patch versions are release notes facts (COMPATIBILITY).

## F04 — Capabilities, permissions and credentials

- Capabilities requested: `network.connect`, `filesystem.read`, `clock.read` — nothing else (no `secret.use`, `process.exec`, `provider.mutate`, `relation.write`, `state.persist`, `filesystem.write`).
- Permission model (ADR-0022, Appendix B): `network.connect` only through the `pve-api` permission, phase `jit`, in no profile — **no network grant exists after installation**; each endpoint is granted with exact `hosts` and `ports` (JIT consent or `grant capability … --scope hosts=<h> --scope ports=<p>`). `filesystem.read` through `instance-config`, phase `install`, `recommended`, concrete paths of ADR-0021 only. `clock.read` automatic.
- Credential: one dedicated, privilege-separated PVE API token per instance with an audit-only custom role (`Sys.Audit`, `VM.Audit`, `Datastore.Audit`) on the intended paths ([TEST-LAB](../../TEST-LAB.md) §4). Token file one line `USER@REALM!TOKENID=SECRET`, strict grammar (no whitespace, control characters or extra separators, ≤512 bytes), read immediately before the request, dropped after building it, never cached across invocations, never placed in any value, diagnostic, audit entry, log, argv, environment or URL. The token is in component memory during the call — disclosed residual risk (C-04); no credential mediation is claimed.
- Upstream role is the read-only boundary for PVE; a broader token does not change the route allowlist, and the documentation never recommends root, `root@pam` tokens, administrator roles or non-privsep tokens.

## F05 — Identity (ADR-0011, ADR-0020)

- **No schema declares identity fields.** The targets are typed value providers, not places; `enter` on their records is refused by core (`spatial.not_enterable`). No pins, trail or re-resolution; therefore no host identity guarantee.
- Native identification is carried as ordinary fields: `instance`, `native_kind`, `locator` (`qemu/<vmid>`, `lxc/<vmid>`, `node/<node>`, `storage/<node>/<storage>`, `cluster/<instance>`), plus `vmid`, `node`, `storage`. `identity_assurance` is `locator-only` on every record.
- VMIDs and names are reusable locators; equal locators in two reads are not proof of the same object (stated in target summaries and the user reference). Duplicate conflicting locators in one answer: both rows are omitted, the answer is partial (F07).
- No generated identifiers, hashes of mutable attributes or other alternative identity scheme.

## F06 — Typed resources

Schemas, field types and units: Appendix A. Rules: native strings are preserved beside normalized values; missing or null upstream fields are `null`, never `0`/`false`; explicit `0` and `false` are preserved; units use core types (`bytesize`, `percent` 0–100, `duration`, `timestamp`, `enum<…>`); derived values (e.g. `cpu_usage` = PVE fraction × 100) are documented as derived; no display strings as data; only allowlisted fields; no raw configuration. A row whose locator fields are invalid (non-integer or out-of-range VMID, missing node or storage) is omitted and counted (F07). Records are identical whichever backend produced them except `backend` and `source_route` (F15).

## F07 — Queries, coverage and freshness

- Options: `--instance` (all targets); `--node` (`pve-node`, `pve-vm`, `pve-container`, `pve-storage`); `--vmid` (`pve-vm`, `pve-container`); `--storage` (`pve-storage`). Exact-match filters applied locally after the single inventory read; no upstream filter parameters. Core `where`, `sort`, `select`, `take`, `to json` operate on the typed records; no second evaluator.
- `coverage` per record: `visible-to-credential` when the answer was fully parsed; `partial` when rows of the same family were omitted as invalid or conflicting; never `complete`. `observed_at` = local acquisition time (`clock.read`) of the answer; `source_route` = route template.
- **Omitted rows:** valid records are emitted with `coverage: partial` and a sanitized diagnostic; after the last record the invocation ends with `provider.inconclusive` stating how many rows were omitted and why. If every row was omitted, the invocation fails with `provider.inconclusive` and emits nothing. Rows of types outside the declared families (PVE 8: `pool`, `sdn`, `openvz`; PVE 9 adds `network`) are not omissions of a declared family and do not change coverage.
- **Empty results:** a successful answer with no rows is a successful empty result meaning "nothing of this kind is visible to this credential"; it never implies absence. Because an empty stream carries no record, the visible-scope summary is available through `get pve-cluster` (counts and `cluster_status_access`) — recorded deviation SD-03 (core C-09).
- Freshness: every invocation reads fresh; no cache across invocations; no background polling; a failed read never yields records.

## F08 — Error taxonomy

Errors are core error values (`WireError::from_core`), sanitized, with operation (`target`, `route`) and `instance`; never raw bodies, headers or token material.

| Condition | Code | Retry |
|---|---|---|
| Configuration invalid, ambiguous instance, unsupported backend | `provider.unsupported` / `resolve.*` / `type.*` as bound at implementation (F-G02) | no |
| No grant / scope violation | host's `permission.required` / `capability.scope_violation` (passed through) | no |
| TLS failure (issuer, name, protocol, plaintext peer) | `provider.unavailable`, diagnostic class `tls` | no |
| Connect failure, timeout to connect | `provider.unavailable`, class `unreachable` | once (F10) |
| HTTP 401 | `provider.authentication_failed` | no |
| HTTP 403 | `provider.authorization_denied` | no |
| HTTP 404 | `provider.unsupported` (route missing) — never "deleted" | no |
| HTTP 429 | `provider.rate_limited` | once if `Retry-After` fits the deadline |
| HTTP 5xx | `provider.unavailable`, class `server` | once |
| HTTP 3xx | `provider.unavailable`, class `redirect` | no |
| Oversize, bad JSON, missing `data`, bad envelope | `provider.schema_violation` | no |
| Omitted invalid rows | `provider.inconclusive` (after valid records) | no |
| Unsupported PVE major | `provider.unsupported` | no |
| Deadline exceeded / cancelled | `runtime.timeout` / cancelled | no |

## F09 — Observation semantics

Fresh read per invocation; `observed_at` local; remote times only where the API provides them as separate fields; a stale record never appears fresh; no plugin renderer; `inspect` shows the record fields.

## F10 — Budgets, timeouts and cancellation

| Budget | Value | Enforced by |
|---|---|---|
| TCP connect | ≤ 5 s | plugin deadline |
| One request (connect → body complete) | ≤ 15 s | plugin |
| One invocation | ≤ 30 s | plugin |
| Requests per invocation | ≤ 3 (`/version` + one inventory route; `+ /nodes` only in the fallback case) plus at most one retry | plugin |
| Concurrency | 1 request at a time per invocation; ≤ 2 concurrent invocations (`max_concurrent_invocations`) | plugin + host |
| Response size / JSON depth | ≤ 16 MiB decoded / ≤ 64 | plugin |
| Component memory | `memory_max: 128MiB` | **runtime (enforced)** |
| Cancellation | no new request and control returned ≤ 1 s after host cancellation; the open connection is dropped | plugin |
| Scale | 10,000 mixed rows / 100 nodes processed ≤ 5 s after the body is available, within the memory limit | measured (F-G08) |

Retries: at most one, only for connect failure, 429 (with `Retry-After` within the remaining deadline) or 5xx; never for 401/403/TLS/redirect/schema errors. Never call `network.close` on a connection whose stream the host has completed (C-13). No global lock across I/O.

## F11 — User surface and documentation

Examples (syntax verified against core v0.8.0 reference; executed at F-G09):

```text
get pve-cluster --instance lab9
get pve-vm --instance lab9 | where status == "running" | select vmid name node
get pve-container --instance lab9 | sort memory_used desc | take 5
get pve-storage --instance lab9 | select storage node disk_used disk_total coverage
get pve-vm --instance lab8 | to json
```

User reference generated from the registry; setup guide (user, role, privsep token, CA export, file layout, explicit network grants), troubleshooting (TLS, ACL, ambiguity, version), meaning of `coverage` and `identity_assurance`, the token-in-memory limitation, the enforcement layers (ADR-0010), and that v0.1 offers no navigation. Do not document anything unavailable as working.

## F12 — Security requirements

Read-only at every layer (ADR-0010) with the layer named. Mandatory tests: request capture proves only GET to allowlisted routes even with a broader token; no redirect follow; TLS refusals; no request before verification; broker refusals for other hosts, ports and files; no network grant after installation; missing grant, revocation (Ono grant and PVE token), credential rotation, untrusted/tampered/unsigned package, malformed and hostile payloads; canary secrets absent everywhere; component failure isolated. Threat model and enforcement matrix: [SECURITY](../../../SECURITY.md).

## F13 — Build, distribution and signing

Pinned Rust 1.95 workspace for `wasm32-wasip2`, pinned wasi-sdk with recorded digest (ADR-0019), `serde_json >= 1.0.157`, reproducible lockfile, `cargo deny`/`cargo audit`/license compatibility with Apache-2.0, no secret committed. Package layout and signing per ADR-0018: ephemeral test keys for local acceptance; public releases carry a Sigstore keyless bundle from the release workflow and an owner-held ed25519 signature; operators verify with `verify plugin` and an enrolled publisher. No tag, release or publication without the owner's explicit authorization; signing material is owner-controlled.

## F14 — Evidence, baselines and handover

All mandatory gates PASS before candidate readiness; fixture-tier and lab-tier evidence are labelled separately; mocks never count as Proxmox evidence. Integration candidates run on core v0.8.0; the **release candidate** re-runs every gate on the release baseline (ADR-0017) with the contract delta recorded. Record pins, API/ACL matrix, tested PVE patch versions (TEST-LAB §9), coverage, DEPENDENCIES status, scripts and candidate SHA. Public release additionally requires D-04 signing, D-10 private vulnerability reporting enabled, and resolution of every "Release" entry in DEPENDENCIES §0. Finish only v0.1.0.

## F15 — Backend abstraction and selection

The domain layer (route table, normalization, error classes, coverage) is backend-neutral (ADR-0006); v0.1.0 implements exactly one backend, `https-api`. Selection is the required `backend` key; no default, probing, fallback or runtime switch; unsupported values are refused at validation. No interface for an unimplemented backend is exposed to users. Records carry `backend`.

## F16 — Untrusted content, automation and AI

Provider-controlled text (names, tags, notes, descriptions, error bodies) is data: never instructions, authorization, routes, hosts, files or arguments; never evaluated; passed unchanged in typed fields (escaping is the host's). Every read is non-interactive and machine-consumable; no prompts other than core's permission consent. All reads are effect-free external observations and may be offered to assistants under core policy; assistant output confers no authority; nothing depends on core v0.10 or Security Specification 01.

## Appendix A — Schemas (v0.1.0)

Schema ids `io.github.godspeed-you.proxmox.<name>/1`; **identity list empty** for all (ADR-0020). Common fields on every schema:

| Field | Type | Nullable | Meaning |
|---|---|---|---|
| `instance` | string | no | configured instance id |
| `native_kind` | enum<cluster\|node\|qemu\|lxc\|storage> | no | PVE object kind |
| `locator` | string | no | scoped native locator (F05); reusable |
| `backend` | enum<https-api\|local-pvesh\|remote-pvesh> | no | always `https-api` in v0.1.0 |
| `source_route` | string | no | e.g. `GET /cluster/resources` |
| `observed_at` | timestamp | no | local acquisition time |
| `coverage` | enum<visible-to-credential\|partial> | no | F07 |
| `identity_assurance` | enum<locator-only\|verified-incarnation> | no | `locator-only` |
| `diagnostics` | list<string> | yes | sanitized, ≤ 8 entries, ≤ 200 chars each |

| Schema / target | Field | Type | Nullable | Source (route.field) and rule |
|---|---|---|---|---|
| `cluster` / `pve-cluster` | `mode` | enum<standalone\|cluster\|unknown> | no | `/cluster/status`: `cluster` entry → `cluster`; readable without it → `standalone`; denied → `unknown` |
| | `cluster_name` | string | yes | `cluster` entry `name` |
| | `quorate` | bool | yes | `cluster` entry `quorate` (0/1) |
| | `nodes_in_cluster` | int | yes | `cluster` entry `nodes` |
| | `cluster_status_access` | enum<granted\|denied> | no | 403 on `/cluster/status` → `denied` |
| | `pve_version` | string | no | `/version.version` |
| | `pve_release` | string | yes | `/version.release` |
| | `nodes_visible`, `vms_visible`, `containers_visible`, `storages_visible` | int | no | counts of valid visible `/cluster/resources` rows |
| `node` / `pve-node` | `node` | string | no | `node` |
| | `status` | string | yes | native `status` (`online`, `offline`, …) |
| | `cpu_usage` | percent | yes | `cpu` × 100 (derived from the PVE fraction; outside 0–100 → null + diagnostic) |
| | `cpu_count` | int | yes | `maxcpu` |
| | `memory_used`, `memory_total` | bytesize | yes | `mem`, `maxmem` |
| | `uptime` | duration | yes | `uptime` seconds |
| `vm` / `pve-vm` | `vmid` | int | no | `vmid`, JSON integer 100…999999999 |
| | `node` | string | no | `node` (placement, not identity) |
| | `name` | string | yes | `name` (untrusted text) |
| | `status` | string | yes | native `status` |
| | `template` | bool | yes | `template` (0/1) |
| | `cpu_usage` | percent | yes | `cpu` × 100 |
| | `cpu_limit` | int | yes | `maxcpu` (configured vCPUs) |
| | `memory_used`, `memory_limit` | bytesize | yes | `mem`, `maxmem` |
| | `disk_limit` | bytesize | yes | `maxdisk`; QEMU `disk` is not mapped (not a guest filesystem measurement) |
| | `uptime` | duration | yes | `uptime` |
| | `tags` | list<string> | yes | `tags` split on `;` |
| `container` / `pve-container` | as `vm`, plus `disk_used` | bytesize | yes | `disk` (LXC root filesystem usage as reported) |
| `storage` / `pve-storage` | `storage` | string | no | `storage` |
| | `node` | string | no | `node` (storage is a node-scoped view) |
| | `status` | string | yes | native `status` |
| | `plugin_type` | string | yes | `plugintype` |
| | `shared` | bool | yes | `shared` (0/1); never used to merge views |
| | `content` | list<string> | yes | `content` split on `,` |
| | `disk_used`, `disk_total` | bytesize | yes | `disk`, `maxdisk` |

Field semantics on PVE 8 and PVE 9 are confirmed against the lab at F-G10; any difference is a spec amendment, not a silent mapping change.

## Appendix B — Manifest outline

```yaml
format: kuang-package/2
package: {id: io.github.godspeed-you.proxmox, name: proxmox, version: 0.1.0, publisher: io.github.godspeed-you, license: Apache-2.0, description: "Proxmox VE as typed Ono values (read-only)"}
compatibility: {kuang_api: ">=11.3 <12", ono_language: ">=0.2", platforms: [linux-amd64]}   # ranges re-pinned at the release baseline
runtime: {kind: wasm-component, entry: runtime/proxmox.wasm, memory_max: 128MiB, cpu_budget: interactive, startup: lazy, max_concurrent_invocations: 2}
roles: [provider]
capabilities:
  optional:
    - network.connect
    - filesystem.read: {paths: ["~/.config/ono-proxmox/instances.toml", "~/.config/ono-proxmox/credentials/*", "~/.config/ono-proxmox/ca/*"]}
    - clock.read
network: {outbound: brokered}
contributions: {targets: [contributions/targets.yaml], schemas: [contributions/schemas.yaml]}
permissions:
  profiles:
    minimal: {permissions: []}
    recommended: {permissions: [instance-config]}
  requests:
    - {id: instance-config, kind: filesystem-read, phase: install, recommended: true,
       grants: [{capability: filesystem.read, scope: {paths: [<the three paths above>]}}]}
    - {id: pve-api, kind: external-observe, phase: jit, recommended: false,
       grants: [{capability: network.connect, scope: runtime-derived}]}
```

Exact field spelling is validated against `manifest.v1.yaml`/`permissions.v1.yaml` by core's loader at F-G01; the invariant is: **no profile contains `pve-api`, and no grant for `network.connect` is ever created without exact `hosts` and `ports`** (ADR-0022, F-G04).

## Appendix C — Open items and when they close

| ID | Item | Status | Closes when / how |
|---|---|---|---|
| O-01 | Registry binding of fields, options, errors | **Resolved in spec** (Appendix A, F07, F08; core types and codes verified in source) | Confirmed by F-G01 drift test and F-G06 at implementation |
| O-02 | Live PVE 8/9 behaviour | Open | Lab provisioned (D-03, TEST-LAB) → F-G10 before integration readiness |
| O-03 | Crypto provider | **Resolved** (ADR-0019) | — |
| O-04 | Configuration location | **Resolved** (ADR-0021) | — |
| O-05 | `mutate` confirmation | **Resolved**: `mutate` never prompts (core ADR-1001); v0.1 uses target providers without risk | — |
| O-06 | v0.2 relation/place spike | Deferred | v0.2 Phase A, after C-08 is resolved in core |
| O-07 | Sigstore verification of core artifacts | Open | Before gates on the release baseline: verify `SHA256SUMS.sigstore.json` of the chosen core release with a Sigstore client and core's release workflow identity; record in F-G00 |
| O-08 | `process.exec` stderr | **Resolved** (withheld by core; deferred backend only) | — |
| O-09 | Benchmarks | Open | Implementation, F-G08, on the identified test machine |
| O-10 | Coexisting network grants for two endpoints | Open | First implementation step on v0.8.0, before any real multi-instance test; failure blocks F-G02 real-host (C-12) |
| O-11 | Target provider makes brokered calls | **Resolved with evidence** (Spike C provider performed `process.exec` during host re-enumeration) | `network.connect` path confirmed at F-G03 |
| O-12 | Identity-less schema accepted by `get <target>` with on-disk contributions | Open (low risk; Spike C showed values without identity) | F-G01/F-G05 |

## Appendix D — Deferred backend requirements (not in the v0.1.0 release scope)

Kept for the architecture (ADR-0006, ADR-0016); each becomes normative only through a reviewed spec amendment after its core prerequisites are released.

| ID | Requirement | Core prerequisites |
|---|---|---|
| DR-L01 | `local-pvesh`: `process.exec` of the absolute `pvesh` path, argv exactly `get <route> --output-format json`, bare `data` framing | C-01 |
| DR-L02 | `local-pvesh`: no route for a non-local node (`pvesh` would open root SSH, P-03) | — |
| DR-L03 | `local-pvesh`: runs without Ono as root and without sudo/setuid; privileged execution only through core privilege mediation | C-02 |
| DR-L04 | `local-pvesh`: cancellation terminates `pvesh` within 1 s; stderr withheld/sanitized; no environment beyond the declared one | C-01 |
| DR-R01 | `remote-pvesh`: remote component under the remote agent's policy; results as remote-provider origin; no plugin-owned SSH or keys | C-03 (+ C-01, C-02 remote) |

Deferred gates: F-G03L, F-G04L (ACCEPTANCE appendix).

## Recorded deviations

| ID | Deviation | Rationale |
|---|---|---|
| SD-01 | No host place identity in v0.1 (external-system-provider §11.2 SHOULD) | ADR-0020; core C-08 |
| SD-02 | (withdrawn) commands with `risk: mutate` — no commands are contributed | core ADR-1000 |
| SD-03 | Empty results carry no per-result coverage record; visible scope is summarized by `pve-cluster` | value streams carry no metadata without a record; core C-09 |
