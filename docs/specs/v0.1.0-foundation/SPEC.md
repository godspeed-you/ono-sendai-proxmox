# v0.1.0 — Foundation & Discovery

Status: proposed, ready for baseline reconciliation and owner freeze. Open reconciliation items that must be resolved before freeze: [bootstrap reconciliation](../../reviews/2026-12-07-bootstrap-reconciliation.md) §6. Normative requirements F01–F14. No spatial navigation, relationship publication, watch, task history, guest access, mutations or background discovery in this release. Target maturity: resource discovery per actual core contract, not Level 2.

## F01 — Runtime and package

Implement independent native KUANG/11 package, preferably short name `proxmox`, with actual host SDK and manifest schema pinned at preflight. Expose only registered typed targets, schemas, permitted options and metadata. No wrapper process or new grammar. Installation, verification, trust, permissions, activation, shutdown and removal use core lifecycle. Real host invocation must work without PVE CLI tools. Host crash isolation must be exercised; plugin failure must not block unrelated Ono commands.

## F02 — Configuration and scope

Support one or more explicitly configured instances as described in architecture. Each has stable locally assigned ID, unique display alias, endpoint and credential/CA references. Config is parsed under host-supported scoped access. Reject duplicate alias or ID, invalid HTTPS origin, inline secret, unknown required schema version. Resolve explicit `--instance` (proposed spelling) or a host-selected instance; with more than one and no context, return actionable ambiguity without network traffic. With exactly one, resolve only if host convention permits, and expose scope. Never silently fan out or auto-enroll. Noninteractive invocation never prompts unexpectedly. Configuration changes require re-resolution and invalidate cached state.

## F03 — Transport

Direct HTTPS to approved PVE REST origin through documented broker boundary. Use `Authorization: PVEAPIToken=USER@REALM!TOKENID=SECRET` only in protected request path; token reference is not raw token. Strict CA/hostname validation, no redirects, no HTTP fallback, no uncontrolled proxy, no hidden node failover. Validate and encode path/query; response envelope `data` typed, bounded decode. Read-only allowlist:

| Method and route relative to `/api2/json` | Purpose | Candidate privilege / validation |
|---|---|---|
| GET `/version` | version handshake | verify actual requirement |
| GET `/cluster/status` | standalone/cluster/quorum context | verify visibility and standalone behavior |
| GET `/cluster/resources` | typed inventory seed | row-filtered audit ACLs; verify per family |
| GET `/nodes` | node discovery fallback only when documented/needed | verify Sys.Audit scope and filtering |

Only these routes may be enabled in v0.1. Route matrix must be verified for chosen versions, with actual ACL paths and behavior recorded before freeze. Do not query extra detail just to populate optional fields. If `/cluster/status` is denied or missing, instance remains with unknown cluster properties and coverage; do not infer standalone. If inventory endpoint unsupported on standalone, propose explicit approved adapter change; no hidden CLI fallback. No generic HTTP request surface.

## F04 — Capabilities and credentials

Recommended profile read-only: minimal network, secret use, config read and clock if required, using actual host declarations. No `provider.mutate`, process execution, broad filesystem grant, persistent state or relation-write needed for v0.1. Use dedicated separated PVE API token, restricted audit permissions. Prove deny and revoke behavior of actual host. If SDK requires token bytes in native plugin, state trust limitation and minimize lifetime; no ordinary value/log exposure. Preflight blocks absent safe broker mechanism. A broader upstream token does not change read-only route allowlist.

## F05 — Identity

Implement scoped native locators and explicit assurance per RESOURCE_MODEL and ARCHITECTURE. VMID integer and kind within enrolled domain; placement is separate. Duplicate names allowed; duplicate conflicting native locators in one observation are diagnostic/partial, never silently last-wins. Same VMID across two instances remains distinct. No immutable lifetime claim. Preserve type identity and native IDs in serialization; v0.1 exposes observation references only and does not promise persistent place re-resolution.

## F06 — Typed resources

Register `pve-cluster`, `pve-node`, `pve-vm`, `pve-container`, `pve-storage` with the field semantics in RESOURCE_MODEL. Distinguish QEMU/LXC, template/stopped/running/unknown, storage views. Map actual inventory API types and documented units. Optional missing/null, zero, false and unknown enum must remain distinguishable. Use typed bytes, duration, ratio, count and timestamp; do not coerce display strings. Only safe allowlisted fields. No raw configuration. All mandatory identity fields invalid → explicit row error/partial; optional malformed field → unknown + diagnostic. No untyped JSON as sole output.

