# Coverage ledger

The v0.1.0 integration candidate exists (unreleased). The family table lists intended release scopes, not support claims. Feasibility spikes (2026-12-07) are not coverage evidence.

| Family | Discovery | Graph | Live | Mutate | Backends |
|---|---|---|---|---|---|
| Cluster/node | v0.1 planned (Level 1) | v0.2 blocked (C-08) | future | not planned initially | https-api (v0.1); local/remote deferred, no version |
| QEMU/LXC | v0.1 planned (Level 1) | v0.2 blocked (C-08) | v0.3 candidate | v0.4 candidate | same |
| Storage views | v0.1 planned (Level 1) | v0.2 blocked (C-08) | future | unspecified | same |
| Bridge/volume references | v0.2 planned | v0.2 planned | future | unspecified | same |
| Tasks | future v0.3 | future | future | n/a | — |
| Snapshots/backups | future v0.5 | future | future | future | — |
| Pools/HA/firewall/SDN | unspecified | unspecified | unspecified | unspecified | — |
| Cross-system identity | future v0.6 | future | future | n/a | — |

## v0.1.0 acceptance status (integration candidate on Ono v0.9.1, revision `0066952`, 2026-12-08)

Details, tiers and evidence: [docs/evidence/v0.1.0/README.md](evidence/v0.1.0/README.md) (section "Integration candidate hardening and CI"). Statuses come from the full local gate and two CI runs on the released Ono v0.9.1 (ADR-0023). A passing local or CI run is **not** complete acceptance coverage: the live tier, owner reviews and the core release blockers remain.

| Gate | Status | Reason if not PASS |
|---|---|---|
| F-G00 | PASS | — (review; core artifacts verified, O-07) |
| F-G01 | PASS | — (contract c01/c06/c08 and real R01/R15) |
| F-G02 | BLOCKED | core C-12 (integration and release blocker, D-13); lab |
| F-G03 | BLOCKED | lab (fixture, real and contract PASS) |
| F-G04 | BLOCKED | lab (contract and real PASS) |
| F-G05 | BLOCKED | lab (unit, fixture, real PASS) |
| F-G06 | BLOCKED | lab (fixture, real, hardening PASS) |
| F-G07 | PASS | — |
| F-G08 | FAIL | connect budget ≤ 5 s not enforceable (C-15; D-12 keeps F10); all other budgets met |
| F-G09 | BLOCKED | lab (real PASS) |
| F-G10 | BLOCKED | lab |
| F-G11 | PASS | — (CI tier: runs 48163571668 and 48165634029; real signing) |
| F-G12 | BLOCKED | F-G08 FAIL; lab; C-12, C-15, C-17 |
| F-G13 | PASS | — |
| F-G14 | BLOCKED | lab (fixture, real, hardening PASS) |
| F-G15 | BLOCKED | Release entries C-12, C-15, C-17 unresolved by core; D-04, D-10, authorization |

Requirement implementation (F01–F16): all implemented in code with tests, except F10's connect budget (C-15) and the coexisting multi-instance grants of F02 (core C-12; sequential re-authorization is a documented limitation, not a replacement). The minimum Ono version is documented but not enforceable (C-17).

### Hardening coverage (2026-12-08)

| Area | Tests | Tier |
|---|---|---|
| Large valid responses | 100,000-row inventory (native); 96,000 rows / 15.38 MiB within `memory_max` (R14) | fixture, real |
| Deeply nested and malformed JSON | depth limit, 62/10k/1M levels, truncated, trailing garbage, NaN, invalid UTF-8, lone surrogate, empty, HTML, duplicate member, mistyped/out-of-range VMIDs | fixture |
| Response and memory limits | > 16 MiB refused, oversized chunk refused (native, R14); component memory ceiling → `runtime.trap` (c08, R15) | fixture, contract, real |
| Partial responses | truncated Content-Length and chunked bodies; partial rows → `coverage: partial` | fixture, real |
| Cancellation and timeouts | stalled server cancelled promptly (c07); deadlines (native); connect budget not enforceable (C-15) | fixture, contract |
| Credential redaction | token only in the request; error bodies echoing the token never reach errors; canary absent from audit and logs (c02, R08) | fixture, contract, real |
| Untrusted provider text | ANSI/OSC 8, NUL, bidi, zero-width, path-like, 1 MiB texts passed through unchanged; never route or path | fixture, real |
| Session survival after component failure | unrelated commands work; recovery by `load plugin` or new session (R15, c08; C-18) | contract, real |

## Guideline and profile traceability (PSG-070)

Against KUANG/11 Plugin Specification Guidelines 0.2.0 and Conformance Profiles 0.2.0 at core `b4e0f2f9`; updated for the final v0.1.0 specification candidate (2026-12-07). Profiles: PVD applies; EXE, ANA, VIS, AUT, AIM do not apply to v0.1/v0.2 ([PLUGIN-SPECIFICATION](specs/PLUGIN-SPECIFICATION.md) §3). "Spec" = specification readiness of the row (Defined / Partial / Blocked); evidence status per gate is in the acceptance table above.

