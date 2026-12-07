# Architecture reconciliation and transport feasibility — 2026-12-07

Status: review record. Continues the [bootstrap reconciliation](2026-12-07-bootstrap-reconciliation.md) from commit `2292b7a`. No production code was written, no specification was frozen, no tag or release was created, no upstream issue was filed, and no Proxmox VE system was contacted. Evidence: [feasibility evidence](../evidence/feasibility/2026-12-07/README.md) (disposable spikes, `spikes/transport-feasibility/`).

## 1. Upstream baseline (verified)

| Item | Value | How verified |
|---|---|---|
| Newest published stable Ono release | **v0.8.0**, tag = `f31bd7a95e224b3670977c7b2374c21736ff68e9` = `origin/main`, GitHub release "Latest" 2026-12-06 | `gh release list`, `git rev-parse v0.8.0^{commit}` |
| Release binary used | `ono_0.8.0_amd64.deb`, sha256 matches release `SHA256SUMS`; Sigstore bundle not verified (no client) | evidence `environment.md` |
| SDK | `ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value` at the tag; built for `wasm32-wasip2`; host API `kuang-host/11.3` | spike build; `version.rs` |
| Guidelines | 0.2.0 at `b4e0f2f9` (`implementation-v090`, ADR-1500), unchanged at branch head `bd50cfd7`; not on any tag | `git diff` |
| Contract delta tag → `b4e0f2f9` | only `hardening/limits.yaml` (binary budget, ADR-1481); KUANG/11 contracts identical | `git diff` |
| Kubernetes reference | `ac4ef7ed`, built against core `e2f20eea` (pre-v0.5.0); used for patterns only (manifest shape, crate split, capability declarations) | baseline review in core `docs/plugins/reviews/` |
| Local core checkout | 167 commits behind `origin/main`; read only through `git archive` exports; not modified | — |

Pins are recorded in [ADR-0013](../adr/0013-compatibility-pins.md) and [COMPATIBILITY](../COMPATIBILITY.md).

## 2. Revised architecture

One provider, one shared domain (route allowlist, normalization, identity, coverage, relations, error classes), three internal backends behind a single "allowlisted read" interface: `https-api`, `local-pvesh`, `remote-pvesh` ([ADR-0006](../adr/0006-transport-agnostic-backends.md), [ARCHITECTURE](../ARCHITECTURE.md)). Selection is a required per-instance setting with no default, probing or fallback. No backend language is exposed. The spike's `common/` crate demonstrates the shared layer: the same fixture through both framings normalizes identically (unit test `both_framings_normalize_identically`), and Spikes A and B emitted the same records apart from `backend` and `source`.

## 3. Architecture decisions

| Question | Decision | ADR |
|---|---|---|
| Q-01 Credentials | local-pvesh needs no token but runs as root@pam; https-api uses a dedicated privsep audit token from a narrowly scoped token file; no private store, no mediation claim | ADR-0007 |
| Q-02 TLS | rustls + ring inside the component over brokered TCP; chain and hostname verification always; explicit per-instance CA; no insecure mode | ADR-0008 |
| Q-03 Isolation | T2 `wasm-component`; both transports validated at T2; no automatic T1 fallback | ADR-0009 |
| Q-04 Read-only | Five labelled layers: plugin, broker, contribution declaration, OS, Proxmox RBAC | ADR-0010 |
| Q-05 Identity | `observation` semantics, VMIDs as reusable locators, stale-reference refusal; host deviation recorded | ADR-0011 |
| Q-06 Metadata | Typed schema fields: `instance`, `backend`, `source_route`, `observed_at`, `coverage`, `identity_assurance`, `diagnostics` | ADR-0012 |
| Q-07 Compatibility | Core `v0.8.0`; guidelines `b4e0f2f9` | ADR-0013 |
| Q-08 Naming | `io.github.godspeed-you.proxmox` / `proxmox` / `pve-*`, validated against manifest rules and ADR-0601 | ADR-0014 |
| Q-09 Navigation | `parent` + shapes for containment, separate dependency shapes, roles, scope dimensions | ADR-0015 |
| Q-10 History | No `history` verb; `back` and `trail`; S01, S-G01, S10, ARCHITECTURE corrected | ADR-0015 |
| Q-11 Reporting | Private vulnerability reporting remains an owner prerequisite for the first public release (currently disabled) | SECURITY, STATE D-10 |
| Release strategy | Recommendation B (https-api first); owner decision | ADR-0016 (Proposed) |

## 4. Spike A — local-pvesh

Details and case IDs: evidence README §Spike A. Real runtime (ono 0.8.0, T2); **mock `pvesh` only**.

