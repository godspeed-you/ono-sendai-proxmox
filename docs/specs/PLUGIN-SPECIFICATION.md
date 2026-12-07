# Ono-Sendai Proxmox — Plugin Specification

Cross-release plugin specification per the KUANG/11 Specification Template (Guidelines 0.2.0). Release requirements and gates live in the release specifications ([v0.1.0](v0.1.0-foundation/SPEC.md), [v0.2.0](v0.2.0-spatial/SPEC.md)); where they differ, the release spec governs its release and this document is corrected.

| Metadata | Value |
|---|---|
| Package ID / repository | `io.github.godspeed-you.proxmox` / https://github.com/godspeed-you/ono-sendai-proxmox |
| Specification version / status | 0.3.0-draft / final specification candidate for v0.1.0 — **not frozen** (owner approval required) |
| Owner / reviewers | Repository owner; owner decisions D-03, D-04, D-10, D-11 recorded 2026-12-07; freeze review pending |
| Target plugin releases | v0.1.0 HTTPS Foundation & Discovery; v0.2.0 Spatial Integration (blocked on core C-08); later per [ROADMAP](../ROADMAP.md) |
| Guidelines revision | 0.2.0, Ono-Sendai commit `b4e0f2f9769ee3a38201caa35243203f052c35ae` |
| Core minimum / tested versions | Development baseline core v0.8.0 (`f31bd7a9`); release baseline: stable core resolving the release-blocking findings, not yet chosen (ADR-0017). Tested: feasibility spikes only |
| Core contract baseline | tag `v0.8.0`; `kuang-host/11.3`; `kuang-package/2`; SDK crates by git rev (ADR-0013) |
| Conformance profiles | PVD; EXE/ANA/VIS/AUT/AIM not applicable to v0.1/v0.2 (§3) |
| Isolation tier / execution tier / platforms | T2 `wasm-component` / `wasm` (mandatory, D-11; ADR-0009); `wasm32-wasip2`; host platforms claimed only when tested (initially linux-amd64) |

## 1. Product intent (PSG-001)

Operators of Proxmox VE work across the web UI, `pvesh`, `qm`/`pct` and scripts; outputs are hard to compose, to filter consistently across clusters, or to relate to other systems. Ordinary external execution (`exec:pvesh … | from json`) gives untyped records, no coverage semantics and no instance scoping, and needs root on a node. This plugin provides typed, scoped, coverage-aware Ono values over the PVE REST API with a dedicated read-only token, usable from any host that reaches the API. Workflows: (1) inventory two clusters with explicit `--instance` and no cross-talk; (2) scripts on `get pve-vm … | to json` with typed fields and `coverage`; (3) from v0.2 (blocked) navigate node → guest → storage. Limitations: read-only; reusable locators; filtered visibility is never complete.

## 2. Scope and non-goals (PSG-002)

| Feature/workflow | Release | State | Rationale / prerequisite |
|---|---|---|---|
| Typed inventory (cluster, node, VM, CT, storage view) via `https-api` | v0.1.0 | in scope | D-11, ADR-0016 |
| `local-pvesh`, `remote-pvesh` backends | future, no version | deferred | core C-01/C-02, C-03 (v0.1 SPEC Appendix D) |
| Places, containment, dependencies, volume/bridge references | v0.2.0 | blocked | core C-08 |
| Live/temporal, operations, change management, cross-system | v0.3–v0.6 | deferred | ROADMAP |
| API parity, passthrough, guest shell/console/agent, monitoring history, IaC, PBS, PDM | — | excluded | VISION |

Upstream: PVE 8.x and 9.x (patch versions recorded in the lab, D-03). A release is complete for its declared families and maturity without parity.

## 3. Classification and contracts (PSG-004, PSG-005)

Profiles: **PVD** applies. EXE no (no mutation, no `process.exec` in v0.1); ANA no; VIS no (no views; presentation reviewed under PSG-054); AUT no; AIM no. Tier: T2 mandatory, no T1 artifact or fallback.

