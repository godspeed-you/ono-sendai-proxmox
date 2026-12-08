# State

Date: 2026-12-08. Phase: **v0.1.0 integration candidate, hardened, with CI** on the release baseline core v0.9.1; specification FROZEN; public release not authorized.

**Freeze:** `docs/specs/v0.1.0-foundation/SPEC.md` (sha256 `dec102eb60cea9896658fc4769bf6d7fa7aa53c046c2d8ddf8fa4659410d956d`) and `ACCEPTANCE.md` (sha256 `3e85940f42cbedf0a8cb6c4e9073cc34154ac7294a204463105532917d4ca627`) frozen at revision `4558756de95b20c1e8ac47f0fd75aeaafe4c94d3`; record and checksums in `docs/specs/v0.1.0-foundation/FREEZE.md` / `FREEZE.sha256`; checked by every gate and CI run. v0.2.0 not frozen. No tag, release, issue or milestone exists.

Implementation: **v0.1.0 integration candidate** on branch `implementation-v010` (code and tooling `0066952`; component sha256 `0bbe80f4…c003`, builder-independent), never merged into `main`. Tested with local fixtures, the core test host and the released Ono v0.9.1 only; no Proxmox contacted.

Release baseline: **core v0.9.1 accepted** (ADR-0023), tag `v0.9.1` = `16037606`; artifacts verified with Sigstore and signed provenance in every gate and CI run.

| | v0.1.0 | v0.2.0 |
|---|---|---|
| Specification | **frozen** at `4558756` | BLOCKED (core C-08, unchanged in v0.9.1) |
| Development readiness | **ready**; implementation complete for the frozen scope except what core blocks: C-15 (connect budget), C-12 (coexisting grants) | not ready |
| Implementation conformance | F-G00, F-G01, F-G07, F-G11, F-G13 PASS; F-G08 FAIL (C-15); F-G02 BLOCKED (C-12, lab); lab-dependent rows BLOCKED — see COVERAGE | not demonstrated |
| Integration readiness | **not ready**: C-12 is an integration blocker (D-13); lab not provisioned (all live rows BLOCKED). Contract and CI tiers now PASS | not ready |
| Public release readiness | **blocked**: core C-12, C-15 (D-12), C-17 (minimum core not enforceable); lab/live tier; D-04 signing; D-10 reporting; authorization | blocked |

## Record

- Bootstrap `2292b7a`; feasibility spikes `944be0e`; architecture reconciliation `1547e67`; final specification reconciliation (this commit): owner decisions D-03/D-04/D-10/D-11, ADR-0016 accepted, ADR-0017–0022, Spike C (identity), final v0.1.0 SPEC/ACCEPTANCE, TEST-LAB, roadmap, dependency classification, readiness review.
- Baselines (ADR-0017): development on core **v0.8.0** (`f31bd7a9`); public release on a stable core that resolves the release-blocking findings (not chosen). Core v0.9.0 candidate `bd50cfd7` checked read-only; nothing in it is assumed.
- Guidelines 0.2.0 pinned at `b4e0f2f9`.
- Confidential security triage: dossier prepared for the owner **outside this repository**; nothing filed or published (DEPENDENCIES §4).

## Owner decisions

| ID | Item | State |
|---|---|---|
| D-01 | License | Closed: Apache-2.0 (ADR-0005) |
| D-02 | Pins and broker semantics | Closed (ADR-0013, ADR-0017) |
| D-03 | Test environment | **Decided 2026-12-07:** dedicated isolated PVE 8.x and 9.x, nested virtualization preferred, no production systems, no autonomous provisioning; requirements in TEST-LAB; versions recorded at provisioning |
| D-04 | Release signing | **Decided 2026-12-07:** mandatory before publication; procedure ADR-0018; keys and publication authorization owner-controlled |
| D-05 | Identity/coverage representation | Decided (ADR-0011, ADR-0012, ADR-0020) |
| D-06 | Machine-specific resource limits | Open (optional) |
| D-07 | Credentials and TLS | Decided (ADR-0007, ADR-0008, ADR-0019, ADR-0021) |
| D-08 | Isolation tier | Decided: T2 mandatory, no T1 fallback (ADR-0009, D-11) |
| D-09 | Package identity | Decided (ADR-0014) |
| D-10 | Security reporting | **Decided 2026-12-07:** private vulnerability reporting is a prerequisite of the first public release (F-G15); not enabled yet; settings changed only by the owner |
| D-11 | Backend scope | **Decided 2026-12-07:** strategy B — v0.1.0 `https-api` only; local/remote `pvesh` deferred without version; never implicit fallback (ADR-0016) |
| FREEZE-0.1 | Freeze v0.1.0 SPEC and ACCEPTANCE | **Decided 2026-12-07:** frozen at `4558756` (FREEZE.md); implementation authorized; public release not authorized |
| SEC-TRIAGE | Core scope-enforcement findings: filing, disclosure, v0.9.0 impact, history of this repository | **Open — owner** |
| RELEASE-BASELINE | Stable core for public release | **Closed 2026-12-08: v0.9.1** (ADR-0023); released, verified, gate PASS. v0.9.0 rejected (C-07 present) |
| D-12 | Frozen F10 requires TCP connect ≤ 5 s enforced by the plugin; on core v0.8.0 and v0.9.1 the host's `network.connect` blocks ≥ 10 s (C-15) | **Decided 2026-12-08:** keep the 5 s budget; C-15 is a public-release blocker; F10 and F-G08 are not relaxed (draft D-C15) |
| D-13 | Multi-instance use: grants for two endpoints cannot coexist on core v0.8.0 or v0.9.1 (C-12, O-10) | **Decided 2026-12-08:** the multi-instance requirement stays; C-12 is an integration and release blocker; sequential re-authorization is a documented limitation, not a replacement (draft D-C12) |
| D-14 | CI workflow (F-G11 CI tier): pinned-action GitHub workflow running the gate | **Decided and done 2026-12-08:** `.github/workflows/ci.yml`; runs 48163571668 and 48165634029 success |
| C-17 | Minimum core release cannot be enforced by a KUANG/11 package (no supported mechanism; older hosts and downgrades run it) | **Release blocker** (draft D-C17); core owner to decide the mechanism |
| SANITIZE | Personal path in historical feasibility evidence | **Done 2026-12-08:** `5b500c8` on `main` (pushed), merged into `implementation-v010` (`b653468`); history not rewritten — the original remains in Git history (`docs/evidence/README.md`) |
| LAB | Provision the PVE 8.x/9.x lab (TEST-LAB) | **Open — owner** |

