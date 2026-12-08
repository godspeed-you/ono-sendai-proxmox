# Test and release strategy

## Tiers

1. Pure Rust unit tests: strict JSON envelopes, field types/units, PVE config grammar, identity, scope, redaction and edge evidence. Table-driven positive and adversarial examples.
2. Deterministic API server (test double, not a PVE emulator): scripted status, response/body, delay, connection failure, cancellation, ACL-filtered rows, malformed/oversized payload, unknown fields, TLS CA/hostname failures, redirect attempt; assert request method, path, query, origin and count. Synthetic secret canaries. No production recordings.
3. KUANG/11 deterministic test host: manifest/schema/command registration, permission checks, broker network/secret use, cancellation, isolation and error propagation; capability denial and revocation tests. Verify exact contract using pinned SDK. No mock-only green gate.
4. Real host: build pinned core or verified binary, install signed local package, verify publisher trust and explicit activation; exercise actual typed pipeline, noninteractive denial, multi-instance scope and host-visible coverage; v0.2 real `enter`/`near`/`follow` and stale place behavior. Clean temporary state and trust store, no system-wide changes.
5. Live PVE ([TEST-LAB](TEST-LAB.md), owner decision D-03): dedicated disposable standalone and multi-node (at least two nodes; actual migration requires a correctly quorate lab) fixture environments. Cover both selected majors overall, including standalone on each and clustered on at least one; v0.2 needs clustered migration evidence. Admin prepares inventory and lifecycle events outside plugin. Read-only token and restricted token; no production testing. Never mutate via plugin in early releases. Setup/teardown writes only in approved disposable lab, with explicit scoped admin credentials kept separate. If lab unavailable, mark live gate BLOCKED; fixture success is not live success.

## Order of tiers

Deterministic tiers (1–4 with fixtures) pass before any live run; a live run never replaces a deterministic test, and a deterministic test never proves Proxmox behaviour. Evidence names its tier and baseline (development core v0.8.0 or release baseline, ADR-0017).

## Backend-specific tiers (ADR-0006)

- **https-api.** Tier 2 is a deterministic local TLS server with an ephemeral test PKI (the spike's `tools/pve-test-server.py` and `scripts/gen-test-pki.sh` show the shape): trusted, untrusted-issuer and wrong-name certificates, plaintext peer, 401/403/404/429/5xx, redirect, oversize, hang, request capture of method/path/auth-presence, canary token.
- **local-pvesh (deferred; not in v0.1.0).** Tier 2 is a deterministic mock executable recording argv, uid, `NoNewPrivs` and environment. **A mocked execution is never evidence of privileged execution or of real `pvesh` behaviour**; live gates on a PVE node are mandatory.
- **Shared domain.** The same fixtures run through every in-scope backend's framing and must yield identical records except `backend` and `source_route` (F-G13).
- Feasibility spikes (`spikes/`, `docs/evidence/feasibility/`) are not acceptance evidence.

## Lab inventory

Two independent enrollments with colliding VMID and storage name; at least one QEMU guest, one LXC, a stopped guest, a template, local storage and bridge; clustered lab includes at least two nodes, same local storage ID per node, shared storage if supported, network bridge names reused across nodes. Negative fixture for inaccessible node/config, missing storage/bridge and ambiguous mount. Include guest rename, migration (admin action), delete/recreate with same VMID, and loss of visibility. Never require real secrets or public routes. Sanitize logs before evidence commit.

## Budgets

The normative v0.1.0 budgets are v0.1 SPEC F10 (they supersede the table below where they differ, e.g. component memory is the runtime-enforced `memory_max: 128MiB`).

### Bootstrap budget proposal (historical)

| Metric | Limit and workload |
|---|---|
| HTTP timeout | connect <= 5 s; per request <= 15 s; command default <= 30 s, documented host override |
| Parallel requests | <= 4 per instance; bounded total <= 8 per plugin process |
| Response / parse | <= 16 MiB decoded per response; depth <= 64; bounded errors, no raw dump |
| Cancellation | <= 1 s after test host cancellation to stop scheduling and return control; no new request afterwards |
| List cost | <= 3 requests per instance for a normal inventory listing after config resolution; no per-guest detail |
| Graph detail | only explicitly selected guest/needed node; one inventory + <= 2 guest config calls + <= 2 required node detail calls per selected guest, cache dedup within query |
| Scale fixture | 10,000 mixed inventory rows, 100 nodes; <= 256 MiB plugin peak RSS and <= 5 s local fixture processing after response available, report host separately |
| Repeated graph walk | 100 iterations on fixture, no monotonic handle/task growth; report RSS and request counts |

Use monotonic timing, repeat 3 times on identified machine; report all samples and workload, not just best. Separate API/network time from mapping. Time budget failures need root cause; changing budget requires owner review, not rounding. Bounded queue and page limits may return partial coverage with explicit reason. A 16 MiB rejection is not an empty inventory.

## Gate tooling

Implement `scripts/gate.sh` with separate stages for fmt, clippy, unit/fixture, contract, real-host, audit/licenses, package and live. Use `set -euo pipefail`, preserve failure codes, no blanket `|| true`, timeouts and cleanup of owned processes. Provide a fast local subset but never call it release gate. Release artifacts should match host conventions (signed `.kuang`; wrappers only if validated). Verify content digest/signature, untrusted/modified package refusal, installation with read-only grants, removal and upgrade/regrant behavior. Pin CI actions to reviewed immutable SHAs; least privileges; no secrets to untrusted PRs; no signing key in repo. Generate SBOM/dependency inventory if supported by chosen upstream packaging. Store sanitized evidence under `docs/evidence/<release>/` with candidate SHA, exact commands, versions, timestamps, exit status, metrics and issue links. Live fixture evidence must distinguish operator setup from plugin calls. Every gate PASS only on actual run, FAIL/BLOCKED otherwise.

### Implemented gate (2026-12-08)

`scripts/gate.sh [evidence-dir]` runs the stages `tools spec-freeze fmt clippy test lockfile deny audit build repro core-release real signing contract min-version` (subset via `GATE_STAGES`), then checks that the evidence holds no home path, host name or user name (`evidence-sanitized`). Tools, toolchain and Ono releases are pinned in `scripts/pins.env` and verified by digest, Sigstore identity and signed provenance (`scripts/fetch-tools.sh`, `scripts/fetch-ono.sh`). The contract tier (tier 3) is `tests/contract/` (own workspace, core test host at the SDK pin). Signing uses ephemeral keys generated per run. Every evidence directory contains `COVERAGE-SCOPE.md`: passing local stages are **not** complete acceptance coverage — the live tier, owner reviews and the core blockers stay open.

`.github/workflows/ci.yml` runs the same stages in three jobs (static, build, runtime) with `contents: read`, actions pinned by commit, no secrets, no publication, and uploads the sanitized evidence; its summary states that acceptance coverage is not complete.
