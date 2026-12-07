# State

Date: 2026-12-07. Phase: **v0.1.0 specification FROZEN** (owner authorization 2026-12-07); production implementation authorized on the development baseline; public release not authorized.

**Freeze:** `docs/specs/v0.1.0-foundation/SPEC.md` (sha256 `dec102eb60cea9896658fc4769bf6d7fa7aa53c046c2d8ddf8fa4659410d956d`) and `ACCEPTANCE.md` (sha256 `3e85940f42cbedf0a8cb6c4e9073cc34154ac7294a204463105532917d4ca627`) frozen at revision `4558756de95b20c1e8ac47f0fd75aeaafe4c94d3`; record and checksums in `docs/specs/v0.1.0-foundation/FREEZE.md` / `FREEZE.sha256`. v0.2.0 not frozen. No production code, product package, tag, release branch, issue or milestone exists. All acceptance gates are NOT RUN.

Verdicts ([final readiness review](reviews/2026-12-07-final-specification-readiness.md)):

| | v0.1.0 | v0.2.0 |
|---|---|---|
| Specification | **frozen** at `4558756` | BLOCKED (core C-08) |
| Development readiness | ready after owner freeze | not ready |
| Implementation conformance | not demonstrated | not demonstrated |
| Integration readiness | not ready (no implementation, lab not provisioned, O-10) | not ready |
| Public release readiness | blocked (C-07 in a stable core, release-baseline re-run, D-04, D-10) | blocked |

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
| RELEASE-BASELINE | Stable core for public release | Open — later |

## Next

1. Owner: review and freeze v0.1.0 (record SHA-256 of SPEC.md and ACCEPTANCE.md here); handle SEC-TRIAGE (recommended before tagging core v0.9.0).
2. After the freeze: implementation per `docs/prompts/IMPLEMENT-v0.1.0.md` on `implementation-v010`, starting with O-10 and O-12 on core v0.8.0.
3. Owner provisions the lab per TEST-LAB when integration testing begins.
4. v0.2.0 waits for core identity semantics (C-08).

## Evidence

| Item | Commit | Command | Status | Evidence |
|---|---|---|---|---|
| Spike A local-pvesh (mock) | `944be0e` | `spikes/transport-feasibility/scripts/spike-a-local-pvesh.sh` | executed; feasibility only | `evidence/feasibility/2026-12-07/spike-a-local-pvesh.txt` |
| Spike B https-api (local TLS) | `944be0e` | `…/spike-b-https.sh` | executed; feasibility only | `…/spike-b-https.txt` |
| Spike C identity (mock) | this commit | `…/spike-c-identity.sh` | executed; feasibility only | `…/spike-c-identity.txt` |
| Shared-domain unit tests | `944be0e` | `cargo test -p spike-common` | 8 passed | `…/unit-tests.txt` |
| Acceptance gates F-G00–F-G15 | — | — | NOT RUN | — |
