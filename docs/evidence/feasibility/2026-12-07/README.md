# Feasibility evidence — 2026-12-07

Disposable spikes, not release evidence. Source: `spikes/transport-feasibility/`. Runtime: the published **ono 0.8.0** release binary (tag `v0.8.0` = `f31bd7a9`), extracted, under an isolated `HOME`. Component digest `cc63c1e6…7a1` for both transcripts.

Labels: **OBSERVED** = behaviour seen in the real Ono runtime in this run. **MOCK** = the external program was the deterministic mock, not `pvesh`. **LOCAL-TLS** = the peer was the local test server, not Proxmox. **SOURCE** = read from source, not executed.

| File | Content |
|---|---|
| [environment.md](environment.md) | Host, toolchain, digests, what was and was not real |
| [spike-a-local-pvesh.txt](spike-a-local-pvesh.txt) | Spike A transcript (cases A00–A14) |
| [spike-b-https.txt](spike-b-https.txt) | Spike B transcript (cases B00–B20) |
| [spike-c-identity.txt](spike-c-identity.txt) | Spike C transcript (cases C1/C2, two schema variants) |
| [unit-tests.txt](unit-tests.txt) | Native unit tests of the shared transport-independent code |
| [cargo-audit.txt](cargo-audit.txt) | Dependency audit of the spike lockfile |
| [wasm-toolchain.md](wasm-toolchain.md) | WASM / TLS toolchain probes W-01–W-08 |
| [pve-api-source-review.md](pve-api-source-review.md) | PVE 8/9 API and `pvesh` source findings P-01–P-09 |

## Spike A — `local-pvesh` via `process.exec`, T2

| Case | Question | Result | Label |
|---|---|---|---|
| A00, A00b | Install, then grant | Install from path succeeds; `process.exec` is **not** granted by `install --confirm` (K11P JIT); an explicit `grant capability process.exec --scope programs=<one path>` is needed. A second grant for the same capability **replaces** the first. | OBSERVED |
| A01 | Tier | `execution_tier: wasm`. | OBSERVED |
| A02 | Four allowlisted paths, typed output | All four return typed records; the PVE 9 `network` row and `sdn` are counted as unknown types, a string VMID and an out-of-range VMID are invalid rows, not coerced. | OBSERVED + MOCK |
| A03 | Composition | `where`, `sort … desc`, `select`, `take` operate on the typed records. Provider-controlled text (an "IGNORE PREVIOUS INSTRUCTIONS…" name with an ANSI escape) travels as data. | OBSERVED + MOCK |
| A04, A05 | Path off the allowlist, traversal spelling | Refused by the plugin before any `process.exec`. | OBSERVED (plugin-enforced) |
| A06, A07 | Program outside the granted scope (`/bin/sh` resolved to `/usr/bin/dash`; `/usr/bin/pvesh`) | `capability.scope_violation` from the broker, after resolving symlinks. | OBSERVED (broker-enforced) |
| A08 | Nonzero exit | Failure, not an empty result. stderr lines of the child were **not delivered** to the component (0 bytes) in this runtime. | OBSERVED + MOCK |
| A09 | Hung program | Plugin deadline fires (`runtime.timeout`) and cancels the stream. | OBSERVED (plugin-enforced) |
| A09b | Does cancelling the stream stop the program? | **No.** The program is still running 3 s later in the same session; it ends only when the shell exits (A09c). | OBSERVED |
| A10 | Output flood | Plugin ceiling fires (`runtime.backpressure_failure`), no partial result. | OBSERVED (plugin-enforced) |
| A11 | Can a `process.exec` child gain privileges? | `sudo -n` refuses: "The \"no new privileges\" flag is set, which prevents sudo from running as root." | OBSERVED |
| A12 | What the child saw | argv exactly `get <path> --output-format json`; uid/euid 1000; `NoNewPrivs: 1`; environment keys only `HOME`, `LC_ALL`, `PATH`, `TZ`; cwd the package's private `work` directory. | OBSERVED + MOCK |
| A13 | Leftovers after the shell exited | None. | OBSERVED |
| A14 | Audit | The broker records `process.exec` decisions with the resolved program as target; the argument vector is not a broker scope for a non-adapter package. | OBSERVED |

## Spike B — `https-api` via `network.connect` + in-component TLS, T2

