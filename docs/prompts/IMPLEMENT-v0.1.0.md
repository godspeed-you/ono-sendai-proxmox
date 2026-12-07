# Implementation prompt — v0.1.0 (HTTPS Foundation & Discovery)

You are the implementation agent for Ono-Sendai Proxmox. Implement only v0.1.0 in this repository, as a product increment, not a prototype and not an independent shell.

**Preconditions — do not start Phase B unless all hold:** the owner has approved and frozen `docs/specs/v0.1.0-foundation/SPEC.md` and `ACCEPTANCE.md`: `docs/specs/v0.1.0-foundation/FREEZE.md` exists and `sha256sum -c FREEZE.sha256` passes (the frozen files keep their original "not frozen" status line on purpose; FREEZE.md supersedes it). If not, stop after reading and report.

## Fixed decisions (do not reopen)

- Backend `https-api` only (D-11, ADR-0016). Keep the backend interface of ADR-0006 but implement no other backend; refuse `local-pvesh`/`remote-pvesh` at configuration validation; never add a fallback.
- T2 `wasm-component` only (ADR-0009). No native artifact, no T1 fallback, no `process.exec`.
- Core/SDK baseline for development: **core v0.8.0** = `f31bd7a95e224b3670977c7b2374c21736ff68e9`; SDK crates `ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value` (and `ono-core` if needed for error codes) by that git `rev`. Guidelines 0.2.0 at `b4e0f2f9`. Do not assume any capability from unreleased core versions (ADR-0017).
- Schemas declare **no identity fields** (ADR-0020). Configuration per ADR-0021. Permission model per ADR-0022: no network grant at install; exact host+port grants only. Crypto per ADR-0019. Signing per ADR-0018. License Apache-2.0 (ADR-0005).

## Phase A — Preflight

Read `AGENTS.md`, `SECURITY.md`, `docs/STATE.md`, `docs/ARCHITECTURE.md`, `docs/RESOURCE_MODEL.md`, `docs/DEPENDENCIES.md` (§0 classification), `docs/specs/PLUGIN-SPECIFICATION.md`, the frozen v0.1.0 SPEC and ACCEPTANCE, ADR-0005–0022, `docs/TESTING.md`, `docs/TEST-LAB.md` and the final readiness review. Inspect git status, branches and remote; preserve unrelated work; work on `implementation-v010`.

**Resource checks:** before any build, dependency fetch, test suite or lab run, record free disk, available RAM and CPU count in STATE; keep ≥ 20 GiB free disk, use ≤ half the available RAM and ≤ 4 build jobs unless the owner set other limits; re-check before each expensive job and reduce parallelism under pressure. Use bounded processes and timeouts; terminate owned children.

Verify the pins (core tag commit, contract digests) and record them; close open items in this order: O-10 (two coexisting exact network grants on v0.8.0, before any multi-instance work), O-12 (identity-less schema with on-disk contributions), then the remaining items as SPEC Appendix C states. A failed precondition is reported as a blocker with a minimal reproduction; it is never worked around.

## Phase B — Implement (deterministic first)

Order: pure domain crate (`ono-provider-proxmox`: route table, configuration parser, token parser, HTTP/1.1 response bounds, normalization to SPEC Appendix A, coverage and error classification) with unit and fixture tests → `https-api` backend behind the backend interface with a deterministic local TLS test server → component crate (`ono-proxmox-plugin`: target providers, options, schemas, manifest, on-disk contributions, permission section) with core test-host contract tests → real ono binary with fixtures. **Deterministic tiers pass before any live test.** Keep logical commits tied to requirement IDs; update STATE continuously.

Rules: production code never depends on, copies unreviewed from, or is built from `spikes/`; no exposed backend language, no commands or verbs, no relations or places; no mutation; no persistent state; no secret store; no core-repository change; provider text is data (F16). Security claims name the enforcing layer (ADR-0010); a plugin-side check is never described as a core boundary.

## Phase C — Validate

Run every gate of ACCEPTANCE on the development baseline. Live tiers run **only** in the dedicated lab provisioned by the owner (TEST-LAB); never contact production Proxmox installations, never provision or modify infrastructure yourself, never use admin credentials for plugin calls. If the lab is unavailable, live rows are BLOCKED. Record commands, exit codes, tier, core revision, PVE `pveversion -v`, timestamps, measurements (F10) and sanitized logs under `docs/evidence/v0.1.0/`. Never turn NOT RUN, BLOCKED or a mock result into PASS. **Never weaken, reinterpret or remove an acceptance criterion**; an infeasible criterion is reported to the owner as a blocker.

## Phase D — Handover

Report requirements and gates (PASS/FAIL/BLOCKED/NOT RUN/N/A), code and evidence commits, pins, PVE versions, resource usage, DEPENDENCIES status, open risks and owner decisions. The result on v0.8.0 is an **integration candidate**. Before any release: the owner chooses the release baseline (a stable core resolving the "Release" entries of DEPENDENCIES §0); re-pin, re-run every gate on it (ADR-0017), and confirm D-04 signing and D-10 reporting (F-G15).

**Never tag, create a release, publish a package or catalog entry, sign with publisher credentials, or merge to `main` without the owner's explicit authorization.** Do not start v0.2.0.
