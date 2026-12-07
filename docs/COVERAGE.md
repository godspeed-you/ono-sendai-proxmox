# Coverage ledger

No implementation exists. The following are intended release scopes, not support claims.

| Family | Discovery | Graph | Live | Mutate |
|---|---|---|---|---|
| Cluster/node | v0.1 planned | v0.2 planned | future | not planned initially |
| QEMU/LXC | v0.1 planned | v0.2 planned | v0.3 candidate | v0.4 candidate |
| Storage views | v0.1 planned | v0.2 planned | future | unspecified |
| Bridge/volume references | v0.2 planned | v0.2 planned | future | unspecified |
| Tasks | future v0.3 | future | future | n/a |
| Snapshots/backups | future v0.5 | future | future | future |
| Pools/HA/firewall/SDN | unspecified | unspecified | unspecified | unspecified |
| Cross-system identity | future v0.6 | future | future | n/a |

For every acceptance ID in active spec add a row: ID, status, candidate SHA, test path/command, evidence, coverage limitations. Add separate rows mapping applicable pinned core invariant/Plugin Guideline to implementation and gate; no blanket compliance claims. Maturity per family follows actual achieved capabilities and core definitions. Unsupported is not failure if outside declared scope. All IDs currently NOT RUN.

## Guideline applicability (draft, 2026-12-07)

Initial classification against the KUANG/11 Plugin Specification Guidelines 0.2.0 and Conformance Profiles 0.2.0 (core `b4e0f2f9`), for v0.1.0 and v0.2.0. This is a specification-readiness aid, not evidence; every row is NOT RUN. "Partial" and "Gap" rows must be closed or justified at Phase A (guidelines PSG-070, checklist §A). See the [bootstrap reconciliation](reviews/2026-12-07-bootstrap-reconciliation.md).

Profiles: **PVD** applies (v0.1 Level 1, v0.2 Level 2 target). EXE does not apply: no mutation, no `process.exec`, no helper (reconsider from v0.4). ANA does not apply (no derived findings beyond PVD-governed relations). VIS does not apply (no view or lens; presentation hints reviewed under PSG-054). AUT and AIM do not apply.

| ID | Addressed in | State |
|---|---|---|
| PSG-001 | VISION | Partial: workflows named, no executable example yet |
| PSG-002 | VISION non-goals, ROADMAP, SPEC scope | Covered (draft) |
| PSG-003 | ARCHITECTURE Authority/Components, ADR-0001 | Covered (draft) |
| PSG-004 | — | Gap: no contract map, tier rationale (Q-03) |
| PSG-005 | this section | Partial: profiles classified here, not in SPEC |
| PSG-010 | F01, F07, F11 | Partial: verbs verified; `history` (Q-10); ids publisher-namespaced (Q-08) |
| PSG-011 | RESOURCE_MODEL, F06 | Partial: field types/units drafted; schema ids unbound |
| PSG-012 | F03, F06, ARCHITECTURE Read pipeline | Covered (draft): REST JSON only, no CLI parsing |
| PSG-013 | F07, F10, F11 | Partial: composition examples to be bound to real flags |
| PSG-014 | F11 | Partial: registry-driven help stated; drift test to define |
| PSG-015 | ARCHITECTURE Evidence, RESOURCE_MODEL | Covered (draft); host binding open (Q-06) |
| PSG-016 | ARCHITECTURE Identity, F05 | Partial: no schema evolution policy |
| PSG-017 | F02, F11 | Covered (draft): noninteractive, typed output |
| PSG-020 | ARCHITECTURE Instances, F02 | Covered (draft) |
| PSG-021 | v0.2 S01–S04 | Partial: map to `parent`/`roles`/`scope` (Q-09), identity tier (Q-05) |
| PSG-022 | F09, ARCHITECTURE Cache | Partial: metadata location open (Q-06) |
| PSG-023 | F07, F08, ARCHITECTURE Evidence | Covered (draft); error codes to bind (`provider.*`) |
| PSG-024 | RESOURCE_MODEL | Covered (draft) |
| PSG-030 | SECURITY, F03 | Partial: no operation/effect matrix |
| PSG-031 | — | N/A for v0.1/v0.2 (no change); applies from v0.4 |
| PSG-032 | F08, F10, TESTING budgets | Covered (draft) |
| PSG-033 | ADR-0001 (no subprocess) | N/A: no external process; to be stated in SPEC |
| PSG-034 | F04, SECURITY | Partial: degrade/refuse rules depend on Q-01/Q-02 |
| PSG-040 | SECURITY | Gap: no plugin threat model (assets, flows, entry points, residual risk) |
| PSG-041 | F04, S11 | Partial: capability list must use real ids; no "config read" capability exists |
| PSG-042 | SECURITY, ADR-0003 | Gap: enforcement level (broker vs plugin) must be stated per claim (Q-04) |
| PSG-043 | SECURITY, F04 | Gap: credential design contradicts core baseline (Q-01) |
| PSG-044 | SECURITY | Partial: data classification and retention not stated |
| PSG-045 | SECURITY, F03 privileges | Partial: PVE privileges per route to verify (D-03) |
| PSG-046 | F13, TESTING gate tooling | Partial: signing policy open (D-04) |
| PSG-047 | STATE, reconciliation §5 | Partial: dependency ledger drafted, not in SPEC |
| PSG-050 | F01, F13 | Partial: no-contact-at-install/load to test explicitly |
| PSG-051 | ARCHITECTURE Instances, F02 | Gap: persistence, migration, removal behaviour |
| PSG-052 | TESTING budgets, F10 | Covered (draft); enforced vs advisory to label |
| PSG-053 | F08, F10, F12 | Covered (draft) |
| PSG-054 | VISION principles, F09, F11 | Covered (draft) |
| PSG-055 | COMPATIBILITY | Partial: `kuang_api` range, version detection, mismatch refusal |
| PSG-056 | F11, S10 | Covered (draft) |
| PSG-060 | F02, F11 | Partial: automation statement missing |
| PSG-061 | VISION (AI-assisted operator), SECURITY untrusted text | Gap: assistant exposure statement |
| PSG-062 | — | Gap: statement that no assistant/model contract is used |
| PSG-070 | this section | Partial: draft only |
| PSG-071 | TESTING tiers | Covered (draft) |
| PSG-072 | ACCEPTANCE, STATE | Covered (draft): readiness and conformance separated |
| PSG-073 | ROADMAP, specs | Covered (draft) |
| PSG-074 | HISTORY, ADRs, STATE | Covered (draft) |
| PVD-01 | ARCHITECTURE Identity, F05, F-G02 | Covered (draft) |
| PVD-02 | F07, F09 | Partial: pagination N/A to justify; cache partitioning drafted |
| PVD-03 | v0.2 S03, S05 | Covered (draft) for v0.2; N/A for v0.1 |
| PVD-04 | F10, ROADMAP v0.3 | Partial: no watch in v0.1/v0.2, to state as N/A |
| PVD-05 | RESOURCE_MODEL, COMPATIBILITY | Covered (draft) |
| PVD-06 | SPEC target maturity | Partial: per-family maturity and §3 invariant map missing |
