# v0.1.0 acceptance matrix

Status: final specification candidate, **not frozen** (2026-12-07). All rows mandatory and NOT RUN. F IDs refer to SPEC. Allowed states: PASS / FAIL / NOT RUN / BLOCKED / N/A (with rationale) / DEFERRED (outside scope only; never counts as PASS). Tests assert host-visible results. Record per row: command, environment and tier, core revision, PVE patch version (live rows), candidate SHA, evidence file, status.

**Tiers** ([TESTING](../../TESTING.md), [TEST-LAB](../../TEST-LAB.md)): `unit` and `fixture` (deterministic, no Proxmox), `contract` (core test host), `real` (real ono binary, deterministic fixtures — never a Proxmox claim), `live` (lab PVE 8.x/9.x — the only tier that proves Proxmox behaviour). A mock or fixture never substitutes for `live`; a feasibility spike never substitutes for any row.

**Baselines** (ADR-0017): every row is first run on the development baseline (core v0.8.0) for integration readiness, then **re-run on the release baseline** for release readiness. A PASS on v0.8.0 is not a release PASS.

| Gate | Requirements | Required witness | Tier |
|---|---|---|---|
| F-G00 | F01–F16 | Owner freeze approval and frozen SHA-256 of SPEC and ACCEPTANCE; pins (core, SDK, guidelines) and contract digests; PSG/PVD/ESP traceability complete; API/ACL matrix; DEPENDENCIES current; core release artifacts verified (O-07) at the release baseline | review |
| F-G01 | F01, F13 | Manifest accepted by core; `execution_tier: wasm`; five targets with providers, no commands/verbs/relations/views; handshake equals on-disk contributions (drift test); install/load make no network request and read no file; no PVE CLI installed; component crash leaves unrelated commands working | contract + real |
| F-G02 | F02, F05, F15 | Configuration validation (format, unknown keys, duplicate id/alias, missing/unsupported backend incl. `local-pvesh`/`remote-pvesh`, bad endpoints, missing token/CA) before any I/O, errors never echo values; single-instance implicit selection named in records; multi-instance ambiguity without I/O; two instances with the same VMID and name stay distinct by `instance`/`locator`. Real multi-instance part requires O-10 | fixture + real + live |
| F-G03 | F03, F04, F12 | TLS valid with instance CA; untrusted issuer, hostname mismatch, plaintext peer refused; **no HTTP request before verification** (server-side capture); redirect not followed; only the four routes, only GET, by request capture (also with a broader token in the lab); broker refuses other hosts and ports; connection only to the configured endpoint | fixture + real + live |
| F-G04 | F04, F08, F12 | **No `network.connect` grant after `install plugin --confirm`** (`get permission proxmox`); call without grant refused; exact JIT/explicit grant works; other host/port refused; `filesystem.read` limited to the three ADR-0021 paths, other paths refused; Ono grant revocation and PVE token deletion/rotation behave per F08; canary token absent from output, errors, logs, audit, history and Ono state; malformed token file refused; non-interactive runs never prompt | contract + real + live |
| F-G05 | F05, F06 | All five schemas per Appendix A (types, units, nullability, derived-field rules); **identity list empty**; `get pve-vm … \| take 1 \| enter` refused with `spatial.not_enterable`; `identity_assurance: locator-only`; QEMU vs LXC distinct; templates flagged; zero/false/null preserved; unknown upstream status values preserved as native strings; invalid VMIDs omitted, not coerced | unit + fixture + real + live |
| F-G06 | F07, F08 | Each condition of the F08 table produces its bound code; ACL-filtered 200 and empty visible results are successful and never absence claims; omitted rows → `coverage: partial` + trailing `provider.inconclusive`; unknown row types (incl. PVE 9 `network`) do not fail or degrade valid families; version gate; `coverage` never `complete` | fixture + real + live |
| F-G07 | F09 | Fresh read after a changed fixture; failed read emits no records; `observed_at`/`source_route` present | fixture + real |
| F-G08 | F10 | Every F10 budget measured on an identified machine (3 runs, all samples); cancellation ≤ 1 s and no further request; retry rules; memory within `memory_max`; no `network.close` after completion; 10,000-row fixture | fixture + contract + real |
| F-G09 | F11 | Every documented example executes against the lab, including the error examples (ambiguous instance, TLS failure, ACL denial, unsupported version); user reference matches the registry; setup guide reproduces a working read-only token | real + live |
| F-G10 | F03, F06, F07, F12 | PVE 8.x standalone, PVE 9.x standalone and PVE 9.x two-node cluster (TEST-LAB run order); all visibility scenarios (full, partial, none, revoked, empty, unreachable); route permissions of F03 confirmed; Appendix A field semantics confirmed; PVE access logs show only GET; exact `pveversion -v` recorded | live |
| F-G11 | F13 | fmt/clippy (warnings denied)/tests; `cargo deny`, `cargo audit`, license compatibility; lockfile with `serde_json >= 1.0.157`; pinned wasi-sdk digest; ephemeral-key signing; `verify plugin` and `install plugin` for valid, tampered, wrong-key, unenrolled (`unknown`) and revoked (`untrusted`) packages; install/remove | CI + real |
| F-G12 | F14 | Docs, coverage, evidence, candidate SHA, issue disposition, DEPENDENCIES current, no unresolved mandatory failure; gate set re-run on the release baseline | review |
| F-G13 | F15 | Same fixtures through the backend interface yield Appendix A records; `backend: https-api` on every record; no default, probing, fallback or runtime switch; deferred backends refused at validation | unit + fixture + real |
| F-G14 | F16 | Hostile-content fixtures and lab objects (instruction-like names/notes, terminal escapes, oversized text) pass through as data; no option, route, host or file derived from provider text | fixture + real + live |
| F-G15 | F14 | **Public release gate:** owner authorization; release baseline core resolves every DEPENDENCIES §0 "Release" entry; D-04 public signing per ADR-0018 verified from a clean machine; D-10 private vulnerability reporting enabled on this repository | review |

Live setup uses a separate lab admin account only in the assigned disposable lab; evidence shows the plugin's calls are all GET. No requirement is waived because an environment is unavailable: the row is BLOCKED. The license is Apache-2.0 (ADR-0005).

## Appendix — deferred gates (not in the v0.1.0 scope; never PASS)

| Gate | Requirements | Witness when a future amendment activates it |
|---|---|---|
| F-G03L | DR-L01–DR-L04 | broker-enforced argv templates; `pvesh` terminated ≤ 1 s after cancel; no foreign-node proxying; no Ono-as-root, no sudo |
| F-G04L | DR-L01, DR-L03 | only the `pvesh` program grant; privileged path provided by core and approved by the owner |