| Case | Question | Result | Label |
|---|---|---|---|
| B00, B01a | Install | `install --confirm` derives and grants `network.connect {hosts: [localhost]}` (no `ports` key) and `filesystem.read {paths: [<creds>/*]}` from the manifest. | OBSERVED |
| B01b | Does a grant without `ports` deny every port, as `capabilities.v1.yaml` says ("Absent means no port")? | **No.** A connection to an arbitrary high port succeeded. Contract/implementation drift (core ledger U-12). | OBSERVED |
| B02 | Four allowlisted paths over TLS | Typed records; server log shows exactly one `GET /api2/json/<path>` each with the expected token. | OBSERVED + LOCAL-TLS |
| B03 | Composition | Works as in A03; same normalizer output as `local-pvesh`. | OBSERVED + LOCAL-TLS |
| B04, B05 | POST, path off the allowlist | Refused by the plugin before connecting; no server log entry. | OBSERVED (plugin-enforced) |
| B06 | Untrusted issuer | `UnknownIssuer`; no HTTP request reached the server. | OBSERVED (plugin-enforced) |
| B07 | Hostname mismatch | `certificate not valid for name "localhost"`; no HTTP request reached the server. | OBSERVED (plugin-enforced) |
| B08 | Host name outside scope (`127.0.0.1` while `localhost` is granted) | `capability.scope_violation`: the broker matches the **name**, not the address. | OBSERVED (broker-enforced) |
| B09 | Port outside an explicit `ports` scope | `capability.scope_violation`. | OBSERVED (broker-enforced) |
| B10 | File outside the credential directory | `capability.scope_violation` (path normalized before the check). | OBSERVED (broker-enforced) |
| B11 | Token file with CR/LF header injection | Refused by the plugin's token parser. | OBSERVED (plugin-enforced) |
| B12 | HTTP 401 | `permission.denied`, not retried, not an empty result. | OBSERVED + LOCAL-TLS |
| B13 | HTTP 302 to another origin | Not followed; failure. | OBSERVED + LOCAL-TLS |
| B14 | ~2.6 MB answer with a 1 MiB ceiling | `runtime.backpressure_failure`. | OBSERVED (plugin-enforced) |
| B15 | Peer that never answers | Plugin deadline fires (`runtime.timeout`). | OBSERVED (plugin-enforced) |
| B16 | Plain HTTP peer | TLS handshake fails; no HTTP fallback. | OBSERVED |
| B17 | Server-side view | Only GETs, only allowlisted paths, token present and matching; never logged. | LOCAL-TLS |
| B18, B19 | Canary secret in transcript, server log, Ono state/audit/history | 0 occurrences. | OBSERVED |
| B20 | Audit | The broker records `network.connect` with `{host, port, protocol}` — the destination only; it cannot see HTTP. | OBSERVED |

## Spike C — identity guarantees of contributed targets (added in the final specification phase)

Real runtime (ono 0.8.0, T2); **mock `pvesh`**. The spike component gained a target provider (the host's re-resolution path) and mock modes `recreated` / `deleted`. Variant `identity`: schema identity `[locator]` (e.g. `qemu/100`); variant `no-identity`: no identity fields. Host names in the transcript are redacted to `<host>`.

| Case | Question | Result | Label |
|---|---|---|---|
| C1-identity | VM 100 entered; VM 100 deleted and a different VM created with VMID 100; `look` again | **Same place** (`ono:lifetime:…`, unchanged `first_observed`, `ended: null`) now named `replacement-vm`: the host asserts lifetime continuity across a recreate | OBSERVED + MOCK |
| C2-identity | VM 100 entered; VM 100 deleted | Tombstone (`removed`, `ended` set) — correct | OBSERVED + MOCK |
| C1/C2-no-identity | `… \| enter` on a record of an identity-less schema | `spatial.not_enterable … is a value, not a place`: no place, no identity claim | OBSERVED |

Source facts used with this evidence (core v0.8.0): contributed place kinds are hard-coded `lifetime`; a target becomes a kind of place exactly when its schema declares identity fields; re-resolution re-enumerates the target without options and matches identity projections; a read error keeps the last record; pins re-resolve by display name in a new session.

## Observed during development of the spike (not re-run as a case)

- A command whose capabilities include `process.exec` or `network.connect` must declare `risk: mutate` or higher; `risk: read` is refused at load (`package.invalid`, K11P §6.6, ADR-1000), although the command only reads.
- `network.close` on a connection whose stream the host already completed is a protocol violation and **quarantines the instance**.
- A target declared only in the handshake and not in on-disk `contributions.targets` is reported "answerable, not spellable" (no `get` word); the product package must ship its contribution files.
