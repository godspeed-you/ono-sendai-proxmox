# v0.1.0 evidence

Two baselines (ADR-0017, ADR-0023). The **integration-candidate hardening and CI** section below is current; the release-baseline section and the development-baseline section that follow are kept as recorded. None is a release: no live Proxmox test has run.

## Integration candidate hardening and CI — Ono v0.9.1 (2026-12-08)

| Item | Value |
|---|---|
| Revision tested | local gate: `0066952f4ad64575aa7426e22fcf5dfed660f01e` with uncommitted documentation only (`gate-ci-candidate/working-tree-at-run.txt`); CI: run [48165634029](https://github.com/godspeed-you/ono-sendai-proxmox/actions/runs/48165634029) on `0066952`, and run 48163571668 on `b653468` (before the path remapping) |
| Ono runtime | 0.9.1 release (`ono_0.9.1_amd64.deb`, Sigstore and provenance verified in every run), binary sha256 `ed847347…e746` |
| Core test host | `ono-kuang-testhost` at tag `v0.9.1` (`16037606`), `tests/contract/` (own lockfile) |
| Component | sha256 `0bbe80f459bd79b9e1a2132e912c04624632386fccbc7bb61744de9b5a9ec003`, 1,499,505 bytes — identical in the local gate (two clean target dirs), in CI (GitHub-hosted runner) and in a build from a different checkout path and `CARGO_HOME`; no builder path embedded |
| Proxmox | **none contacted**; local fixture servers only |
| Local command | `cargo clean`; `scripts/gate.sh docs/evidence/v0.1.0/gate-ci-candidate` — all 15 stages and `evidence-sanitized` PASS (53 native tests, 15/15 real cases, 6/6 signing, 8/8 contract, C-17 probe as recorded) |
| CI | `.github/workflows/ci.yml`: static, build, runtime and summary jobs all `success` in both runs; sanitized copies in `ci-run-48165634029/`; the summary states "Acceptance coverage: not complete" |

New in this run:

- **Contract tier (first run).** c01 load under the `wasm` tier, five targets, no commands, handshake = on-disk contributions, no file or network use at load; c02 exact grant → typed records over TLS, GET only, audit `network.connect` success, canary absent from audit and logs; c03 no grant → `permission.required`, zero connections; c04 other port, other host and a hosts-only grant refused by the broker with zero connections; c05 JIT consent asks once with exact `hosts`/`ports` scope, a refusal connects nowhere; c06 file reads only below `.config/ono-proxmox/`; c07 cancelling a stalled read ends it promptly; c08 a 12 MB answer under a 16 MiB `memory_max` stops the component (`runtime.trap`), the host survives, a fresh load answers.
- **Hardening tests (native).** Nesting at the depth limit, 62 / 10k / 1M levels refused as too deep, brackets inside strings accepted; truncated, trailing-garbage, NaN, invalid UTF-8, lone surrogate, empty and HTML bodies → `InvalidJson`, no records; truncated Content-Length and chunked bodies, oversized chunks; 100,000-row inventory read completely; token secret only in the request, error bodies echoing it never reach errors; hostile text (ANSI/OSC 8, NUL, bidi, zero-width, path-like, 1 MiB) passed through unchanged, never used as route or path.
- **Real tier R14/R15.** R14: 96,000 rows / 15.38 MiB read within `memory_max` (114.1 MB); a > 16 MiB answer refused, package stays loaded. R15 (F-G01 crash isolation): a variant with `memory_max: 16MiB` traps on a large answer; `get process` keeps working; the package refuses reads until `load plugin`, then answers (C-18).
- **C-17 probe.** `min-version-0.8.0.json`, `min-version-0.9.0.json`: older hosts install and run the package; downgrade keeps answering; unknown `compatibility` field refused by all hosts; `ono_language: ">=99"` accepted by all; `kuang_api: ">=11.4 <12"` refused by all. `c17_minimum_version_enforceable: false`, no change from the recorded behaviour.
- **Builder independence.** CI run 48163571668 built `09456ca5…` while the local build gave `6e6dd93a…`: rustc embedded `$CARGO_HOME` source paths (a home directory) in panic locations. Fixed in `0066952` (`scripts/env.sh` remaps them; the repro stage fails on an embedded home path). Earlier recorded component digests are builder-specific; component code is unchanged. The test tool `kuang-sign` (built from core) still differs between machines for the same reason; it is not a deliverable.

| Gate | Result | Status |
|---|---|---|
| F-G00 | as release baseline | **PASS** (review) |
| F-G01 | contract PASS (c01, c06, c08); real PASS (R01, R15) | **PASS** (release baseline) |
| F-G02 | fixture and real PASS; C-12 unchanged (integration and release blocker, D-13); live BLOCKED | **BLOCKED** (C-12, lab) |
| F-G03 | fixture and real PASS; contract c02/c04 PASS; live BLOCKED | **BLOCKED** (lab) |
| F-G04 | contract PASS (c02–c06); real PASS (R07, R08); live BLOCKED | **BLOCKED** (lab) |
| F-G05 | unit/fixture/real PASS; live BLOCKED | **BLOCKED** (lab) |
| F-G06 | fixture/real PASS, hardening tests PASS; live BLOCKED | **BLOCKED** (lab) |
| F-G07 | fixture/real PASS | **PASS** |
| F-G08 | 10,000 rows 0.907 / 0.931 / 0.938 s locally, 0.510 / 0.519 / 0.506 s on CI (incl. ono start-up); 9.4 MB component memory; 15.38 MiB answer at 114.1 MB; cancellation (fixture, contract c07); **TCP connect ≤ 5 s not enforceable** (C-15, D-12: kept) | **FAIL** (C-15) |
| F-G09 | real PASS (R13); live BLOCKED | **BLOCKED** (lab) |
| F-G10 | live only | **BLOCKED** (lab) |
| F-G11 | CI tier PASS (two runs, pinned actions and tools, verified Ono release, ephemeral signing S01–S06); real PASS | **PASS** |
| F-G12 | gate set re-run on the release baseline incl. contract and CI; open: F-G08 FAIL, lab, C-12/C-15/C-17 | **BLOCKED** |
| F-G13 | unit/real PASS | **PASS** |
| F-G14 | fixture/real PASS, hardening tests PASS; live BLOCKED | **BLOCKED** (lab) |
| F-G15 | release entries C-12, C-15, C-17 unresolved by core; D-04, D-10, authorization | **BLOCKED** |

Measurements (identified machine: 4 CPUs i7-6600U, 19 GiB RAM, Linux 7.0, ZFS): full gate from clean target directories 13 min 40 s wall, 1.64 GB peak RSS (now including the contract tier's wasmtime build and the C-17 probe); CI: 6–7 min wall per run on 4-CPU GitHub-hosted runners. Resources in `gate-ci-candidate/resources.log`.

## Release baseline — Ono v0.9.1 (2026-12-08)

| Item | Value |
|---|---|
| Implementation revision tested | `2fa46a487ac2dc1b7dbccf170336e5839597b56f` (code unchanged since `69ded40` except the SDK pin `ac37adf`) |
| Ono runtime | 0.9.1 release binary from `ono_0.9.1_amd64.deb` (verified, `gate-release-baseline/core-release-verification.txt`), binary sha256 `ed847347…e746`, its `kuang-compile` beside it; isolated HOME per test, never installed system-wide |
| Core/SDK | `160376064d16073845bc694bbb4cd8dcd3d3b43e` = tag `v0.9.1` (git rev in `Cargo.lock`) |
| Component | sha256 `6e6dd93a99457192880f93423f6eed7809c3174d6b1df1b01b9ae52df12dc762`, 1,501,089 bytes (`gate-release-baseline/artifact.sha256`) |
| Toolchain | Rust 1.95.0, wasm32-wasip2, wasi-sdk 34.0 (sha256 `b761e3a0…84b2c4`) |
| Proxmox | **none contacted**; local fixture servers only |
| Gate command | `cargo clean` then `ONO=<deb>/usr/bin/ono KUANG_SIGN=… scripts/gate.sh docs/evidence/v0.1.0/gate-release-baseline` — all 10 stages PASS (42 native tests, 13/13 real-host cases, 6/6 signing cases) |

| Gate | Release-baseline result | Status |
|---|---|---|
| F-G00 | Freeze checksums verified; pins and contract digests at `16037606` recorded; plugin guidelines unchanged since `b4e0f2f9`; DEPENDENCIES current; core artifacts verified with cosign against the release workflow identity for `refs/tags/v0.9.1`, deb digest in `SHA256SUMS` and signed provenance (O-07 done) | **PASS** (review) |
| F-G01 | real PASS (R01); contract NOT RUN | **NOT RUN** (contract tier) |
| F-G02 | fixture and real PASS (R02–R04); O-10 re-run: grants still replace each other (C-12 unchanged); live BLOCKED | **BLOCKED** (C-12, lab) |
| F-G03 | fixture and real PASS (R05, R06, broker refuses other hosts and ports); contract NOT RUN; live BLOCKED | **BLOCKED** (lab) |
| F-G04 | real PASS (R07, R08); contract NOT RUN; live BLOCKED | **BLOCKED** (lab) |
| F-G05 | unit/fixture/real PASS (R09); O-12 re-run PASS; live BLOCKED | **BLOCKED** (lab) |
| F-G06 | fixture/real PASS (R10, R11); live BLOCKED | **BLOCKED** (lab) |
| F-G07 | fixture/real PASS (R11) | **PASS** (release baseline) |
| F-G08 | all budgets met except TCP connect ≤ 5 s: the host's `network.connect` timeout is still 10 s in v0.9.1 (C-15); 10,000 rows 0.93 s ×3 incl. start-up, 2 requests, 8.9 MiB component memory; 15.38 MiB answer processed (114.1 MB of 128 MiB); > 16 MiB refused cleanly, package stays loaded | **FAIL** (C-15, D-12) |
| F-G09 | real PASS (R13); live BLOCKED | **BLOCKED** (lab) |
| F-G10 | live only | **BLOCKED** (lab) |
| F-G11 | all local checks and signing PASS; CI tier NOT RUN | **NOT RUN** (CI tier, D-14) |
| F-G12 | gate set re-run on the release baseline: done (this section); open: F-G08 FAIL, lab, contract and CI tiers | **BLOCKED** |
| F-G13 | unit/real PASS (R02) | **PASS** (release baseline) |
| F-G14 | fixture/real PASS (R09); live BLOCKED | **BLOCKED** (lab) |
| F-G15 | C-07 resolved by the release baseline; open: D-04 signing setup, D-10 reporting, D-12, authorization | **BLOCKED** |

Phase A re-run on v0.9.1 (`phase-a-release-baseline/`): O-12 PASS as before. O-10 negative as before: a second grant replaces the first. On v0.9.1 the interactive consent reads a line, not a key (`tests/real/phase_a_o10_jit.py` now sends Enter); an unrecognized answer is recorded as a session-wide **deny** (fail-closed).

Measurements (same machine as below): gate from a clean target directory 6 min 55 s wall, 1.64 GB peak RSS; resources in `gate-release-baseline/resources.log`.

# Development baseline — Ono v0.8.0 (2026-12-07)

Integration-candidate evidence for the frozen v0.1.0 specification (`docs/specs/v0.1.0-foundation/FREEZE.md`). **This is not release evidence:** every gate must be re-run on the release baseline (ADR-0017), and no live Proxmox test has run.

| Item | Value |
|---|---|
| Implementation revision tested | `787d492b2fbbb594a228d70e52e82d8e984b72a6` (branch `implementation-v010`) |
| Ono runtime | 0.8.0 release binary (`ono_0.8.0_amd64.deb`, sha256 of the binary `ba7b0e73…7e75`), isolated HOME per test, never installed system-wide |
| Core/SDK | `f31bd7a95e224b3670977c7b2374c21736ff68e9` (git rev in `Cargo.lock`) |
| Component | `dist/proxmox/runtime/proxmox.wasm` sha256 `85547576c232bfb7127145c7c47ae389dbea05ef0a858b6392de15f361319d8e`, 1,490,836 bytes (`gate-dev-baseline/artifact.sha256`) |
| Toolchain | Rust 1.95.0, wasm32-wasip2, wasi-sdk 34.0 (sha256 `b761e3a0…84b2c4`) |
| Proxmox | **none contacted**; all API answers come from local fixture servers |

Tiers: `unit`/`fixture` = native Rust tests; `real` = real ono binary with the built package against local fixture servers (never a Proxmox claim); `contract` = core test host (not run); `live` = lab PVE (not provisioned).

## Gate results

| Gate | Tier results | Status | Evidence |
|---|---|---|---|
| F-G00 | Freeze checksums verified (`spec-freeze.log`); pins and traceability recorded; release baseline not chosen; core artifact Sigstore verification (O-07) not done | **BLOCKED** (release baseline, O-07) | `gate-dev-baseline/spec-freeze.log`, `docs/specs/v0.1.0-foundation/FREEZE.md` |
| F-G01 | real PASS (R01: manifest accepted, `wasm` tier, five targets and no commands, disk/handshake agree, install/load made no request and no file or network use, unrelated commands work); component crash isolation observed (see below); contract NOT RUN | **NOT RUN** (contract tier) | `real/results.json` R01, `large-answer.jsonl` |
| F-G02 | fixture PASS (config, selection); real PASS (R02, R03; R04 two instances distinct by `instance`/`locator` with sequential grants); coexisting grants for two endpoints impossible on v0.8.0 (O-10, C-12); live BLOCKED | **BLOCKED** (core C-12; lab) | `real/results.json` R02–R04, `phase-a/o10-*.txt` |
| F-G03 | fixture PASS (14 native TLS/HTTP tests); real PASS (R05 TLS refusals with zero requests reaching the server, R06 request capture GET-only/allowlist/no redirect/broker host and port refusal); contract NOT RUN; live BLOCKED | **BLOCKED** (lab) | `test.log`, `real/results.json` R05, R06 |
| F-G04 | real PASS (R07 no network grant after install, exact grant required, files limited to the three paths, revocation; R08 malformed/rotated/deleted token, canary absent everywhere); contract NOT RUN; live BLOCKED | **BLOCKED** (lab) | `real/results.json` R07, R08 |
| F-G05 | unit/fixture PASS; real PASS (R09 types via unit comparisons and `type`, null vs 0, templates, LXC vs QEMU, identity-less, `enter` refused with `spatial.not_enterable`); live BLOCKED | **BLOCKED** (lab) | `test.log`, `real/results.json` R09 |
| F-G06 | fixture PASS; real PASS (R10 every F08 condition with its code and request count; R11 partial/inconclusive, empty visibility, denied cluster status); live BLOCKED | **BLOCKED** (lab) | `real/results.json` R10, R11 |
| F-G07 | fixture PASS; real PASS (R11 fresh reads, failed read emits nothing) | **PASS** (development baseline) | `real/results.json` R11 |
| F-G08 | fixture PASS (deadlines, cancellation ≤ 1 s, retries, size ceilings); real: 10,000 rows in 1.25 s ×3 incl. ono start-up, 2 requests per invocation, 19.7 MiB component memory; 96,000-row/15.4 MiB answer processed (114 MB of 128 MiB); >16 MiB refused cleanly. **TCP connect ≤ 5 s cannot be enforced by the plugin**: `network.connect` is a blocking host call whose own timeout is 10 s (core `kuang_services.rs`); not dynamically reproduced (would need a black-holed address) | **FAIL** (connect budget; conflict with frozen F10 reported to the owner) | `test.log`, `real/results.json` R12, `large-answer.jsonl` |
| F-G09 | real PASS (R13: every documented example runs against fixtures); live BLOCKED | **BLOCKED** (lab) | `real/results.json` R13 |
| F-G10 | live only | **BLOCKED** (lab not provisioned) | — |
| F-G11 | fmt, clippy (`-D warnings`), 42 native tests, `cargo deny` (licenses, sources, bans, advisories with one justified exception), `cargo audit`, `serde_json >= 1.0.157`, pinned wasi-sdk digest, reproducible build (two clean target directories → identical sha256), signing S01–S06 with ephemeral keys (valid, unenrolled `unknown`, tampered refused, wrong key not trusted, revoked blocks install, remove) — all PASS; CI tier NOT RUN (no CI workflow); catalog-digest integrity path not exercised | **NOT RUN** (CI tier) | `fmt.log`, `clippy.log`, `test.log`, `deny.log`, `audit.log`, `lockfile.log`, `build.log`, `signing/signing.json` |
| F-G12 | needs the release baseline and a release candidate | **BLOCKED** | — |
| F-G13 | unit PASS (identical records through the backend interface; https-api only); real PASS (R02 deferred backends refused at validation, no fallback) | **PASS** (development baseline) | `test.log`, `real/results.json` R02 |
| F-G14 | fixture PASS; real PASS (R09 hostile name with ANSI escape and instruction-like text passed through unchanged; no option, route, host or file derived from provider text); live BLOCKED | **BLOCKED** (lab) | `real/results.json` R09 |
| F-G15 | public release gate | **BLOCKED** (C-07 core fix in a stable release; D-04 signing setup; D-10 reporting; not authorized) | — |

No gate was weakened; a PASS here is a development-baseline PASS only.

## Phase A

| Check | Result | Evidence |
|---|---|---|
| O-12 identity-less schema with on-disk contributions answered through `get <target>` | **Resolved — PASS**: typed records over TLS; `enter` refused (`spatial.not_enterable`); `help get` lists the five targets; target risk shown as `read` | `phase-a/o12.txt` |
| O-10 coexisting exact network grants for two endpoints | **Resolved — negative**: a second `grant capability`, a multi-value `set permission` and a second interactive "always" consent each **replace** the previous grant; only the last endpoint stays usable. Sequential re-granting works. Per SPEC Appendix C this blocks the real/live multi-instance witness of F-G02 (core C-12); it does not change the specification | `phase-a/o10-explicit-grants.txt`, `phase-a/o10-jit-consent.txt` |

## Other observations

- **Crash isolation (F-G01 witness, observed during development).** Before element-wise streaming was introduced, a valid 15.4 MiB answer drove the component to its 128 MiB `memory_max` (`runtime.memory_limit`, "allocated 123928576 bytes of its 134217728 byte ceiling"). The session continued, `get process` worked, and the package reloaded (`state: loaded`, `restart_count: 0`). The same input now succeeds (`large-answer.jsonl`). The observation was made on component `51feace9…` (not retained); it is recorded as an observation, not as a gate PASS.
- **Plugin state `degraded`** with reason "network.connect not granted (default)" until an endpoint is granted — the intended consequence of ADR-0022.
- **Core vocabulary:** an operator-enrolled key is reported as `trust: user-trusted`, an installed package as `trust: verified`; path-installed packages have `integrity: unknown` until a catalog digest is used.

## Measurements (identified machine: 4 CPUs i7-6600U, 19 GiB RAM, Linux 7.0, ZFS)

| Measurement | Value |
|---|---|
| Gate (warm, all stages) | 40.75 s wall, 95 MB peak RSS (`/usr/bin/time -v`) |
| Cold wasm release build (3 jobs, separate target dir) | 59.7 s wall, 513 MB peak RSS, 106 MB target dir |
| Workspace target dir (native debug + wasm release) | 1.7 GB |
| Component size | 1,490,836 bytes |
| 10,000-row inventory, real host | 1.248 / 1.249 / 1.246 s per invocation incl. ono start-up; 2 requests; 19.7 MiB component memory |
| 96,000-row / 15.38 MiB answer | 16.7 s incl. start-up; 114.0 MB component memory (of 128 MiB) |
| Resources during the run | `gate-dev-baseline/resources.log` (disk floor 20 GiB never approached; ≤ 3 build jobs) |