| Contribution | Profile | Core contract @ `v0.8.0` | Availability | Release / fallback |
|---|---|---|---|---|
| 5 targets with provider handlers | PVD | TargetRegistry + ProviderRegistry (`contributions.v1.yaml`); `provider.query` | verified (Spike C provider invoked by host) | v0.1 |
| 5 schemas, empty identity list | PVD | SchemaRegistry; field types `bytesize`, `percent`, `duration`, `timestamp`, `enum<…>`, `list<…>` | verified in source; identity-less behaviour verified (Spike C) | v0.1 |
| Target options `--instance`, `--node`, `--vmid`, `--storage` | PVD | target `options` | contract verified | v0.1 |
| Brokered TCP | PVD | `network.connect` | verified (Spike B); C-07 under confidential triage | v0.1 |
| Configuration, token, CA files | PVD | `filesystem.read` with `~` paths (core ADR-0593) | verified (Spike B for scoped paths) | v0.1 |
| Acquisition time | PVD | `clock.read` | contract verified | v0.1 |
| Error values | PVD | core error codes via `WireError::from_core`; host maps known codes | verified in source | v0.1 |
| Permission model | PVD | `permissions.v1.yaml` (class B phases `install`/`jit`/`explicit`), K11P §14 JIT consent | contract verified; O-10 open | v0.1 |
| Containment `parent`, relation shapes, roles, scope dims | PVD | `contributions.v1.yaml` | contract verified; not spiked (O-06) | v0.2 |
| `process.exec` | (EXE) | `process.exec` | verified with mock; C-01/C-02 missing | deferred |
| Remote component | PVD | manifest `remote` | missing (C-03) | deferred |
| Credential handle / host TLS / observation-tier places | PVD | `secret.use`, `network.connect tls`, `contributed_types.identity_tier` | missing (C-04, C-05, C-08) | ADR-0007/0008/0020 instead |

## 4. Architecture and ownership (PSG-003)

[ARCHITECTURE](../ARCHITECTURE.md). Core: language, registries, presentation, permission flow, broker, lifecycle, places. Plugin: route table, `https-api` transport, normalization, coverage, error mapping. Operator: configuration, token and CA files. No persistent plugin state, no secret store, no daemon. Rejected: passthrough, T1 package, core integration, backend fallback. Dependencies: core SDK crates (git rev), rustls + ring, serde_json ≥ 1.0.157, a TOML parser; build-time wasi-sdk.

## 5. Domain and object model (PSG-011, 012, 015, 016, 024)

Schemas, types, units, sources and derivations: v0.1 SPEC Appendix A. Identity: no host identity fields in v0.1 (ADR-0020); native locators `(instance, native_kind, locator)` as fields with `identity_assurance: locator-only`. Native strings preserved beside normalized values; null ≠ 0. Evolution: additive fields within a major; renames/removals/type changes need a new major schema id and a migration note.

## 6. Command and interaction model (PSG-010, 013, 014, 017)

| Contribution | Parameters | Output | Context | Effect class | Registry |
|---|---|---|---|---|---|
| `get pve-cluster` | `--instance` | `stream<….cluster/1>`, 1 record | instance | external read (GET) | Target + Schema + Provider |
| `get pve-node` | `--instance`, `--node` | `stream<….node/1>` | instance | external read | same |
| `get pve-vm` / `get pve-container` | `--instance`, `--node`, `--vmid` | `stream<….vm/1>` / `…container/1` | instance | external read | same |
| `get pve-storage` | `--instance`, `--node`, `--storage` | `stream<….storage/1>` | instance | external read | same |

No commands or verbs are contributed; no shadowing; help/completion/inspect/explain come from the same declarations (drift test). Typed output, `to json`, no prompts except core permission consent.

## 7. Spatial and context integration (PSG-020, 021)

Context: one instance per invocation (`--instance`, or the single configured instance); ambiguity fails before I/O; no fan-out. v0.1 has no places (ADR-0020). v0.2 mapping per ADR-0015, blocked by C-08.

## 8. Temporal and evidence integration (PSG-022, 023)

Fresh read per invocation; `observed_at` local; no cache, watch or history; coverage `visible-to-credential`/`partial`, never `complete`; omitted rows end the stream with `provider.inconclusive`; empty means "none visible" (v0.1 SPEC F07, SD-03).

## 9. Change and execution model (PSG-030–034)

| Operation | Effects / target | Permission | Plan/approval | Timeout/retry/cancel | Verify / limits |
|---|---|---|---|---|---|
| Target read | GET on the configured endpoint; discloses inventory to the operator; PVE logs the access | `network.connect` (exact host+port, JIT/explicit), `filesystem.read` (ADR-0021 paths), `clock.read` | none (read) | F10: 5 s connect, 15 s request, 30 s invocation, ≤1 retry, cancel ≤1 s | n/a |
| Install / load / unload / remove | local only; no PVE contact, no file read | K11P | K11P consent | — | — |

Read-only per ADR-0010 layers. An unavailable capability is a refusal naming it (PSG-034).

## 10. Security and trust (PSG-040–047)

Threat model, enforcement matrix, credential lifecycle, data classification: [SECURITY](../../SECURITY.md).

| Permission / capability | Scope | Required | Default / phase | Revocation / denial | Enforcement / upstream |
|---|---|---|---|---|---|
| `pve-api` → `network.connect` | exact `hosts` + `ports` per endpoint | yes | **jit, in no profile** — no grant after install | broker refuses next call; plugin reports the host's error | broker; token role upstream |
| `instance-config` → `filesystem.read` | `~/.config/ono-proxmox/instances.toml`, `…/credentials/*`, `…/ca/*` | yes | install, `recommended` | broker refuses | broker |
| `clock.read` | — | yes | automatic | — | broker |

