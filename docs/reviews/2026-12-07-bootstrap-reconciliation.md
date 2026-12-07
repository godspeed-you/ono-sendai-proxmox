# Bootstrap reconciliation — 2026-12-07

Status: review record for the documentation bootstrap. Not a conformance claim and not a spec freeze. Nothing was built, no test was run, no PVE system was contacted and no GitHub issue or milestone was created.

## 1. Inputs and method

| Input | Revision / digest |
|---|---|
| This repository before bootstrap | `f1a1d99` (Initial commit, Apache-2.0 `LICENSE`), `d34953d` (README, `.gitignore`) on `main` = `origin/main` |
| Design bundle | `ono-sendai-proxmox-bootstrap.zip`, sha256 `c3a6ad96e1c07ce600208aa4900d2c7b23b2ff5d4dfcd9fc113c470761eb9887`, 31 files |
| Ono-Sendai core, published | tag `v0.8.0` = `origin/main` = `f31bd7a95e224b3670977c7b2374c21736ff68e9` (2026-12-06), workspace version 0.8.0 |
| Ono-Sendai core, plugin guidelines | branch `implementation-v090` at `b4e0f2f9769ee3a38201caa35243203f052c35ae` (2026-12-07), workspace version 0.9.0 (unreleased). `docs/plugins/` and ADR-1500 exist only there, not on `main` or any tag |
| Kubernetes reference provider | `ono-sendai-kubernetes` `main` at `ac4ef7edcab7ab8924a24e9479db458441f20eab` (v0.2.3 plus README-only commits), built against core `e2f20eea` (between core v0.4.4 and v0.5.0) |

Upstream sources were read from `git archive` exports of the revisions above; the local core checkout was not modified. The KUANG/11 guidelines read are *Plugin Specification Guidelines* 0.2.0, *Conformance Profiles* 0.2.0, *Specification Template*, *Conformance Checklist* and the *Kubernetes v0.2.3 baseline gap report*, all under `docs/plugins/` at `b4e0f2f9`.

## 2. Integration record

| Path | Action |
|---|---|
| `LICENSE` | Kept unchanged (Apache License 2.0). Git history kept unchanged. |
| `README.md` | Replaced the two-paragraph placeholder from `d34953d` with the bundle README; license paragraph rewritten for Apache-2.0; links to this review and the guidelines pin added. |
| `.gitignore` | Merged: bundle entries plus the editor/OS entries and `*.local` from `d34953d`. |
| `AGENTS.md`, `SECURITY.md`, `CONTRIBUTING.md`, `HISTORY.md` | Added from bundle; license, guideline location and reporting-channel facts adjusted (§3). |
| `CLAUDE.md` | Added from bundle unchanged. |
| `docs/` (24 files: VISION, ARCHITECTURE, RESOURCE_MODEL, ROADMAP, COMPATIBILITY, COVERAGE, TESTING, STATE, BOOTSTRAP, REFERENCES, ADR 0001–0004 + index, specs v0.1.0/v0.2.0 SPEC + ACCEPTANCE, prompts v0.1.0/v0.2.0, evidence and releases READMEs) | Added. Normative requirement text of SPEC/ACCEPTANCE left unchanged except license sentences and a status pointer to this review. |
| `docs/STATE.md`, `docs/COMPATIBILITY.md`, `docs/REFERENCES.md`, `HISTORY.md`, `docs/BOOTSTRAP.md`, `docs/COVERAGE.md`, `docs/adr/README.md` | Updated with the bootstrap record, verified upstream pins, new sources, closed D-01, new decisions D-07–D-10 and a draft PSG/PVD applicability table. |
| `SECURITY.md` | Added a baseline note on the missing secret store and byte-level broker; reporting channel stated as not yet enabled. |
| `docs/adr/0005-apache-2-0-license.md` | New: records the established license decision (Accepted). |
| `docs/reviews/2026-12-07-bootstrap-reconciliation.md` | New: this document. |

## 3. Internal consistency findings