## Next

1. Owner/core: decide whether to file the drafts in `docs/core-requests/` (D-C12, D-C15, D-C16, D-C17, D-C18); public release needs core releases resolving C-12, C-15 and C-17.
2. Owner: provision the lab (TEST-LAB §1–§5: topology, resources, network/TLS, accounts and tokens, objects) and record versions; then run the live tier (F-G10 and the live parts of F-G02–F-G06, F-G09, F-G14).
3. After a core release with the fixes: new ADR for the baseline, re-run the gate set and CI (F-G12).
4. Release only after F-G15 (D-04 signing, D-10 reporting, explicit authorization). v0.2.0 waits for C-08.

## Evidence

| Item | Commit | Command | Status | Evidence |
|---|---|---|---|---|
| Spike A local-pvesh (mock) | `944be0e` | `spikes/transport-feasibility/scripts/spike-a-local-pvesh.sh` | executed; feasibility only | `evidence/feasibility/2026-12-07/spike-a-local-pvesh.txt` |
| Spike B https-api (local TLS) | `944be0e` | `…/spike-b-https.sh` | executed; feasibility only | `…/spike-b-https.txt` |
| Spike C identity (mock) | this commit | `…/spike-c-identity.sh` | executed; feasibility only | `…/spike-c-identity.txt` |
| Shared-domain unit tests | `944be0e` | `cargo test -p spike-common` | 8 passed | `…/unit-tests.txt` |
| Phase A O-12, O-10 | `a6ced22` | `tests/real/phase_a_o12.py`, `phase_a_o10.py`, `phase_a_o10_jit.py` | O-12 PASS; O-10 negative (C-12) | `evidence/v0.1.0/phase-a/` |
| Gate, development baseline | `a6ced22` (impl `787d492`) | `ONO=… KUANG_SIGN=… scripts/gate.sh` | all 10 stages PASS; gate matrix in COVERAGE | `evidence/v0.1.0/gate-dev-baseline/` |
| Gate, release baseline (Ono v0.9.1) | `2fa46a4` | `cargo clean`; `ONO=<v0.9.1 deb>/usr/bin/ono KUANG_SIGN=… scripts/gate.sh` | all 10 stages PASS (42 native, 13/13 real, 6/6 signing); core artifacts verified (O-07) | `evidence/v0.1.0/gate-release-baseline/` |
| Phase A on v0.9.1 | `2fa46a4` | `tests/real/phase_a_o12.py`, `phase_a_o10.py`, `phase_a_o10_jit.py <ono> run a` | O-12 PASS; O-10 negative (C-12 unchanged) | `evidence/v0.1.0/phase-a-release-baseline/` |
| Contract tier, hardening, R14/R15, C-17 probe, CI | `0066952` | `cargo clean`; `scripts/gate.sh docs/evidence/v0.1.0/gate-ci-candidate`; CI runs 48163571668 (`b653468`), 48165634029 (`0066952`) | all 15 stages + sanitization PASS (53 native, 15/15 real, 6/6 signing, 8/8 contract); CI all jobs success; component identical local/CI | `evidence/v0.1.0/gate-ci-candidate/`, `evidence/v0.1.0/ci-run-48165634029/` |
| Acceptance gates F-G00–F-G15 | `0066952` | — | F-G00, F-G01, F-G07, F-G11, F-G13 PASS; F-G08 FAIL; rest BLOCKED | `evidence/v0.1.0/README.md` |