| ID | Applicability | Spec section / requirement | Release | Required evidence | Spec |
|---|---|---|---|---|---|
| PSG-001 | Applicable | PS §1; VISION | v0.1 | executed workflow examples (F-G09) | Defined |
| PSG-002 | Applicable | PS §2; ROADMAP; SPEC status lines | v0.1, v0.2 | scope matrix review (F-G00) | Defined |
| PSG-003 | Applicable | PS §4; ARCHITECTURE; ADR-0001/0006 | v0.1 | boundary review; no PVE code in core | Defined |
| PSG-004 | Applicable | PS §3 contract map; DEPENDENCIES | v0.1 | pinned contract map (F-G00) | Defined |
| PSG-005 | Applicable | PS §3 profiles | v0.1, v0.2 | profile review | Defined |
| PSG-010 | Applicable | F01, F11, ADR-0014/0015 | v0.1 | collision and registry tests (F-G01, F-G09) | Defined |
| PSG-011 | Applicable | F06 + SPEC Appendix A (types, units, nullability), ADR-0012 | v0.1 | schema registration tests (F-G05) | Defined |
| PSG-012 | Applicable | F03, F06; P-09 | v0.1 | malformed-data fixtures (F-G06) | Defined |
| PSG-013 | Applicable | F07, F10, F11 | v0.1 | executable pipelines (F-G09), cancellation (F-G08) | Defined |
| PSG-014 | Applicable | PS §6, F01, F11 | v0.1 | handshake/disk drift test (F-G01) | Defined |
| PSG-015 | Applicable | ADR-0011/0012, RESOURCE_MODEL | v0.1, v0.2 | provenance/uncertainty fixtures (F-G05, S-G05) | Defined |
| PSG-016 | Applicable | PS §5 evolution; ADR-0011, ADR-0014 | v0.1 | cross-instance identity tests (F-G02) | Defined |
| PSG-017 | Applicable | F02, F11, F16 | v0.1 | non-interactive `to json` tests (F-G09, F-G14) | Defined |
| PSG-020 | Applicable | F02, PS §7 | v0.1 | ambiguity and invalid context (F-G02) | Defined |
| PSG-021 | v0.1: N/A by design (no places, ADR-0020); v0.2: applicable | S01–S04, ADR-0015, ADR-0011 | v0.2 | S-G01, S-G03, S-G04; v0.1: F-G05 `spatial.not_enterable` | v0.1 Defined (N/A justified); v0.2 Blocked — C-08 |
| PSG-022 | Applicable | F09, PS §8 | v0.1 | freshness fixtures (F-G07) | Defined |
| PSG-023 | Applicable | F07, F08, PS §12 | v0.1 | denial/partial/malformed (F-G06) | Defined |
| PSG-024 | Applicable | RESOURCE_MODEL native fields; S05 | v0.1, v0.2 | native field and derivation examples | Defined |
| PSG-030 | Applicable | PS §9 effect matrix; ADR-0010 | v0.1 | read-side-effect checks (F-G03) | Defined |
| PSG-031 | N/A v0.1/v0.2 | no change operations | v0.4+ | — | N/A (justified) |
| PSG-032 | Applicable | PS §9 timeouts/retry; F08, F10 | v0.1 | timeout/retry tests (F-G06, F-G08) | Defined |
| PSG-033 | N/A for v0.1 (no external program; https-api only) | v0.1 SPEC Appendix D for deferred backends | deferred | — | N/A (justified) |
| PSG-034 | Applicable | PS §9; F04; DEPENDENCIES safe behaviour | v0.1 | denial and unavailable-service tests (F-G04) | Defined |
| PSG-040 | Applicable | SECURITY threat model | v0.1 | threat model review (F-G00) | Defined |
| PSG-041 | Applicable | PS §10 permission table; F04 | v0.1 | default-deny, revoke, out-of-scope (F-G03, F-G04) | Defined |
| PSG-042 | Applicable | SECURITY enforcement matrix; ADR-0009/0010 | v0.1 | tier tests, operator warning | Defined |
| PSG-043 | Applicable | ADR-0007; SECURITY lifecycle | v0.1 | canary and leak tests (F-G04) | Defined (no mediation claimed) |
| PSG-044 | Applicable | SECURITY data classification; F16 | v0.1 | sensitive-data and untrusted-content fixtures (F-G14) | Defined |
| PSG-045 | Applicable | SECURITY lifecycle; F03 route permissions | v0.1 | live restricted-ACL tests (F-G10) | Defined |
| PSG-046 | Applicable | F13; ADR-0018; PS §16 | v0.1 | tamper/refusal tests (F-G11), public signing (F-G15) | Defined |
| PSG-047 | Applicable | DEPENDENCIES; PS §19 | v0.1, v0.2 | dependency ledger review | Defined |
| PSG-050 | Applicable | F01, PS §11 | v0.1 | clean-state lifecycle, no contact at install/load (F-G01) | Defined |
| PSG-051 | Applicable | F02; ADR-0021; PS §11 | v0.1 | invalid config, upgrade (F-G02, F-G11) | Defined |
| PSG-052 | Applicable | TESTING budgets; PS §13 | v0.1 | measured budgets (F-G08) | Defined |
| PSG-053 | Applicable | F08, F10, PS §12 | v0.1 | crash/malformed/exhaustion (F-G01, F-G08) | Defined |
| PSG-054 | Applicable | PS §14 | v0.1 | executed display and serialization (F-G09) | Defined |
| PSG-055 | Applicable | COMPATIBILITY; ADR-0017; F03 version gate; PS §16 | v0.1 | mismatched-version refusal (F-G06), release-baseline re-run (F-G12) | Defined (tested matrix recorded at F-G10) |
| PSG-056 | Applicable | F11; PS §16 | v0.1 | documentation review, example tests (F-G09) | Defined |
| PSG-060 | Applicable | F16; PS §15 | v0.1 | non-interactive refusal without approval | Defined |
| PSG-061 | Applicable | F16; SECURITY | v0.1 | injection-resistance fixture (F-G14) | Defined |
| PSG-062 | Applicable (statement) | PS §15 | v0.1 | contract mapping review | Defined |
| PSG-070 | Applicable | this table | v0.1, v0.2 | completed matrix | Defined |
| PSG-071 | Applicable | TESTING tiers | v0.1 | fixtures, real host, live | Defined |
| PSG-072 | Applicable | ACCEPTANCE (tiers, baselines, F-G15); final readiness review | v0.1 | gate report | Defined |
| PSG-073 | Applicable | ROADMAP; PS §18 | v0.1 | release plan | Defined |
| PSG-074 | Applicable | HISTORY, ADRs, PS §19–20 | v0.1 | changelog, ADR references | Defined |
| PVD-01 | Applicable | ADR-0011, ADR-0014, ADR-0020, F02, F05 (native locators as fields; no host identity in v0.1) | v0.1 | same VMID/name across instances (F-G02); not enterable (F-G05) | Defined |
| PVD-02 | Applicable | F07, F09, PS §8 | v0.1 | empty/denied/partial/stale (F-G06, F-G07) | Defined |
| PVD-03 | v0.1: N/A (no relations or places); v0.2: applicable | S03, S05, ADR-0015 | v0.2 | navigation and cross-scope negatives | v0.2 Blocked — C-08 |
| PVD-04 | Applicable | F10; no watch (N/A justified for v0.1/v0.2) | v0.1 | throttling and cancellation (F-G06, F-G08) | Defined |
| PVD-05 | Applicable | SPEC Appendix A; COMPATIBILITY; TEST-LAB | v0.1 | schema and PVE version evidence (F-G10) | Defined (evidence at F-G10) |
| PVD-06 | Applicable | invariant map below; maturity table above | v0.1 | traceability review | Defined |