| ID | Finding | Resolution |
|---|---|---|
| I-01 | Bundle treated the license as an open owner decision (README, CONTRIBUTING, STATE D-01, BOOTSTRAP, v0.1 ACCEPTANCE note, both implementation prompts) and said "no LICENSE supplied". | Fixed in this commit: Apache-2.0 is established (ADR-0005); D-01 closed. |
| I-02 | REFERENCES stated the plugin guidelines might be unpublished and the Kubernetes specification was unreadable; COMPATIBILITY listed guideline paths as unresolved. | Fixed: guidelines located (`docs/plugins/` at `b4e0f2f9`), Kubernetes spec at `docs/architecture/kubernetes-provider.md`. |
| I-03 | ARCHITECTURE "Spatial model", SPEC S01 and ACCEPTANCE S-G01 name a `history` operation. Core has no `history` verb; the navigation verbs are `enter`, `leave`, `back`, `trail`, `up`, `look`, `map`, `near`, `follow`, `inspect` (`docs/contracts/verbs.yaml`). | Deferred to v0.2 Phase A (spec text change needs owner approval). Tracked as Q-10. |
| I-04 | v0.1 F11 example `get pve-storage … \| select name node`: `pve-storage` is identified by storage ID; `name` is only a common optional presentation field. | Deferred to v0.1 Phase A field binding. |
| I-05 | SECURITY, ARCHITECTURE, F03 and F04 assume host-supported secret handles and a broker that performs authenticated HTTPS. Upstream contradicts this (§4, U-01, U-02). | Open: Q-01, Q-02. |
| I-06 | ARCHITECTURE "Evidence and coverage" and RESOURCE_MODEL common fields describe coverage, freshness, provenance and identity assurance as *host* metadata. Core stamps only the package as provenance and has no per-object coverage/assurance metadata for contributed objects (§4). | Open: Q-05, Q-06. |
| I-07 | ADR-0001 chooses a native package without the T1-vs-T2 rationale that PSG-004 requires. | Open: Q-03. |
| I-08 | SECURITY "No non-GET traffic even with broader credential" and ADR-0003 read like enforced guarantees; the broker sees bytes, not HTTP methods (ADR-0573), so GET-only is a property of plugin code, not a host boundary (PSG-042). | Open: Q-04; documentation must label the enforcement level before freeze. |
| I-09 | BOOTSTRAP suggests creating milestones/issues; no tracker action was authorized. | Not done; recorded in STATE. |
| I-10 | COMPATIBILITY fixes "Linux x86_64" as initial platform; that only follows if the T1 tier is chosen (a T2 component is architecture-independent). | Linked to Q-03. |
| I-11 | COVERAGE requested guideline rows but had none. | Added a draft PSG/PVD applicability table (`docs/COVERAGE.md`). |

No contradiction was found between VISION, ROADMAP, the release split (v0.1 discovery, v0.2 spatial), the requirement/gate ID sets (F01–F14 ↔ F-G00–F-G12, S01–S12 ↔ S-G00–S-G12; every requirement is covered by at least one gate) or the ADR set.

## 4. Upstream verification

