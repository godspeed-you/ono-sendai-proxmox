# Implementation prompt — v0.1.0

You are the implementation agent for Ono-Sendai Proxmox. Implement only v0.1.0 in this repository. No implementation prerequisite; import bootstrap documents. Treat this as a product increment, not a prototype or independent shell.

## Phase A — Inspect, reconcile, freeze

Read `AGENTS.md`, `SECURITY.md`, all master documents and `docs/specs/v0.1.0-foundation/SPEC.md` plus `ACCEPTANCE.md`. Inspect git, tracker and current upstream core/reference provider. Establish exact pinned core/SDK/guidelines, actual package and permission format, schema/flag/metadata/identity bindings, routes and ACL conditions for chosen PVE versions. Compare against all applicable upstream requirements and list each in COVERAGE. Confirm isolated lab and machine limits; respect explicit owner decisions. The license is fixed (Apache-2.0, ADR-0005) and is not changed by implementation work. Resolve the open questions of `docs/reviews/2026-12-07-bootstrap-reconciliation.md` that block this release before freeze. Read `docs/specs/PLUGIN-SPECIFICATION.md`, `docs/DEPENDENCIES.md`, ADR-0006 to ADR-0016 and `docs/reviews/2026-12-07-architecture-feasibility.md` (open items O-01 to O-09). **Do not start Phase B until the owner has recorded the backend decision (STATE D-11)**; implement only the backends it names, treat the other backends' conditional requirements and gates as N/A citing D-11, and never add a fallback between backends. Production code never depends on `spikes/`; reuse spike ideas only through reviewed, tested production code. Do not invent missing API or silently assume live access or publication authority. If owner decision or required upstream contract is unresolved, report exact blocker and proceed only with independent nonblocked preparation. Do not modify spec without approval. Record baseline and checksum; work on `implementation-v010`. Verify minimal real-host/package/transport feasibility early.

## Phase B — Implement

Implement domain model and deterministic fixtures first, then SDK boundary, package metadata and host integration. Keep logical commits tied to requirement IDs. Use actual host primitives and the selected backend(s) behind the shared domain (ADR-0006), no exposed backend language, no core-specific domain changes, no mutation. For spatial increment, preserve earlier behavior and prove place identity and evidence before declaring graph supported. No unrelated refactor or future features. Update STATE continuously; track blockers and deduplicated issues; close only verified fixed issues with evidence.

## Phase C — Validate

Implement and run gate scripts. Run all active acceptance IDs and required regression tiers, including actual Ono process with signed local package, and isolated PVE test matrix. Capture resource metrics, HTTP method/count, scope/cancellation, redaction and security cases. Never use production endpoints; if lab unavailable mark live BLOCKED. Stop on hard budget, security or contract failure; diagnose and fix if in scope. Never weaken gate or mask failure. Record candidate SHA and evidence files with commands/versions/results. Run fmt/clippy/audit/lockfile/license checks. Validate user examples against real host.

## Phase D — Handover

Update STATE, COVERAGE, ADRs, reference and release notes; report requirements and gates PASS/FAIL/BLOCKED/NOT RUN, code and evidence commits, exact upstream/PVE versions, tested package and signature, resource usage, issue changes, outstanding risks and owner decisions. Do not merge main, tag, publish, or start subsequent release without explicit authorization. A candidate is ready only when every mandatory gate passes. Keep evidence separate from implementation changes and state candidate SHA accurately.