Proven in the runtime: building and packaging a T2 component; invocation through the real host; broker-mediated `process.exec`; program-path scope enforced by the broker (symlinks resolved, A06/A07); argv passed as a vector without a shell (A12); JSON parsing and normalization; plugin-side timeout and output ceiling (A09, A10); plugin-side refusal of unlisted routes (A04/A05); clean environment for the child (A12).

Proven limitations of core v0.8.0:
- The argv is not a broker scope for a provider package; the route allowlist is plugin code only (A14, C-01).
- Cancelling the exec stream does not stop the program (A09b, C-01).
- Every child runs with `NoNewPrivs: 1`; `sudo -n` refuses (A11). No setuid or sudo path can provide root.
- stderr of the child was not delivered to the component (A08).

From Proxmox source (not executed): `pvesh` requires EUID 0 and acts as root@pam, which bypasses all ACLs (P-01, P-02). For node-scoped routes on other nodes it opens root SSH (P-03).

**Privilege mediation:** cannot be achieved safely without running Ono as root on core v0.8.0. A narrowly scoped privileged helper would have to be a separate root service reachable over TCP, because a component can reach neither Unix sockets nor setuid helpers. That service would be outside Ono's governance and would reintroduce a root API path with plugin-only argv control. Not designed further and not recommended; the correct path is core C-02. **Blocker recorded; not bypassed.**

Endpoint availability (source, PVE 8 `stable-8` and PVE 9 `master`): `/version`, `/cluster/status`, `/cluster/resources`, `/nodes` and `/storage` exist with the permissions in evidence P-04 to P-10. PVE 9 adds a `network` row type. `/storage` exposes storage configuration and is excluded from v0.1.

**Verdict: local-pvesh is NOT FEASIBLE on core v0.8.0 within the mandatory security constraints.**

## 5. Spike B — https-api

Details: evidence README §Spike B. Real runtime (ono 0.8.0, T2); **local test server and synthetic token only**.

Proven: broker-mediated TCP; TLS 1.2/1.3 and HTTP/1.1 inside the component. Verification rejected an untrusted issuer, a hostname mismatch and a plaintext peer, and no HTTP request left before verification (B06, B07, B16). Further results:
- **CA trust:** only the explicitly configured CA file.
- **Token file:** read through a broker-scoped path. An out-of-scope file was refused (B10) and a header-injection token was refused (B11).
- **Plugin-side restrictions:** GET-only and route allowlist (B04, B05, B17).
- **Broker refusals:** host name and port outside the grant were refused (B08, B09).
- **Error handling:** 401 was not retried (B12) and a redirect was not followed (B13).
- **Limits:** deadline and size ceiling enforced (B14, B15).
- **Leakage:** zero canary occurrences in output, server log, Ono state, audit and history (B18, B19).
- **Toolchain:** Rust dependencies compile for `wasm32-wasip2` (with wasi-sdk for ring, W-01 to W-03).

Enforcement split (never conflated): host-enforced are the destination host **name** and port and the file paths. Plugin-enforced are the HTTP method, route, TLS verification, timeouts and size limits. The broker's audit sees `{host, port, protocol}` only (B20).

Proven limitations:
- A manifest-derived grant without `ports` admits every port, contrary to the contract (B01b, C-07).
- The host check is on names, not resolved addresses (C-07).
- `network.close` after host completion quarantines the instance (C-13).
- A read-only command must declare `risk: mutate` (C-14).
- The token is in component memory (C-04).

**Verdict: https-api is FEASIBLE on core v0.8.0 at T2** for the v0.1 scope. Live PVE behaviour is not yet verified (F-G10).

## 6. remote-pvesh — architecture assessment (no implementation)

| Question | Finding (core `v0.8.0`) |
|---|---|
| Can plugins access an authorized remote execution context? | **No.** The manifest `remote` section (`remote-component`, §31.39) is parsed but not run. `remote.read` / `remote.mutate` are declared but not served to packages. A package learns only the current link name (`context.get`). Provider remote sessions are a deliberate non-capability (ADR-0599). |
| How is remote host identity established? | By the link transport (`docs/reference/remote-trust.md`). SSH-carried stdio relies on OpenSSH `known_hosts`, so Ono sees no key (`authenticated: false`). Direct mutual TLS gives Ono-verified identity with server host pinning. Runtime user and UID are self-reports and grant nothing. |
| How is authorization propagated? | Effective authority is the intersection of local grants and the remote agent's policy (§31.40). The agent host's client authorization is observe-only by default, plus capability ids granted by name. A local grant never becomes a remote grant. |
| Can existing SSH credentials be used without exposing key material? | Only by the core link itself: SSH-carried links use the operator's OpenSSH and agent, and Ono and plugins never see keys. A plugin has no SSH or credential path of its own (C-04). Opening its own SSH session would bypass link trust and policy (PSG-034). |
| How could restricted `pvesh` execution be enforced remotely? | Through a remote component under the remote agent's policy. `process.exec` would be scoped to `/usr/bin/pvesh` by the **remote** broker, but the same gaps apply on the far side (C-01 argv, C-02 root). The agent must not run as root. OpenSSH forced commands are operator-side controls outside Ono's governance and are not a plugin design. |
| How would observations map into the common model? | Unchanged domain. `backend: remote-pvesh`, transport facts carry the link name, results arrive as `remote-provider` origin contributions, and instance identity is the local enrollment (not the link name). |

