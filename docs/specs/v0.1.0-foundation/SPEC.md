# v0.1.0 — Foundation & Discovery

Status: **reconciled draft, not frozen** (2026-12-07). Bootstrap reconciliation and architecture reconciliation applied ([bootstrap review](../../reviews/2026-12-07-bootstrap-reconciliation.md), [architecture and feasibility review](../../reviews/2026-12-07-architecture-feasibility.md)). Normative requirements F01–F16. Requirements marked **[https-api]** or **[local-pvesh]** are conditional: they are mandatory when that backend is in the release scope chosen by the owner (STATE D-11; recommendation ADR-0016: https-api only) and otherwise N/A with that reference. No spatial navigation, relationship publication, watch, task history, guest access, mutations or background discovery in this release. Target maturity: external-system-provider Level 1 (resource discovery) for the families below; mutation level 0/unsupported. Plugin-level design: [PLUGIN-SPECIFICATION](../PLUGIN-SPECIFICATION.md).

## F01 — Runtime and package

Independent KUANG/11 package `io.github.godspeed-you.proxmox`, short name `proxmox` (ADR-0014), runtime `wasm-component` (T2, ADR-0009), manifest `kuang-package/2`, SDK and host contract pinned to core `v0.8.0` (ADR-0013). Expose only registered typed targets, schemas, permitted options and metadata, declared both in the handshake and in on-disk contribution files. No wrapper process, no exposed backend language, no new grammar or verbs. Installation, verification, trust, permissions, activation, shutdown and removal use core lifecycle; installing, enabling and loading contact no PVE system. **[https-api]** Real host invocation works without any PVE CLI tool installed. Host crash isolation is exercised; plugin failure does not block unrelated Ono commands.

## F02 — Configuration and scope

Support one or more explicitly configured instances (ARCHITECTURE "Instances and sessions"). Each has a stable locally assigned ID, unique display alias and a **required `backend`** with no default (F15). **[https-api]** settings: HTTPS origin, CA file path, token file path. **[local-pvesh]** settings: absolute `pvesh` path. Configuration is read under host-scoped access. Reject duplicate alias or ID, unknown or unsupported backend, invalid HTTPS origin (userinfo, query, fragment, path, non-https), inline secret, unknown required schema version. Resolve explicit `--instance` or a host-selected instance; with more than one and no context, return actionable ambiguity without any I/O. With exactly one, resolve only if host convention permits, and expose scope. Never silently fan out or auto-enroll. Noninteractive invocation never prompts unexpectedly. Configuration changes require re-resolution and invalidate cached state.

## F03 — Read routes and transport

**Shared (all backends).** One route table in the domain layer; every backend refuses anything else before I/O. Only these reads may be enabled in v0.1:

| Route (relative to `/api2/json`) | Purpose | Upstream permission (source-verified, P-04/P-06/P-07/P-10; live-verify at F-G10) |
|---|---|---|
| GET `/version` | version handshake | any authenticated user |
| GET `/cluster/status` | standalone/cluster/quorum context | `Sys.Audit` on `/` |
| GET `/cluster/resources` | typed inventory seed | any user; rows filtered by `VM.Audit` / `Sys.Audit` / `Datastore.Audit` per object |
| GET `/nodes` | node discovery fallback only when needed | any user; entries filtered by `Sys.Audit` on `/nodes/{node}` |

Do not query extra detail just to populate optional fields. If `/cluster/status` is denied or missing, cluster properties are unknown; do not infer standalone. No generic request surface; no route parameter comes from provider data.

**F03-H [https-api].** Direct HTTPS to the configured origin through `network.connect` (TCP); TLS 1.2/1.3 and HTTP/1.1 in the component (ADR-0008). `Authorization: PVEAPIToken=USER@REALM!TOKENID=SECRET` built in memory from the token file (ADR-0007). Mandatory chain and hostname verification against the configured CA; no insecure mode; no request before verification; no redirects; no HTTP fallback; no proxy; no hidden node failover; connect only to the configured host and port. Response: `{"data": …}` envelope, bounded decode.