Security claims and residual risks: SECURITY. Missing prerequisites: DEPENDENCIES §0.

## 11. Configuration and lifecycle (PSG-050, 051)

ADR-0021: TOML instance list and fixed credential/CA layout under `~/.config/ono-proxmox/`; validated before I/O; read fresh each invocation; no plugin state; removal leaves operator files (documented). Package: signed `.kuang` (ADR-0018) with manifest, on-disk contributions and component. Upgrade never widens grants (K11P).

## 12. Failure semantics (PSG-023, 034, 053)

v0.1 SPEC F08 error table. Fault containment: T2 runtime; a crash affects only this instance.

## 13. Performance and resource limits (PSG-052)

v0.1 SPEC F10. Enforced: `memory_max: 128MiB` (runtime), broker scopes, host concurrency limit. Advisory (plugin): timeouts, request counts, response ceiling, retry policy. Measured at F-G08.

## 14. Presentation and Deck integration (PSG-054)

Core presentation only; field order is the default column order; `to json` for machines; no views or lenses.

## 15. Automation and AI compatibility (PSG-060–062)

Non-interactive, explicit `--instance`, typed results, documented errors; assistants may call reads under core policy; outputs are untrusted external data; no model access, assistant contribution, approval system or secret store; no dependency on core v0.10 or Security Specification 01.

## 16. Compatibility, versioning and documentation (PSG-046, 055, 056, 074)

| Plugin version | Core/SDK/protocol | External version | Platform | Support state |
|---|---|---|---|---|
| 0.1.0 (planned) | development: ono 0.8.0, `kuang_api >=11.3 <12`; release: re-pinned to the release baseline (ADR-0017) | PVE 8.x, 9.x (lab patches recorded) | wasm32-wasip2 on linux-amd64 | not released |

Version detection: `kuang_api` at load; PVE `/version` per invocation. Signing: ADR-0018. Documentation: README, generated reference, setup guide, troubleshooting, SECURITY, release notes; examples tested (F-G09).

## 17. Requirements, tests and acceptance (PSG-070–072)

F01–F16 and F-G00–F-G15 ([v0.1 ACCEPTANCE](v0.1.0-foundation/ACCEPTANCE.md)); S01–S12 for v0.2; tiers in [TESTING](../TESTING.md) and [TEST-LAB](../TEST-LAB.md); traceability in [COVERAGE](../COVERAGE.md); readiness dimensions in the [final specification readiness review](../reviews/2026-12-07-final-specification-readiness.md).

## 18. Release roadmap (PSG-073)

[ROADMAP](../ROADMAP.md): v0.1.0 HTTPS Foundation & Discovery; v0.2.0 Spatial (needs core identity semantics); v0.3.0 Live/Temporal; v0.4.0 Operations; v0.5.0 Safe Change; v0.6.0 Cross-System; alternative `pvesh` backends without a binding version; v1.0.0 Production Readiness.

## 19. Decision and dependency ledger (PSG-004, 047, 074)

| ID | Item | State | Reference |
|---|---|---|---|
| D-11 | Backend scope v0.1.0 | **decided** (https-api only, T2, no fallback) | ADR-0016 |
| D-03 | Test lab | **decided** (dedicated PVE 8.x/9.x, nested); versions recorded at provisioning | TEST-LAB |
| D-04 | Signing | **decided** (mandatory before publication; owner-controlled keys) | ADR-0018 |
| D-10 | Vulnerability reporting | **decided** (prerequisite of first public release); not yet enabled | SECURITY, F-G15 |
| FREEZE | Approve freezing v0.1.0 SPEC/ACCEPTANCE | **open — owner** | readiness review |
| SEC-TRIAGE | Disclosure of core scope-enforcement findings; v0.9.0 impact | **open — owner** | DEPENDENCIES §4 |
| C-01…C-14 | Core capabilities | classified | DEPENDENCIES §0 |
| SD-01 | No host place identity in v0.1 | accepted | ADR-0020 |
| SD-02 | withdrawn (no commands contributed) | — | — |
| SD-03 | Empty results carry no coverage record | accepted | v0.1 SPEC F07 |

## 20. Review record and revision history

| Revision / date | Change | Decision | Evidence / ADR |
|---|---|---|---|
| 0.1.0-draft / 2026-12-07 | Bootstrap bundle imported | owner accepted import | bootstrap reconciliation |
| 0.2.0-draft / 2026-12-07 | Architecture reconciliation; template completed | owner reviewed feasibility | ADR-0006–0016, feasibility evidence |
| 0.3.0-draft / 2026-12-07 | Final reconciliation: https-api only, identity-less v0.1 schemas, configuration layout, permission model, signing, sequencing, test lab, deferred backend appendix | freeze pending owner approval | ADR-0016–0022, Spike C |

Specification approval is not implementation certification; checklist §B is completed per release candidate.