**Verdict: remote-pvesh is NOT FEASIBLE on core v0.8.0 (C-03; also C-01/C-02 on the remote side).** Remote PVE access is already available without root through `https-api` to the remote node's API endpoint.

## 7. Backend comparison

| Criterion | https-api | local-pvesh | remote-pvesh |
|---|---|---|---|
| Actual enforcement boundaries | Broker: host name, port, files. Proxmox RBAC on a privsep audit token. Plugin: method, route, TLS | Broker: program path only. No RBAC (root@pam). OS: EUID 0 required. Plugin: argv | Remote broker plus local link policy. Same gaps as local on the remote side |
| Core dependencies (DEPENDENCIES) | none blocking; C-04/05/06/07/13/14 degraded | C-01, C-02 blocking | C-03 blocking (+ C-01/C-02 remote) |
| Credential requirements | Token file per instance (in memory during calls) | None — replaced by root | Link credentials (OpenSSH or mTLS identity); none in plugin |
| Privilege requirements | None locally; audit role upstream | Root on the node | Root on the remote node |
| Isolation | Component T2; no child processes | Component T2, but `pvesh` child native-confined as root | Remote component T2, child as above |
| Deployment complexity | Create user + privsep token + role; export CA; grant two capabilities | Root path — impossible without violating constraints today | Remote agent, link trust, remote component, remote root path |
| Performance | One TLS handshake per request unless reused within a request; pveproxy serves cached cluster state. Not benchmarked | One Perl interpreter start per call (not measured); no network | Link round trip plus remote exec; not measured |
| Portability | Any host that reaches the API; works from outside the cluster | Only on PVE nodes | Any linked PVE node |
| Proxmox compatibility | Stable public REST API (PVE 8/9 routes verified in source) | Same API semantics; CLI-specific framing and proxying (P-03, P-09) | As local |
| Maintenance burden | TLS/HTTP client and crypto provider in WASM; wasi-sdk pin | Small transport, but a privileged-execution story to maintain | Largest: remote packaging, policy, link testing |
| User experience | Explicit setup once; works remotely and locally (`https://localhost:8006`) | Zero-config on a node, if it were permitted | Uses existing links; complex trust story |
| Spatial alignment | Full; scope is the enrolled instance; no hidden connections | Risk of hidden root SSH proxying for node paths (P-03) | Link scope adds a natural place boundary; not available |

Local-pvesh is **not** inherently safer because it needs no token. It trades a revocable, RBAC-bounded, audit-only credential for unrestricted root API authority with plugin-only argument control.

## 8. Release recommendation

**B — HTTPS API first** ([ADR-0016](../adr/0016-release-strategy.md), Proposed). Evidence: §4 to §7.
- **A** (local first) cannot pass its mandatory gates without violating the owner's constraints.
- **C** (both) would ship a backend whose gates cannot pass.
- **D** (defer) is unnecessary because https-api's gaps have safe, documented behaviour.

Local-pvesh and remote-pvesh stay designed and are re-evaluated when C-01/C-02 and C-03 are delivered. **The final backend selection remains an owner decision (STATE D-11).**

## 9. Specification changes in this phase

- **New documents:**
  - [PLUGIN-SPECIFICATION](../specs/PLUGIN-SPECIFICATION.md), all template sections 1 to 20.
  - [DEPENDENCIES](../DEPENDENCIES.md): C-01 to C-14 with per-backend classes and issue drafts.
  - ADR-0006 to ADR-0016.
- **Rewritten:** ARCHITECTURE (backends, identity, metadata, navigation, untrusted content) and SECURITY (threat model, enforcement matrix, credential and privilege lifecycle, classification, reporting).
- **Updated:**
  - RESOURCE_MODEL: common fields, relation shapes, row types, `/storage` exclusion.
  - COMPATIBILITY: pins, PVE facts, backends, platforms.
  - COVERAGE: full PSG/PVD traceability and the 20-invariant map.