## External System Provider invariant mapping (PVD-06)

`docs/architecture/external-system-provider.md` §3 at core `v0.8.0`. Declared maturity: v0.1 Level 1 for cluster/node/VM/CT/storage; v0.2 Level 2 target for the same plus volume/bridge references, only if S-G gates pass; mutation Level 0 / unsupported.

| # | Invariant | Where addressed | Gate |
|---|---|---|---|
| 1 | Host language remains canonical | F01, F11, ADR-0015 (no verbs) | F-G01, F-G09 |
| 2 | Native identity survives | F05: native locators as inspectable fields; no host identity claimed (ADR-0020) | F-G05 |
| 3 | No invented structure | F03, F06 (JSON API only, P-09) | F-G06 |
| 4 | No invented topology | S03, S05, ADR-0012 evidence fields | S-G03, S-G05 |
| 5 | No invented availability | F07, F08 | F-G06 |
| 6 | No invented freshness | F09 | F-G07 |
| 7 | No secret leakage | ADR-0007, F08, F12 | F-G04 |
| 8 | No silent scope widening | F02, F03 (configured origin only), F04/ADR-0022 (exact grants), F15 | F-G02, F-G03, F-G04, F-G13 |
| 9 | No hidden mutation | ADR-0010, F12 | F-G03, F-G10 |
| 10 | Actions are explicit | no actions in v0.1/v0.2 | F-G01 (manifest review) |
| 11 | Partial results remain partial | F07 | F-G06 |
| 12 | Backpressure is host-compatible | F10 | F-G08 |
| 13 | Provider failure is isolated | F01 (T2) | F-G01 |
| 14 | Capabilities precede privilege | F04, ADR-0010 | F-G03, F-G04 |
| 15 | Provider code cannot forge host provenance | ADR-0012 (fields beside host stamp) | F-G05 |
| 16 | Provider-native semantics remain reachable | RESOURCE_MODEL native fields | F-G05 |
| 17 | Unknown is representable | F06 | F-G05, F-G06 |
| 18 | Context remains visible | F02, ADR-0015 scope dimensions | F-G02, S-G01 |
| 19 | Generated docs come from contracts | F01, F11 | F-G01, F-G09 |
| 20 | A read-only provider can be complete | ROADMAP, PS §2 | F-G12, F-G15 |