| Bundle assumption | Result | Evidence (core paths at `b4e0f2f9` unless noted) |
|---|---|---|
| Plugin guidelines exist and must be followed | Verified, branch-only | `docs/plugins/specification-guidelines.md` 0.2.0, ADR-1500; baseline of the guidelines is v0.8.0 `f31bd7a9`. Guidelines §1.2: pin by tag or full commit, never a branch. |
| Native KUANG/11 package via a Rust SDK | Verified with conditions | `ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value` are core workspace crates, not on crates.io; the reference consumes them by git `rev`. Runtime kinds: `wasm-component` (T2, default for third-party code), `native-process` (T1, unsandboxed at syscall level) — `contracts/kuang/manifest.v1.yaml:240-250`, `lifecycle.v1.yaml:296`. |
| Package format, signing, lifecycle | Verified | Manifest `format: kuang-package/2` (`/1` also read); signing §31.36 with `contracts/kuang/sigstore-trust-root.json`; K11P/K11A specs in `docs/specs/kuang11/`. Host API `kuang-host/11.3` on both `v0.8.0` and `b4e0f2f9` (`crates/ono-kuang-protocol/src/version.rs:12`). |
| Short name `proxmox` + canonical id | Verified convention | ADR-0601; reference uses `io.github.godspeed-you.kubernetes`. Proposed: `io.github.godspeed-you.proxmox` (Q-08). |
| Capability set "network, secret use, config read, clock" | Partly contradicted | `network.connect` (hosts/ports, `broker` enforcement, checked against the resolved address), `filesystem.read` (path-glob, broker), `clock.read`, `relation.write` (scoped to own relation ids), `provider.mutate` (family-level boundary, scopes `advisory`) exist in `contracts/kuang/capabilities.v1.yaml`. There is no "config read" capability; `secret.use` exists but is unusable (next row). |
| Host-brokered credentials / secret handles | **Contradicted** | ADR-1016: no secret store; `secrets.request` answers `provider.unavailable` and issues no handle (`contracts/kuang/protocol.v1.yaml:918-933`). Security Specification 01 credential mediation is not implemented (ADR-1035). |
| Broker performs authenticated HTTPS | **Contradicted** | ADR-0573: the host carries no HTTP client, `network.request` answers `provider.unavailable`; the `tls` protocol of `network.connect` is deferred. A package speaks TLS and HTTP itself over the brokered byte connection. |
| GET allowlist as security boundary | Contradicted as host guarantee | The broker checks destination, not protocol (ADR-0573; `provider.mutate` scope caveats in `capabilities.v1.yaml`). Valid as plugin behaviour with tests, not as broker enforcement. |
| Places, containment and relations from a plugin | Verified | Target fields `roles` (`workload`, `compute-node`, `storage`, `identity`), `parent` (canonical spatial parent, needs relation shape `<schema>-><parent>` and `relation.write`), `scope` (provider-native scope fields) — `contracts/kuang/contributions.v1.yaml:152-153,191`; relation shapes and `spatial-relation` invocation at `:259-281`. The reference provider ships places and relations. |
| Verbs `get`, `where`, `sort … desc`, `select`, `take`, `enter`, `leave`, `near`, `follow`, `inspect` | Verified | `contracts/verbs.yaml`; `sort cpu desc` and `where field == "x"` in `docs/reference/commands.md`. `history` does not exist (I-03). |
| Identity assurance / incarnation / continuity metadata | Not found as host concept | Core has provider-level identity tiers `stable` / `lifetime` / `observation` (`contracts/spatial/spatial.yaml:36-50`, "never stronger than the weakest ceiling", `:262-266`) and tombstones (`external-system-provider.md` §11.3, `spatial.tombstone.lifetime`). |
| Provenance, coverage, freshness as host metadata | Partly contradicted | The host stamps a plugin's emissions with its package id; a plugin cannot set its own provenance (`protocol.v1.yaml:56-60`). No generic per-object coverage metadata for contributed targets; the reference models coverage in its own records. |
| Error taxonomy | Verified | `provider.authentication_failed`, `provider.authorization_denied`, `provider.rate_limited`, `provider.unavailable`, `provider.unsupported`, `provider.schema_violation`, `provider.inconclusive` (`contracts/errors.yaml`), `package.incompatible`. No dedicated TLS code. |
| Maturity levels, "not Level 2" for v0.1 | Verified | `external-system-provider.md` §5.1–§5.7: Level 1 discovery, Level 2 relationships and navigation, per-family maturity allowed. 20 core invariants in §3. |
| Toolchain | Verified | `rust-toolchain.toml` channel `1.95` at `v0.8.0` and `b4e0f2f9`. |
| Licenses differ between core and reference | Verified | Core MIT, Kubernetes provider Apache-2.0, this repository Apache-2.0. MIT dependencies are compatible with Apache-2.0 distribution (notices retained). |
| Kubernetes provider as integration example | Verified, stale | Pins core `e2f20eea` (pre-v0.5.0). The core baseline review records high-severity gaps there (credential-mediation claims, missing native-tier disclosure, implicit write target) that this design must not repeat. |

## 5. Missing upstream capabilities