- **v0.1.0 SPEC:**
  - F01 to F14 reconciled.
  - Conditional F03-H/F03-L and F04-H/F04-L.
  - New F15 (backend abstraction and selection) and F16 (untrusted content and automation).
  - Error-code binding.
  - Verified example syntax.
- **v0.1.0 ACCEPTANCE:** conditional rows F-G03/F-G03L and F-G04/F-G04L, new F-G13 and F-G14, stricter witnesses. No gate removed or weakened.
- **v0.2.0 SPEC/ACCEPTANCE:**
  - `history` replaced by `back`/`trail`.
  - Registry mapping added.
  - v0.2 route permissions verified from source (P-11).
  - local-pvesh node-proxy rule added.
  - S04/S-G04 marked blocked by C-08.
- **Prompts:** both now require the owner backend decision and the reconciled documents.
- **ADR-0001 to ADR-0003:** amendments noted; history kept.

## 10. Formal conformance review

Against Guidelines 0.2.0 and the checklist at `b4e0f2f9`. A planned test is not a passed test. Mock execution is not privileged execution. A documented limitation is not a control.

### v0.1.0

| Checklist §A | State | Note |
|---|---|---|
| A01 intent, workflows, non-goals | met | PS §1–2 |
| A02 boundaries, contract map, profiles | met | PS §3–4, DEPENDENCIES |
| A03 commands, schemas, discovery | partial | field and option names bind to the registry at Phase A (O-01); config location O-04 |
| A04 context, identity, coverage | met for v0.1 | identity deviation SD-01 documented |
| A05 effects | met | PS §9, ADR-0010 |
| A06 threat model, credentials, enforcement | met | SECURITY; no mediation claimed |
| A07 lifecycle, errors, budgets, compatibility | partial | PVE patch versions D-03 |
| A08 automation/AI | met | F16, PS §15 |
| A09 traceability | met | COVERAGE (evidence NOT RUN) |
| A10 release slices, ADRs, revision policy | met | — |
| A11 profile requirements (PVD) | met | COVERAGE |
| A12 mandatory decisions resolved | **not met** | D-11 backend, D-03 versions/lab |

| Dimension | Verdict |
|---|---|
| Specification readiness | **DRAFT** — no technical blocker for an https-api-only scope; blocked on owner decisions D-11 and D-03 and the Phase A registry bindings (O-01, O-04) |
| Technical feasibility | https-api **FEASIBLE** (runtime-verified against a local test server); local-pvesh **NOT FEASIBLE** (C-01, C-02); remote-pvesh **NOT FEASIBLE** (C-03) |
| Implementation conformance | **NOT DEMONSTRATED** — no implementation exists |
| Release conformance | **NOT DEMONSTRATED** — every gate NOT RUN |

### v0.2.0

| Dimension | Verdict |
|---|---|
| Specification readiness | **BLOCKED** — S04/S-G04 depend on core C-08; also depends on v0.1.0 acceptance |
| Technical feasibility | **UNPROVEN** — `relation.write`, `parent` and place re-resolution from a WASM component not spiked (O-06); safe re-resolution not possible at core v0.8.0 (C-08) |
| Implementation conformance | **NOT DEMONSTRATED** |
| Release conformance | **NOT DEMONSTRATED** |

No mandatory acceptance criterion was weakened. Gates were added (F-G03L, F-G04L, F-G13, F-G14) and existing witnesses were made stricter (explicit ports, no request before TLS verification, host-visible stale refusal).

## 11. Open items for Phase A (not owner decisions)

| ID | Item |
|---|---|
| O-01 | Bind schema field names, option names (`--instance`, `--vmid`, `--node`, `--storage`) and error codes to the registry and core taxonomy |
| O-02 | Live PVE 8/9 verification of routes, permissions, privsep behaviour and pveproxy TLS defaults (F-G10) |
| O-03 | Crypto provider ADR: `ring` deprecation warning (W-04), constant-time properties under WASM, wasi-sdk pin |
| O-04 | Host-supported location and access path for the package's instance configuration |
| O-05 | Interactive behaviour of `risk: mutate` read commands (confirmation prompts?) on the real host (C-14) |
| O-06 | v0.2 spike: `relation.write`, `parent` chains and re-resolution from a WASM component |
| O-07 | Sigstore verification of the core release artifacts used for gates |
| O-08 | Confirm whether `process.exec` stderr is withheld by design (A08), for the record |
| O-09 | Benchmarks against the TESTING budgets (10,000-row fixture, cancellation latency) |