**F03-L [local-pvesh] (deferred by ADR-0016 recommendation).** `process.exec` of the configured absolute `pvesh` path with argv exactly `get <route> --output-format json`; bare `data` framing; no node-scoped route for a non-local node (P-03). Mandatory prerequisites before this requirement can be satisfied: core C-01 (argv scope, kill on cancel) and C-02 (privilege mediation without Ono as root). Until then, an instance with `backend: local-pvesh` is refused at validation.

## F04 — Capabilities and credentials

**F04-H [https-api].** Manifest requests exactly: `network.connect` with `hosts` and **explicit `ports`** (8006 unless configured; never an absent `ports` key, C-07), `filesystem.read` scoped to the instance token and CA file paths, `clock.read`. No `secret.use` (unusable on core v0.8.0, C-04), no `process.exec`, no `provider.mutate`, no `relation.write`, no `state.persist`, no broad filesystem grant. Commands declare the risk core requires for `network.connect` (`mutate`, C-14) and state in help that they only read. Dedicated privsep PVE API token with an audit-only custom role (`Sys.Audit`, `VM.Audit`, `Datastore.Audit` on intended paths). The token is in component memory during a call; SECURITY states this; no credential mediation is claimed. Prove broker deny and revoke behaviour on the real host. A broader upstream token does not change the route allowlist.

**F04-L [local-pvesh] (deferred).** `process.exec` scoped to the absolute `pvesh` path only; no network, no file grants. No sudo rule, setuid helper or privileged daemon without owner approval and core privilege mediation.

## F05 — Identity

Implement scoped native locators per RESOURCE_MODEL and ADR-0011: identity fields `(instance, native_kind, locator)`; VMID is a checked integer locator within the enrolled domain; placement is separate. Every record carries `identity_assurance: locator-only`. Duplicate names allowed; duplicate conflicting locators in one observation are diagnostic/partial, never last-wins. Same VMID across two instances remains distinct. No lifetime claim; the target `identity_doc` states the observation semantics. Core renders contributed place kinds as `lifetime` (C-08): v0.1 documents that no persistent place re-resolution is promised and makes no navigation claim.

## F06 — Typed resources

Register `pve-cluster`, `pve-node`, `pve-vm`, `pve-container`, `pve-storage` with the field semantics in RESOURCE_MODEL, including the common metadata fields of ADR-0012 (`instance`, `backend`, `source_route`, `observed_at`, `coverage`, `identity_assurance`, `diagnostics`). Distinguish QEMU/LXC, template/stopped/running/unknown, storage views. Map actual inventory API types and documented units. Optional missing/null, zero, false and unknown enum remain distinguishable. Typed bytes, duration, ratio, count and timestamp; no display strings. Only allowlisted fields; no raw configuration. All identity fields invalid → explicit row error/partial; optional malformed field → unknown + diagnostic. Records are identical across backends except `backend` and `source_route`. No untyped JSON as sole output.

## F07 — Queries and coverage

Each target supports enumeration within a resolved instance and documented optional exact locator filters (`--vmid`, `--node`, `--storage` when applicable), declared as command options. Core `where`, `sort`, `select`, `take` operate on typed results; no second expression evaluator. Filter locally unless exact upstream semantics are verified. Expose scope and provenance fields even for no matches. Distinguish successful empty visible result from denial, unreachable, malformed, not-found within visibility, unsupported, rate-limit and partial. `coverage` is never `complete`. If the first request fails, return a typed failure; if valid rows precede a failure, preserve them only with `coverage: partial`. Unknown row types (PVE 8: `pool`, `sdn`, `openvz`; PVE 9 adds `network`) are counted in diagnostics without failing valid rows.

## F08 — Errors and redaction

Map failures onto core error codes (binding verified at Phase A): 401 → `provider.authentication_failed`; 403 → `provider.authorization_denied`; 429 → `provider.rate_limited`; 404 within visibility → not-found diagnostic, never "deleted"; 5xx, connection failure → `provider.unavailable`; TLS failure → `provider.unavailable` with a TLS diagnostic class; invalid JSON or missing `data` → `provider.schema_violation`; deadline → `runtime.timeout`; PVE version outside support → `provider.unsupported`; disallowed route/method → refused before I/O. Preserve operation and scope; retryability where defensible. Do not echo raw bodies, headers or child stderr. No retry on 401/403; at most one bounded retry for a transient GET if the deadline and `Retry-After` permit. Canary secrets in token files, errors and response bodies never appear in output, diagnostics, audit or history.

