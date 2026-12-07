# v0.2.0 acceptance matrix

All rows mandatory, initially NOT RUN; F gates also rerun. Record real host commands, assertions, versions, candidate SHA and evidence, not screenshots alone.

| Gate | Requirements | Required witness | Tier |
|---|---|---|---|
| S-G00 | S01,S12 | v0.1 acceptance, host ABI/identity review, independently frozen spec/checksum and decisions | review |
| S-G01 | S01,S03 | actual host enter/near/follow/leave/history, context and relation metadata; no provider parser | real |
| S-G02 | S02,S06,S07 | allowlisted GET routes, network and configured volume typed schemas; no raw config or unrelated scope | fixture + real |
| S-G03 | S03,S05 | seven relation types, direction, provenance, source fields, reverse traversal with explicit coverage | unit + real |
| S-G04 | S04 | rename/migration locator continuity; delete/recreate, denied/gap, fresh session, same ID/name across instance; old reference never silently rebinds | fixture + real |
| S-G05 | S05 | missing config privilege, hidden storage, absent bridge, partial/error response, unresolved vs current/stale; no empty success | fixture + real |
| S-G06 | S06 | QEMU slot/CT rootfs and mp grammar, unused/CD-ROM/cloud-init/bind/device/invalid; node-local same-name storage, no invented physical capacity | unit + fixture |
| S-G07 | S07 | VM and CT bridge mapping; same bridge on different nodes, malformed/missing bridge, no reachability claims | unit + fixture + real |
| S-G08 | S08 | actual external migration in approved clustered lab and stale conflicting fixture; correct new node/storage/network view, no mixed current edges | fixture + live |
| S-G09 | S09 | query budgets, reverse coverage, bounded fanout/cycle/cancel, 100 walks, no hidden cross-scope or persistent tasks | fixture + contract |
| S-G10 | S02,S04,S10 | standalone on each selected major, clustered one; VM/CT graph and restricted ACL, externally delete/recreate and verify old handle refusal | live + real |
| S-G11 | S11 | prior F gates pass, explicit grant expansion, deny/revoke and package upgrade/remove, GET-only, audit and signature | contract + real + CI |
| S-G12 | S12 | docs, coverage, candidate evidence, recorded post-0.2 review and owner decisions; no later code | review |

If migration, second major, required real host relation API, identity or other mandatory witness is unavailable, mark BLOCKED and stop release. Do not claim Level 2 from fixture-only graph.
