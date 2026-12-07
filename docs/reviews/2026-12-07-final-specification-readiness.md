# Final specification readiness review — 2026-12-07

Formal review of the v0.1.0 and v0.2.0 specifications against KUANG/11 Plugin Specification Guidelines 0.2.0, Conformance Profiles 0.2.0 and the Conformance Checklist at core `b4e0f2f9`, after the owner decisions D-03, D-04, D-10 and D-11 of 2026-12-07. Continues [architecture and feasibility](2026-12-07-architecture-feasibility.md) (commit `1547e67`).

Ground rules applied: a spike is not implementation evidence; a planned test is not a passed gate; an accepted residual risk is not a control; nothing unresolved is marked satisfied. No production code exists; no specification is frozen; no tag or release exists; the core repository was not modified.

## 1. Inputs added in this phase

| Input | Result |
|---|---|
| Core research (v0.8.0 source and contracts) | Targets become places iff their schema declares identity fields; contributed places are fixed `lifetime`; re-resolution re-enumerates and matches identity; read errors keep the last record; pins re-resolve by display name; no package configuration API; field types `bytesize`, `percent`, `duration`, `timestamp`, `enum<…>`; `mutate` risk never prompts; reads can be target providers without capabilities (core ADR-1000); `process.exec` stderr withheld; signing formats ed25519 + Sigstore, trust via `trust.yaml` |
| Spike C (evidence `spike-c-identity.txt`) | With identity `[locator]` a recreated VMID is absorbed as the same place (C1); deletion tombstones (C2); an identity-less schema is not a place (`spatial.not_enterable`) |
| v0.9.0 candidate (`bd50cfd7`) | KUANG/11 supervisor, policy, CLI host services and capability/permission contracts byte-identical to v0.8.0 — the core scope-enforcement findings are present there too |
| Confidential triage | Dossier prepared outside the repository; not filed; owner decides (§6) |

## 2. Owner decisions and ADRs

ADR-0016 accepted (D-11). New: ADR-0017 (baselines and release sequencing), ADR-0018 (signing and verification, D-04), ADR-0019 (crypto provider), ADR-0020 (no host place identity in v0.1), ADR-0021 (configuration layout), ADR-0022 (network permission model). D-03 recorded in [TEST-LAB](../TEST-LAB.md); D-10 recorded as gate F-G15.

## 3. Core dependency classification (HTTPS-only scope)

| Class | Entries |
|---|---|
| Development blockers (v0.1.0) | none |
| Specification blockers (v0.1.0) | none |
| Integration blockers (conditional) | C-12 via O-10: if two exact network grants cannot coexist, real-host multi-instance tests (F-G02) are blocked |
| Public release blockers | C-07 (core `network.connect` scope enforcement; confidential triage) — needs a stable core release that resolves it |
| Non-blocking architectural debt (accepted residual risks, not controls) | C-04 token in component memory; C-05 TLS in plugin; C-06 method/route enforcement in plugin; C-09 no host coverage metadata; C-11 no shared conformance suite; C-13 close-after-completion quarantine (plugin avoids it) |
| Resolved by design | C-14 (reads are target providers, no risk declaration); C-08 for v0.1 (identity-less schemas, ADR-0020) |
| Deferred backend dependencies | C-01, C-02, C-03 (and C-10 for child processes) |
| v0.2.0 blockers | C-08 (spec and development), O-06 |

Details: [DEPENDENCIES](../DEPENDENCIES.md) §0.

## 4. Identity assessment

- **v0.1.0:** With identity fields, core's fixed `lifetime` tier would assert continuity across VMID reuse (Spike C1) and pins would re-resolve by name. Core offers a supported way to avoid any claim: identity-less schemas, whose records are values, not places (Spike C, core source). v0.1 adopts it (ADR-0020); native locators remain inspectable fields with `identity_assurance: locator-only`. No alternative identity system is introduced. **C-08 is not a v0.1.0 blocker.** Recorded SHOULD deviation SD-01 (external-system-provider §11.2).
- **v0.2.0:** Places are required, so identity fields are required, so the unsupported guarantee returns; no v0.1/v0.2 route yields a generation discriminator for every family; name-based pin rebinding is a core behaviour. **v0.2.0 is blocked** until core supports observation-tier contributed places (or an equivalent supported safeguard).

## 5. Pre-implementation checklist (§A), v0.1.0 — item by item

