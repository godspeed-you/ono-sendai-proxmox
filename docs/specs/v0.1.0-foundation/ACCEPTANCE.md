# v0.1.0 acceptance matrix

All rows mandatory, initially NOT RUN. F IDs refer to SPEC. Tests must assert host-visible results, not just internal enums. Record individual test command, candidate SHA, evidence file, status. Tiers in TESTING.

| Gate | Requirements | Required witness | Tier |
|---|---|---|---|
| F-G00 | F01–F14 | pinned ABI/SDK, guideline mapping, version/ACL matrix, owner decisions and frozen checksum | review/preflight |
| F-G01 | F01,F13 | package registration/handshake, typed host targets and help; no CLI tools; host survives plugin failure | contract + real |
| F-G02 | F02,F05 | two instances same VMID/name; ambiguity without traffic; explicit one instance only; duplicate alias/ID invalid | fixture + real |
| F-G03 | F03,F04,F12 | valid HTTPS via approved CA, invalid cert/hostname/redirect rejected, no token to second origin, GET allowlist | fixture + contract |
| F-G04 | F04,F08,F12 | denied/revoked grants, separated token, no credential leakage in output/history/log/evidence; noninteractive no prompts | contract + real |
| F-G05 | F05,F06 | all five target schemas; QEMU/CT distinct; units, zero/false, missing/null, template, unknown enums, invalid identity | unit + fixture + real |
| F-G06 | F07,F08 | ACL-filtered 200, successful visible empty, 401/403/404/429/5xx, bad JSON, missing data, partial rows distinctly represented | fixture + real |
| F-G07 | F09 | fresh read after changed fixture, failure not mislabeled fresh, source and timestamps inspectable | fixture + real |
| F-G08 | F10 | budgets in TESTING; scale fixture; bounded cancellation, body/depth limits, no N+1 or leaked owned task | fixture + contract |
| F-G09 | F11 | documented examples execute actual host; typed where/sort/select/take and help; ambiguity/error examples | real |
| F-G10 | F03,F06,F07,F12 | both selected PVE majors; standalone each and cluster one; QEMU, LXC, node, storage; restricted ACL vs full audit; no plugin writes | live |
| F-G11 | F13 | fmt/clippy/tests, audit/license review, lockfile, signed local payload, trust refusal/tamper detection, install/remove | CI + real |
| F-G12 | F14 | docs, coverage, evidence, candidate commit, issue disposition, no unresolved mandatory failures | review |

Live setup may use a separate admin account only in assigned disposable lab; evidence shows plugin calls all GET. No requirement is waived by test environment failure. The license is established (Apache-2.0, ADR-0005); F-G11 verifies crate license metadata and dependency license compatibility. Public signing policy remains an owner decision; package test signature is not publication.