| ID | Capability | Affected | Safe behaviour until available |
|---|---|---|---|
| U-01 | Secret store and consumable secret handle (`secrets.request`, `credential` on a host call) | F03, F04, SECURITY | Provider-native authentication (external-system-provider §8.2) with explicit disclosure that the token is held in plugin memory (PSG-043), or BLOCKED — owner decision Q-01. |
| U-02 | Host TLS (`tls` protocol of `network.connect`) with operator trust store | F03, F-G03 | Plugin-side TLS over the brokered connection (Q-02). |
| U-03 | Host-visible HTTP method enforcement | F12, SECURITY, ADR-0003 | GET-only enforced and tested in plugin code; labelled as non-broker enforcement (Q-04). |
| U-04 | Per-object coverage / freshness / provenance-detail metadata for contributed objects | F07, F09, S05 | Model as schema fields and relation evidence fields (Q-06). |
| U-05 | Per-object identity assurance below the provider-wide identity tier | F05, S04 | Choose a tier honestly; refuse re-binding via tombstones (Q-05). |
| U-06 | Kernel or `native-isolated` confinement | SECURITY, PSG-042 | Disclose T1 limits, or choose T2 (Q-03). |
| U-07 | Plugin guidelines on a tag | COMPATIBILITY pin | Pin `b4e0f2f9` by full commit (Q-07). |

None of these is filed upstream yet; generic issue drafts belong to the v0.1 Phase A preflight.

## 6. Open architectural questions

| ID | Question | Blocks | Recommendation |
|---|---|---|---|
| Q-01 | Credential path without a secret store: PVE API token read by the plugin through a scoped `filesystem.read` (material in plugin memory, disclosed), or wait for core credential mediation? F04 says "Preflight blocks absent safe broker mechanism". | v0.1 freeze | Accept provider-native token file with disclosure and minimal lifetime; record as ADR; keep the core dependency in the ledger. |
| Q-02 | TLS and HTTP inside the plugin over `network.connect`: trust source (configured CA file via `filesystem.read`, system bundle via `filesystem.read`, or bundled roots), and the HTTP/1.1 client footprint. | v0.1 freeze | Per-instance CA or system bundle read through scoped `filesystem.read`; no bundled public roots without an ADR. |
| Q-03 | Isolation tier: T1 `native-process` (like the reference) or default T2 `wasm-component`, where the broker scopes become the only network and file path? | v0.1 freeze, platform matrix | Run a T2 feasibility spike in Phase A (SDK wasm build, rustls in a component, brokered connection); fall back to T1 only with written rationale (PSG-004). |
| Q-04 | How GET-only and "admin token cannot unlock writes" are worded and evidenced when the broker cannot see methods. | SECURITY, F12 | Keep the requirement; label it as plugin-enforced with capture tests; never present it as broker enforcement. |
| Q-05 | Identity tier for PVE objects: VMID is a reusable locator. `observation` tier for guests, or is there a verifiable incarnation signal (candidates to verify per PVE version: QEMU config `meta` creation time, `vmgenid`; none known for LXC)? | v0.1 F05, v0.2 S04 | Default to the weakest honest tier; promote only on verified evidence. |
| Q-06 | Where coverage, freshness, endpoint/field provenance and identity assurance live, given the host stamps only package provenance. | v0.1 F06, F07, F09 | Schema fields on every target plus relation evidence fields, as in the reference. |
| Q-07 | Core baseline to pin: published `v0.8.0` or the unreleased 0.9 line; guidelines exist only at `b4e0f2f9`. | COMPATIBILITY, F-G00 | Build against the newest published tag at Phase A; cite guidelines by commit `b4e0f2f9` until they reach a tag. |
| Q-08 | Package identity and naming: `io.github.godspeed-you.proxmox`, short name `proxmox`, targets `pve-*`, crates `ono-provider-proxmox` / `ono-proxmox-plugin`. | F01 | Adopt (matches ADR-0601 and the reference pattern). |
| Q-09 | Map the bundle's containment relation (`pve.contains-node`) and node→guest navigation onto core's `parent` / `up` mechanism, `roles` and `scope` fields. | v0.2 S01, S03 | Containment via `parent`; dependencies as relation shapes. |
| Q-10 | Replace `history` with core `back` / `trail` in ARCHITECTURE, S01, S-G01. | v0.2 freeze | Fix at v0.2 Phase A with owner approval. |
| Q-11 | Security reporting channel: GitHub private vulnerability reporting is disabled on this repository (checked 2026-12-07). | First public release | Owner enables it or names another channel. |

