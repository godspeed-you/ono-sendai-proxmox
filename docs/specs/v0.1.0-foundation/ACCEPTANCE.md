# v0.1.0 acceptance matrix

Status: reconciled draft, not frozen (2026-12-07). All rows mandatory and initially NOT RUN. F IDs refer to SPEC. Tests assert host-visible results, not internal enums. Record individual test command, candidate SHA, evidence file, status (PASS / FAIL / NOT RUN / BLOCKED / N/A / DEFERRED). Tiers in TESTING.

**Conditional rows.** A row marked **[https-api]** or **[local-pvesh]** is mandatory when that backend is in the release scope (STATE D-11). For a backend outside the scope it is `N/A` citing D-11 — never PASS. The feasibility spikes of 2026-12-07 are not acceptance evidence for any row.

| Gate | Requirements | Required witness | Tier |
|---|---|---|---|
| F-G00 | F01–F16 | Pinned ABI/SDK/guidelines (ADR-0013), contract map and PSG/PVD traceability complete, version/ACL matrix, owner decisions D-03 and D-11 recorded, DEPENDENCIES status for in-scope backends, frozen checksum | review/preflight |
| F-G01 | F01, F13 | Package registration/handshake as `wasm-component` (`execution_tier: wasm`); typed targets in help from on-disk contributions; install/load contact no PVE system; [https-api] no PVE CLI installed; host survives plugin failure | contract + real |
| F-G02 | F02, F05 | Two instances with the same VMID and name; ambiguity without any I/O; explicit one instance only; duplicate alias/ID invalid; missing or unsupported `backend` invalid | fixture + real |
| F-G03 | F03, F04, F12 **[https-api]** | Valid HTTPS via the configured CA; untrusted issuer, hostname mismatch, plaintext peer and redirect rejected; no HTTP request before verification; no token to a second origin; route and GET allowlist by request capture; broker refuses host and port outside scope; manifest declares explicit `ports` | fixture + contract + real |
| F-G03L | F03, F04, F12 **[local-pvesh]** | Broker refuses programs and argv outside a declared invocation; cancelled `pvesh` terminated within 1 s; no foreign-node proxying; runs without Ono as root and without sudo — requires core C-01, C-02 | contract + real + live |
| F-G04 | F04, F08, F12 **[https-api]** | Denied/revoked `network.connect` and `filesystem.read` grants on the real host; dedicated privsep audit token; canary token absent from output, errors, logs, audit, history and Ono state; file outside scope refused; malformed token file refused; non-interactive run never prompts | contract + real |
| F-G04L | F04, F12 **[local-pvesh]** | Only the `pvesh` program grant; no network or file grants; privilege path approved by owner and provided by core | contract + real |
| F-G05 | F05, F06 | All five target schemas with ADR-0012 fields; QEMU/LXC distinct; units, zero/false, missing/null, template, unknown enums, invalid identity; `identity_assurance: locator-only` and `identity_doc` statement | unit + fixture + real |
| F-G06 | F07, F08 | ACL-filtered 200, successful visible empty, 401/403/404/429/5xx, bad JSON, missing `data`, partial rows, PVE 9 `network` rows — each distinctly represented with the bound core error codes; `coverage` never `complete` | fixture + real |
| F-G07 | F09 | Fresh read after changed fixture; failure not labelled fresh; `source_route` and `observed_at` inspectable | fixture + real |
| F-G08 | F10 | Budgets in TESTING; scale fixture; bounded cancellation, body/depth limits, no N+1, no leaked task or connection; no `network.close` after completion | fixture + contract |
| F-G09 | F11 | Documented examples execute on the real host; typed `where`/`sort`/`select`/`take` and help; ambiguity, TLS and ACL error examples | real |
| F-G10 | F03, F06, F07, F12 | Both selected PVE majors; standalone on each and clustered on one; QEMU, LXC, node, storage; restricted ACL vs full audit; route permissions as in F03 confirmed; no plugin writes | live |
| F-G11 | F13 | fmt/clippy/tests, `cargo deny`/`cargo audit`/license review (Apache-2.0 compatible), lockfile with `serde_json >= 1.0.157`, pinned wasi-sdk, signed local payload, trust refusal/tamper detection, install/remove | CI + real |
| F-G12 | F14 | Docs, coverage, evidence, candidate commit, issue disposition, DEPENDENCIES current, no unresolved mandatory failures | review |
| F-G13 | F15 | Same fixture through every in-scope backend's framing yields identical records except `backend`/`source_route`; no default, probing, fallback or runtime switch of backend; unsupported backend refused at validation | unit + fixture + real |
| F-G14 | F16 | Hostile-content fixture (instruction-like names, terminal escapes, oversized text) passes through as data; no option, route, host or file derived from provider text; non-interactive `to json` output | fixture + real |

Live setup may use a separate admin account only in the assigned disposable lab; evidence shows the plugin's calls are all GET. No requirement is waived by test environment failure. The license is established (Apache-2.0, ADR-0005); F-G11 verifies crate license metadata and dependency license compatibility. Public signing policy remains an owner decision; a package test signature is not publication.