## F07 — Queries and coverage

Each target supports enumeration within a resolved instance and documented optional exact native locator filters (`--vmid`, `--node`, `--storage` when applicable; bind exact flags to host). Host pipeline `where`, `sort`, `select`, `take` operate on typed results, no second expression evaluator. Filter locally unless exact upstream semantics verified. Expose scope and provenance even for no matches. Distinguish successful empty visible result from denial, unreachable, malformed, not-found within visibility, unsupported, rate-limit and partial. Never assert full administrative completeness without independent proof. API 200 and empty inventory can mean filtered access; explicit visible-only semantics are required. If first request fails, return typed failure; if valid rows precede failure, preserve them only with incomplete coverage. Unknown row types outside declared families are counted/diagnosed without failing valid unrelated types. No invented provider coverage or error identifiers; bind to host taxonomy in baseline.

## F08 — Errors and redaction

Map transport, TLS, timeout, auth (401), denied (403), absent/possibly hidden (404), 429, server 5xx, invalid JSON and missing data into actual host diagnostics, preserving operation/scope, retryability where defensible and sanitized context. Do not echo raw bodies or headers. Retry no authentication/authorization errors; at most one bounded retry for transient GET failure if remaining deadline and retry-after permit. Test canary secret in error/body/name and malformed config; no arbitrary remote fields in diagnostic or terminal control. Unknown version outside declared support returns incompatible. No credential lookup from arbitrary provider text.

## F09 — Observation semantics

Default reads fresh; request-scoped reuse only. Observe local acquisition time and remote time separately when available. Scope provenance to actual API route and safe field path. A stale record must not appear fresh; never use failed refresh as a new successful observation. No background polling or persistent storage. Inspect shows origin, scope, coverage, assurance and timestamp through host facilities; no plugin-specific renderer. Document actual metadata names at baseline.

## F10 — Resource bounds and cancellation

Conform to TESTING budgets. Bounded requests/body/parser/queue; no N+1 inventory sweep. Yield values according to host backpressure and cancellation; upstream one-response inventory may be fully decoded within cap, but stop further work when `take` or user cancels. No leaked task/process, no global lock across network. Bounded transient retry only. Measure fixture scale, request count, cancellation, timeout and independent instances.

## F11 — User surface and diagnostics

Generate registry-driven help/reference where supported. Examples (intended, verify actual flags):

```text
get pve-cluster --instance lab
get pve-vm --instance lab | where status == "running" | select vmid name node
get pve-container --instance lab | sort memory desc | take 5
get pve-storage --instance lab | select name node
```

The `memory` example denotes used memory quantity; if registry binding differs document exact supported field before freeze. Show typed introspection, explicit instance ambiguity, TLS and ACL failure, installation and restricted-token setup, interpretation of storage views/metrics. Do not document unavailable `enter`/mutation as working. Report supported scope/targets, runtime compatibility, grants, limitations.

## F12 — Security tests

No non-GET traffic even with broader credential; no unknown route, redirect follow, insecure TLS, token leakage, hidden cross-instance connection or unexpected process execution. Test missing grants, credential switch, revocation, untrusted package, corrupted signature and malformed payload; isolate host failure. Follow SECURITY. Native sandbox limitation is visible in docs.

## F13 — Distribution and actual host

Build pinned Rust workspace; run deterministic host and real Ono smoke with signed local `.kuang` if current host format supports it. Package wrappers optional unless owner freezes them as requirement; document what's actually built. Sign with test-only ephemeral key for local acceptance; public signing/publisher review required before tag/release. Reproducible dependency lock, audit/deny/licenses and content verification. No secret committed. Test install, trust refusal, explicit grants, uninstall. Release notes distinguish candidate from publication.

## F14 — Evidence and handover

All gates in ACCEPTANCE must PASS before candidate readiness. Record pinned contracts, API/ACL matrix, actual tested versions, coverage, gaps, scripts and exact candidate SHA. Maintain issue/ADR traceability. Run offline and live tiers. If mandatory gate is blocked, report and stop before release. Finish only v0.1.0; do not start v0.2 or publish without authorization.
