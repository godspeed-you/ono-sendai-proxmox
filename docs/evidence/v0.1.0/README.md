# v0.1.0 evidence — development baseline (Ono v0.8.0)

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