## 7. Specification readiness (guidelines checklist §A)

| Item | State | Gap |
|---|---|---|
| A01 Product intent, workflows, non-goals | Largely met | VISION and ROADMAP; no executable end-to-end workflow yet. |
| A02 Boundaries, contract map, profiles, tier | Not met | No PSG-004 contract map, no profile declaration (PVD applies; EXE/ANA/VIS/AUT/AIM not for v0.1/v0.2), no tier choice (Q-03). |
| A03 Commands, schemas, discovery | Partial | Targets named; fields, flags and registry bindings deferred to Phase A. |
| A04 Context, identity, coverage, spatial/temporal | Partial | Strong intent; host binding open (Q-05, Q-06, Q-09). |
| A05 Effects | Met for read-only scope | No operation/effect matrix yet (PSG-030). |
| A06 Threat model, credentials, enforcement | Not met | Credential and enforcement claims contradict upstream (Q-01, Q-02, Q-04); no PSG-040 threat model. |
| A07 Lifecycle, errors, budgets, compatibility | Partial | Budgets present; config persistence/removal (PSG-051) and version detection (PSG-055) not specified. |
| A08 Automation/AI | Not met | No PSG-060–062 statement. |
| A09 Traceability | Not met | Draft applicability table only (`docs/COVERAGE.md`). |
| A10 Release slices, ADRs, revision policy | Met | ROADMAP, ADR index, freeze rule. |
| A11 Profile requirements (PVD-01–06) | Partial | PVD-06 needs maturity declaration per family and an invariant map against external-system-provider §3. |
| A12 Mandatory decisions resolved | Not met | Q-01–Q-08 open. |

**Decision: DRAFT.** The bundle is a coherent design baseline but not ready for the v0.1.0 freeze. Phase A of `docs/prompts/IMPLEMENT-v0.1.0.md` must resolve Q-01–Q-08 and close A02, A06, A08 and A09 before checksums are frozen.

## 8. Follow-up: resolution status (added 2026-12-07 by the architecture reconciliation)

This section is appended; the findings above are kept as recorded. Details: [architecture and feasibility review](2026-12-07-architecture-feasibility.md).

| ID | Resolution |
|---|---|
| I-03 | Fixed in ARCHITECTURE, v0.2 S01, S10, S-G01 (`back`/`trail`), ADR-0015 |
| I-04 | Fixed in v0.1 F11 (`select storage node coverage`) |
| I-05 | Resolved by ADR-0007, ADR-0008; SECURITY rewritten |
| I-06 | Resolved by ADR-0011, ADR-0012 (typed fields); host gap C-08/C-09 |
| I-07 | Resolved by ADR-0009 (T2) |
| I-08 | Resolved by ADR-0010 (enforcement layers labelled) |
| I-10 | Resolved by ADR-0009 (platform-independent component; platforms claimed only when tested) |
| Q-01 | ADR-0007 — accepted |
| Q-02 | ADR-0008 — accepted |
| Q-03 | ADR-0009 — accepted |
| Q-04 | ADR-0010 — accepted |
| Q-05 | ADR-0011 — accepted with core deviation C-08 |
| Q-06 | ADR-0012 — accepted |
| Q-07 | ADR-0013 — accepted (core `v0.8.0`, guidelines `b4e0f2f9`) |
| Q-08 | ADR-0014 — accepted |
| Q-09 | ADR-0015 — accepted as design |
| Q-10 | ADR-0015 — fixed in documents |
| Q-11 | Owner prerequisite for the first public release (STATE D-10) |

Specification readiness after the follow-up: v0.1.0 **DRAFT** (owner decisions D-11, D-03 and Phase A bindings outstanding); v0.2.0 **BLOCKED** (core C-08).

