# State

Date: 2026-12-07. Phase: **architecture reconciliation and transport feasibility complete**; v0.1.0 Phase A not started. No production code, product package, tag, release branch, issue or milestone exists. Specifications are reconciled drafts, **not frozen**. All acceptance IDs are NOT RUN.

Readiness: v0.1.0 specification **DRAFT** (owner decisions D-11, D-03 and Phase A bindings outstanding); v0.2.0 specification **BLOCKED** (core C-08). Technical feasibility on core v0.8.0: `https-api` **feasible**, `local-pvesh` and `remote-pvesh` **not feasible**. Details: [architecture and feasibility review](reviews/2026-12-07-architecture-feasibility.md).

## Record

- **Bootstrap** (commit `2292b7a`): design bundle (sha256 `c3a6ad96…9887`) imported; Apache-2.0 established (ADR-0005). [Bootstrap reconciliation](reviews/2026-12-07-bootstrap-reconciliation.md).
- **Feasibility spikes** (commit `944be0e`): disposable T2 component in `spikes/transport-feasibility/`, executed with the ono 0.8.0 release binary under isolated homes; mock `pvesh` and a local TLS test server only; Proxmox source review for PVE 8/9. [Evidence](evidence/feasibility/2026-12-07/README.md).
- **Architecture reconciliation** (this commit): ADR-0006–0016; ARCHITECTURE, SECURITY, RESOURCE_MODEL, COMPATIBILITY, COVERAGE, specs, acceptance, prompts updated; [PLUGIN-SPECIFICATION](specs/PLUGIN-SPECIFICATION.md) and [DEPENDENCIES](DEPENDENCIES.md) added.
- **Pins:** core `v0.8.0` = `f31bd7a95e224b3670977c7b2374c21736ff68e9` (newest published stable); guidelines 0.2.0 at `b4e0f2f9769ee3a38201caa35243203f052c35ae` (ADR-0013).

## Next

1. Owner: decide D-11 (backend scope of v0.1.0; recommendation https-api only, ADR-0016) and D-03 (PVE patch versions and lab); review ADR-0001–0004 and ADR-0016.
2. Optionally file the core issue drafts of DEPENDENCIES §3 (D-C07 possibly through core's private security process).
3. Start v0.1 with `docs/prompts/IMPLEMENT-v0.1.0.md` on `implementation-v010`: Phase A closes O-01–O-09 for v0.1, binds fields/options/errors to the registry, then freezes SPEC/ACCEPTANCE checksums.
4. v0.2 only after v0.1 acceptance and a resolution of C-08 (or an explicit owner decision on the blocked S04 gates).

## Owner decisions and blockers

| ID | Item | State / owner |
|---|---|---|
| D-01 | Plugin license | **Closed:** Apache License 2.0 (ADR-0005). |
| D-02 | Core release, SDK, guidelines, package format, broker semantics | **Closed:** pinned and verified (ADR-0013); broker semantics recorded in DEPENDENCIES. |
| D-03 | PVE 8/9 patch targets and standalone/clustered lab | Open — owner provides/approves isolated lab. |
| D-04 | Signing publisher, trust enrollment, publication workflow | Open — owner before release. |
| D-05 | Host representation of identity assurance and coverage | **Decided** for the plugin (ADR-0011, ADR-0012); core gap C-08 blocks v0.2 S04; C-09 degraded. |
| D-06 | Resource limits beyond AGENTS defaults | Open — owner may supply. |
| D-07 | Credential path and plugin-side TLS | **Decided:** ADR-0007, ADR-0008 (temporary until core C-04/C-05). |
| D-08 | Isolation tier | **Decided:** T2, no automatic T1 fallback (ADR-0009). |
| D-09 | Package identity | **Decided:** ADR-0014. |
| D-10 | Security reporting channel (private vulnerability reporting disabled) | Open — owner prerequisite for the first public release. |
| D-11 | Backend scope of v0.1.0 (A local-pvesh / B https-api / C both / D defer) | **Open — owner decision.** Recommendation B (ADR-0016). |

## Core dependencies

C-01–C-14 in [DEPENDENCIES](DEPENDENCIES.md). Blocking: C-01, C-02 (local-pvesh), C-03 (remote-pvesh), C-08 (v0.2 S04). Degraded with safe behaviour for https-api: C-04, C-05, C-06, C-07, C-09, C-11, C-12, C-13, C-14. No upstream issue filed; drafts are deduplicated against the 345 existing core issues.

## Current work and evidence

| Item | Commit | Command | Status | Evidence |
|---|---|---|---|---|
| Spike A local-pvesh (mock) | `944be0e` | `ONO=… spikes/transport-feasibility/scripts/spike-a-local-pvesh.sh` | executed; feasibility only | `evidence/feasibility/2026-12-07/spike-a-local-pvesh.txt` |
| Spike B https-api (local TLS) | `944be0e` | `ONO=… spikes/transport-feasibility/scripts/spike-b-https.sh` | executed; feasibility only | `evidence/feasibility/2026-12-07/spike-b-https.txt` |
| Shared-domain unit tests | `944be0e` | `cargo test -p spike-common` | 8 passed | `evidence/feasibility/2026-12-07/unit-tests.txt` |
| Acceptance gates F-G*/S-G* | — | — | NOT RUN | — |

Keep historical failures and resolutions. Later release changes belong to roadmap review, not this active scope.