| Item | Requirement | State | Evidence / reason |
|---|---|---|---|
| A01 | Product intent, workflows, non-goals and release scope coherent; a wrapper alone is not the rationale (PSG-001–002) | **Met** | PS §1–2; ROADMAP; SPEC status (scope, exclusions) |
| A02 | Core/plugin/external boundaries and contracts mapped to pinned sources; profiles justified (PSG-003–005) | **Met** | PS §3–4 contract map with availability; DEPENDENCIES; profiles PVD only, exclusions justified |
| A03 | Command semantics, typed schemas, namespacing, discovery, composition (PSG-010–017) | **Met (specification)** | SPEC F01, F07, F11, Appendix A (types, units, nullability, sources), Appendix B (registration); open verification O-12 at implementation |
| A04 | Context, provenance, identity, coverage, spatial/temporal, unknown states (PSG-020–024) | **Met** | F02, F05 (ADR-0020), F07 (coverage, partial, empty, SD-03), F09; spatial N/A for v0.1 by design |
| A05 | Every operation's effects; refusal behaviour (PSG-030–034) | **Met** | PS §9 effect matrix; ADR-0010; F08; no change operations |
| A06 | Threat model, direct/mediated access, credential ownership, scopes, upstream role, egress, audit, trust, real guarantees (PSG-040–047) | **Met** | SECURITY threat model T-01–T-13, enforcement matrix, credential lifecycle, classification; ADR-0007/0018/0022; residual risks named as risks, not controls |
| A07 | Lifecycle, dependencies, errors, budgets, presentation, compatibility (PSG-050–056) | **Met** | F01, F02/ADR-0021, F08, F10, PS §14, COMPATIBILITY/ADR-0017 |
| A08 | Automation/AI limits; no future core capability represented as available (PSG-060–062) | **Met** | F16; PS §15; ADR-0017 "no assumption of future capabilities" |
| A09 | Every applicable guideline/profile ID traced to acceptance evidence; N/A justified (PSG-070–072) | **Met (traceability)** | COVERAGE: 46 PSG + 6 PVD rows, 20 invariants; evidence states NOT RUN |
| A10 | Release slices, blockers, ADRs, migration, revision policy (PSG-073–074) | **Met** | ROADMAP; ADR index; PS §19–20; HISTORY |
| A11 | Profile requirements (PVD-01–06) covered by designs and tests | **Met** | COVERAGE PVD rows; PVD-03 N/A for v0.1 (justified) |
| A12 | Mandatory dependencies and decisions resolved for the release or removed from scope; no core contract silently overridden | **Met for specification**, release-gated | D-03/D-04/D-10/D-11 decided; local/remote backends removed from scope (Appendix D); C-07 assigned to the release gate F-G15 via ADR-0017; deviations SD-01/SD-03 recorded, none silent |

**Checklist decision (§A): READY for owner approval of the freeze.** It is not yet "frozen"; freezing is the owner's act.

v0.2.0 §A: A01–A03, A05, A07, A08, A10 met or carried from the cross-release design; **A04, A09 (S-gates), A11 (PVD-03) and A12 not met** (C-08, O-06). **Decision: BLOCKED.**

## 6. Confidential security triage — recommendations

1. File the dossier (outside this repository, prepared for the owner) through core's **private vulnerability reporting**, which is enabled on `godspeed-you/ono-sendai`, or as a draft security advisory there; the owner decides.
2. **Triage before tagging core v0.9.0:** the findings are present in the v0.9.0 candidate; at least the scope-key finding plausibly warrants blocking or amending v0.9.0 rather than waiting for the planned hardening release. This is reported explicitly for the owner's decision.
3. Disclosure state: observation-level descriptions were committed to this public repository before confidential handling was requested (commits `944be0e`, `1547e67`). This phase added no further detail publicly and reduced the public ledger entry to a reference. Removing the earlier text from history would need a history rewrite and force-push, which only the owner can authorize; deleting it from the current tree would not remove it from history.
4. Until a stable core resolves the findings: this package never relies on an install-time network grant and documents exact host+port grants (ADR-0022); this mitigates exposure for this package only and is not a core boundary.

## 7. Readiness verdicts

| Dimension | v0.1.0 | v0.2.0 |
|---|---|---|
| Specification completeness | **Complete — final candidate**; open verifications O-10/O-12 cannot change normative scope (an adverse O-10 result blocks a test, not the spec) | **Incomplete / BLOCKED** (C-08, O-06) |
| Development readiness | **Ready once the owner freezes SPEC and ACCEPTANCE**; not before | Not ready |
| Implementation conformance | **NOT DEMONSTRATED** (no implementation) | NOT DEMONSTRATED |
| Integration readiness | **NOT READY**: no implementation; lab not provisioned (D-03 executes later); O-10 pending | NOT READY |
| Public release readiness | **NOT READY / BLOCKED**: C-07 core fix in a stable release, release-baseline re-run, D-04 signing infrastructure, D-10 reporting enabled, all gates PASS | BLOCKED |

## 8. Freeze recommendation

- **v0.1.0: recommend freezing** `docs/specs/v0.1.0-foundation/SPEC.md` and `ACCEPTANCE.md` as they stand, after owner review. Freezing records their SHA-256 in STATE and requires owner approval for any amendment (an amendment is expected only if O-10/O-12 or the first lab run contradict a stated fact).
- **v0.2.0: do not freeze** — blocked on core identity semantics.

## 9. Remaining owner decisions

| ID | Decision |
|---|---|
| FREEZE-0.1 | Approve and freeze the v0.1.0 specification and acceptance matrix |
| SEC-TRIAGE | File the confidential findings with core; decide disclosure, v0.9.0 impact, and whether to rewrite this repository's history |
| LAB | Provision the dedicated PVE 8.x/9.x lab per TEST-LAB (or authorize someone to); record versions |
| RELEASE-BASELINE | Later: choose the stable core release for public release (ADR-0017) |
| SIGNING-SETUP | Later: create the release workflow identity and ed25519 key (ADR-0018) |
| D-10-ENABLE | Before the first public release: enable private vulnerability reporting on this repository |
| D-06 | Optional machine-specific resource limits for implementation |