## F09 — Observation semantics

Default reads fresh; request-scoped reuse only. `observed_at` is local acquisition time; remote times are separate fields where the API provides them. `source_route` names the actual route. A stale record never appears fresh; a failed refresh is never a new successful observation. No background polling or persistent storage. `inspect` shows the fields through host facilities; no plugin-specific renderer.

## F10 — Resource bounds and cancellation

Conform to TESTING budgets. Bounded requests, body, parser and queue; no N+1 sweep. Yield values under host backpressure and cancellation; stop work on `take` or cancel. **[https-api]** cancellation closes the connection (never `network.close` on an already completed stream, C-13). **[local-pvesh]** cannot meet "no leaked process" on core v0.8.0 (C-01). No global lock across I/O. Measure fixture scale, request count, cancellation, timeout and independent instances.

## F11 — User surface and diagnostics

Registry-driven help and reference. Examples (syntax verified against core `v0.8.0` reference: `where field == "x"`, `sort field desc`; option names are this package's declarations):

```text
get pve-cluster --instance lab
get pve-vm --instance lab | where status == "running" | select vmid name node
get pve-container --instance lab | sort memory desc | take 5
get pve-storage --instance lab | select storage node coverage
```

`memory` is used memory in bytes; `storage` is the storage ID. Document: typed introspection, instance ambiguity, TLS and ACL failures, installation, explicit grants and restricted-token setup, storage view semantics, `coverage` and `identity_assurance` meaning, the token-in-memory limitation, and that commands carry `risk: mutate` only because of their transport capability. Do not document `enter`, navigation or mutation as working.

## F12 — Security tests

No non-GET traffic even with a broader credential; no unknown route, redirect follow, insecure TLS, token leakage, hidden cross-instance connection or process execution. Broker refusals for host, port and file scope are tested on the real host; plugin-side controls are tested by request capture and labelled plugin-enforced (ADR-0010). Test missing grants, credential switch, revocation, untrusted package, corrupted signature, malformed payload and hostile content; isolate host failure. Follow SECURITY; the T2 boundary and the token-in-memory limitation are visible in docs.

## F13 — Distribution and actual host

Build the pinned Rust workspace for `wasm32-wasip2` with a pinned wasi-sdk (W-02); `serde_json >= 1.0.157`. Run the deterministic test host and the real ono 0.8.0 with a signed local `.kuang`. Ship on-disk contribution files (commands, targets, schemas). Sign with a test-only key for local acceptance; public signing and publisher review before tag/release. Reproducible lock, `cargo deny`/`cargo audit`/license checks (Apache-2.0 compatible), content verification. No secret committed. Test install, trust refusal, explicit grants, uninstall. Release notes distinguish candidate from publication.

## F14 — Evidence and handover

All gates in ACCEPTANCE must PASS (conditional gates N/A only with the D-11 reference) before candidate readiness. Record pinned contracts, API/ACL matrix, tested versions, coverage, gaps, DEPENDENCIES status, scripts and exact candidate SHA. Maintain issue/ADR traceability. Run offline and live tiers. If a mandatory gate is blocked, report and stop. Finish only v0.1.0; do not start v0.2 or publish without authorization.

## F15 — Backend abstraction and selection

The domain layer (route table, normalization, identity, coverage, error classification) is shared by all backends (ADR-0006). A backend performs only allowlisted reads and returns bounded bytes plus transport facts. Each instance names exactly one backend; no default, no probing, no fallback, no runtime switch. A backend not supported by the release is refused at configuration validation. Records carry `backend`. Identical API data yields identical records across backends (framing-only difference).

## F16 — Untrusted content and automation

Provider-controlled text (names, notes, tags, descriptions, configuration values, error bodies, `pvesh` stderr) is data: never instructions, never authorization, never a route, host, file or argument source. Commands are non-interactive and machine-consumable (`to json`); no hidden prompts. All v0.1 commands are reads that may be offered to assistants under core's policy; no command depends on future core assistant or credential contracts (PSG-060–062).
