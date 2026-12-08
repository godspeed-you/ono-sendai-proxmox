# Core dependency ledger

Upstream capabilities this provider needs from Ono-Sendai core, verified against the development baseline **core `v0.8.0` = `f31bd7a95e224b3670977c7b2374c21736ff68e9`** and re-checked on the release baseline **core `v0.9.1` = `160376064d16073845bc694bbb4cd8dcd3d3b43e`** (ADR-0023, 2026-12-08), plugin guidelines 0.2.0 at `b4e0f2f9769ee3a38201caa35243203f052c35ae`. Evidence: [feasibility evidence](evidence/feasibility/2026-12-07/README.md), [architecture and feasibility review](reviews/2026-12-07-architecture-feasibility.md). Required by PSG-004 and PSG-047.

This repository does not modify core and has filed no upstream issue. The drafts in §3 are for the maintainer to file, after the deduplication recorded there; the drafts written against v0.9.1 are full documents in [core-requests/](core-requests/README.md).

Classification per backend:
- **BLOCKING** — the backend cannot meet its mandatory requirements without the capability.
- **DEGRADED** — a documented safe temporary behaviour exists; the limitation is visible to operators and in COVERAGE.
- **N/A** — the backend does not need it.

## 0. Classification for the accepted scope (D-11: https-api only, T2) — 2026-12-07, updated 2026-12-08 against v0.9.1

Categories: **Dev** = blocks starting implementation; **Spec** = blocks freezing the v0.1.0 specification; **Integ** = blocks controlled integration testing (since ADR-0023: on the release baseline core v0.9.1); **Release** = blocks public release (requires a stable core release that resolves it, ADR-0017); **Debt** = non-blocking architectural debt with an accepted, documented residual risk (a residual risk is not a control); **Deferred** = needed only by a deferred backend.

| ID | Capability | v0.1.0 (https-api) | Plugin-side measure (never equivalent to a core boundary) |
|---|---|---|---|
| C-01 | Restricted process execution | Deferred (local/remote-pvesh) | none needed: no `process.exec` |
| C-02 | Privilege mediation | Deferred | — |
| C-03 | Plugin remote execution context | Deferred | — |
| C-04 | Credential mediation | Debt (ADR-0007 residual risk: token in component memory) | strict token file handling, canary tests |
| C-05 | Brokered TLS / HTTP | Debt (ADR-0008, ADR-0019) | in-component TLS, mandatory verification |
| C-06 | Host-enforced HTTP operation policy | Debt (ADR-0010) | GET-only and route allowlist in code; audit-only token |
| C-07 | `network.connect` scope enforcement | **Resolved in core v0.9.1** (release baseline, ADR-0023; advisories GHSA-2hpr-3qh9-p844, GHSA-vcxr-mq7q-27rv, GHSA-gfcf-v53h-4gf3) — was Release (§4) | manifest never requests an install-time network grant; every grant names exact host and port; tests show broker refusals for other hosts/ports |
| C-08 | Identity tier of contributed places (and name-based pin rebinding) | v0.1: avoided by design; v0.2: Spec + Dev blocker (§0.1) | identity-less schemas (ADR-0020) |
| C-09 | Coverage/freshness metadata | Debt (ADR-0012) | typed fields |
| C-10 | Native process isolation | Not applicable to v0.1.0 (no child processes; component is T2) | — |
| C-11 | Shared plugin conformance suite | Debt — partly mitigated 2026-12-08: the core test host (`ono-kuang-testhost` at the v0.9.1 tag) now drives this package's real component as a repository-local contract tier (`tests/contract/`) | repository-local gates incl. the contract tier |
| C-12 | Several independent exact grants of one capability (grant replacement) | **Integ + Release (owner decision D-13, 2026-12-08)** — confirmed 2026-12-07 (O-10 negative) and **unchanged on v0.9.1** (re-run 2026-12-08): a second explicit grant, a multi-value scope and a second interactive "always" answer each replace the previous `network.connect` grant; two endpoints cannot hold exact grants at once. Root cause and draft: [D-C12](core-requests/D-C12-independent-grants.md). Blocks the real/live multi-instance witness of F-G02. Sequential re-authorization is a documented limitation, **not** a replacement | user guide documents sequential re-authorization as a limitation |
| C-13 | `network.close` after completion quarantines | Debt | never close a completed connection (F10) |
| C-14 | Risk floor of read-only commands | **Resolved by design, verified**: reads are target providers; `help get pve-vm` shows `risk read (declared by the contributing package)` | — |
| C-15 | Enforceable caller deadline of `network.connect` | **Release (owner decision D-12, 2026-12-08: F10 "TCP connect ≤ 5 s" is kept; F10 and F-G08 are not relaxed).** v0.9.1 worst case: resolution ≤ 10 s plus ≤ 10 s per address tried (core ADR-1485:91), longer than v0.8.0's 10 s. F-G08 FAIL. Draft: [D-C15](core-requests/D-C15-connect-deadline.md) | none possible without a core deadline parameter |
| C-16 | `unsafe-libyaml` unmaintained (RUSTSEC-2024-0449) via core `ono-value` / `ono-kuang-protocol` | Debt (not a vulnerability); `deny.toml` and gate waiver with reason; at v0.9.1 still present via `serde_yaml_ng 0.10.0` (latest) and compiled into the component. Draft: [D-C16](core-requests/D-C16-unmaintained-yaml.md) | waiver scoped to this one advisory ID |
| C-17 | Enforceable minimum core release | **Release (new 2026-12-08).** KUANG/11 offers no supported mechanism: `compatibility` has no release dimension and is closed; `HOST_API` is 11.3 on v0.7.0–v0.9.1; the init contract carries no host release. Probe: v0.8.0 and v0.9.0 install and run the package, and a downgrade after install keeps answering. A documented minimum is not enforcement; the package is not safe for public distribution while affected older cores would run it. Draft: [D-C17](core-requests/D-C17-minimum-core-version.md) | `kuang_api ">=11.3 <12"` (excludes nothing affected); minimum v0.9.1 documented; no plugin-side detection (it would rely on undocumented behaviour) |
| C-18 | Recovery after a stateless component trap | Debt (new 2026-12-08). After `runtime.trap` (e.g. memory ceiling) the session survives and other commands work, but the package refuses further reads until `load plugin` or a new session; `get plugin` still shows `enabled`, `restart_count: 0` (real R15, contract c08). Draft: [D-C18](core-requests/D-C18-trap-recovery.md) | user guide names the recovery |

No entry is a development blocker for v0.1.0. Spec blockers are listed in §0.1 and the final readiness review.

State against v0.9.1 (2026-12-08): **integration blocker** C-12; **public-release blockers** C-12, C-15, C-17; C-07 resolved; C-08 unchanged (v0.2.0 only).

### 0.1 C-08 classification

| Release | Class | Reason |
|---|---|---|
| v0.1.0 | **Not a blocker** — avoided by design (ADR-0020) | Schemas declare no identity fields, so the host creates no places and makes no identity claim (Spike C: `spatial.not_enterable`). Native locators stay inspectable fields with `identity_assurance: locator-only`. |
| v0.2.0 | **Spec blocker and development blocker for spatial features** | Places need identity fields; core fixes them at `lifetime`; Spike C shows a recreated VMID absorbed as the same place, and pins re-resolve by display name. No v0.1/v0.2 route provides a generation discriminator for every family. |

## 1. Summary (backend-neutral, 2026-12-07 feasibility phase)

| ID | Capability | local-pvesh | https-api | remote-pvesh | Existing core issue |
|---|---|---|---|---|---|
| C-01 | Restricted process execution (argv policy, deadline, kill on cancel) | BLOCKING | N/A | BLOCKING | none — draft D-C01 |
| C-02 | Privilege mediation (fixed read-only invocation as root without Ono as root) | BLOCKING | N/A | BLOCKING | #314 (partial: trusted executor) |
| C-03 | Plugin access to an authorized remote execution context | N/A | N/A | BLOCKING | none for plugins — draft D-C03; #314 §13.2–§13.4 (partial) |
| C-04 | Credential mediation (secret store + handle-consuming call) | N/A | DEGRADED | BLOCKING | #314, #279 |
| C-05 | Brokered TLS (`tls` protocol of `network.connect`) and/or brokered HTTP | N/A | DEGRADED | N/A | none — draft D-C05 |
| C-06 | Host-enforced HTTP operation policy (method + path) | N/A | DEGRADED | N/A | #314 (partial: operation policy) — draft D-C05 covers the HTTP part |
| C-07 | `network.connect` scope enforcement (confidential triage, §4) | N/A | DEGRADED (now: release blocker, §0) | N/A | confidential — no public draft |
| C-08 | Per-object identity assurance / contributed identity tier | DEGRADED (v0.1), BLOCKING (v0.2) | DEGRADED (v0.1), BLOCKING (v0.2) | same | none — draft D-C08 |
| C-09 | Coverage and freshness metadata for contributed objects | DEGRADED | DEGRADED | DEGRADED | none — draft D-C09 |
| C-10 | Native process isolation (`native-isolated` tier) | DEGRADED (child of `process.exec` is native-confined) | N/A at T2 | DEGRADED | #313 |
| C-11 | Shared plugin conformance suite | DEGRADED | DEGRADED | DEGRADED | none for plugins (#276 is model providers) — draft D-C11 |
| C-12 | Several values in one capability grant from the CLI; grant replacement semantics | DEGRADED | DEGRADED | — | related closed #128 — draft D-C12 |
| C-13 | `network.close` on a completed connection quarantines the instance | N/A | DEGRADED | N/A | none — draft D-C13 |
| C-14 | Risk classification of read-only provider commands over transport capabilities | DEGRADED | DEGRADED | DEGRADED | none — draft D-C14 |

## 2. Entries

Each entry: existing contract → actual limitation → affected requirements → security consequence → safe temporary behaviour → proposed long-term capability → measurable upstream acceptance criteria.

### C-01 Restricted process execution

- **Contract.** `process.exec` (`protocol.v1.yaml`), scope `programs` (path-glob, broker) and `executables` (broker); `argv_policy: declared-invocations-only` exists only for adapter packages (spec v0.3 §1.22).
- **Limitation (observed, Spike A; source).** The child's stderr is redirected to `/dev/null` by the shared spawn path and its package-supplied environment is replaced by the sandbox's fixed `PATH`/`HOME`/`LC_ALL`/`TZ` (core `sandbox.rs` `apply`). The broker checks the resolved program path only; a non-adapter package passes any argv (A14). Cancelling the exec stream does not stop the program — it runs until the shell exits (A09b/A09c). No host-side exec deadline. stderr lines of the child were not delivered to the component (A08). Output is line-based, 64 KiB per piece.
- **Affected.** F03-L, F10, F12; S02 for local-pvesh.
- **Security consequence.** Every argv restriction for `pvesh` is plugin code; a plugin defect could issue any `pvesh` call the executing identity permits — with `pvesh`, that is root@pam (P-01, P-02). A hung `pvesh` holds resources for the session's lifetime.
- **Safe temporary behaviour.** Do not ship `local-pvesh`. The spike keeps the plugin-side allowlist, deadline and ceiling as defence in depth only.
- **Proposed capability.** Declared invocation templates for provider packages (fixed argv with typed, allowlisted slots), checked by the broker; an exec deadline and kill-on-cancel of the process group; stderr delivery or an explicit statement that it is withheld.
- **Upstream acceptance.** (1) A `process.exec` whose argv does not match a granted template is refused with `capability.scope_violation` before exec, audited with the refused argv. (2) `streams.cancel` on an exec handle terminates the process group within 1 s; verified by a test that checks the pid is gone. (3) A declared deadline terminates the child and answers `runtime.timeout`.

### C-02 Privilege mediation

- **Contract.** None for packages. Security Specification 01 §9 (operation policy, trusted executor) is specified, not implemented (ADR-1035); #314 schedules it.
- **Limitation (observed + source).** `pvesh` refuses to run unless EUID 0 (P-01). Every `process.exec` child runs with `NoNewPrivs: 1`, so `sudo`, setuid and file capabilities cannot elevate (A11, A12). A plugin cannot reach a Unix socket (only TCP via `network.connect`).
- **Affected.** F01, F03-L, F04-L (whole local-pvesh backend); remote-pvesh likewise on the remote side.
- **Security consequence.** The only ways to run `pvesh` today are running Ono as root (forbidden by the owner's constraints) or a separately installed privileged daemon reachable over TCP — a new root service outside Ono's governance. Either gives root@pam API access with no Proxmox RBAC boundary (P-02).
- **Safe temporary behaviour.** No local-pvesh. Operators on a PVE node use `https-api` against `https://localhost:8006` with a read-only API token — same data, RBAC-bounded, no root.
- **Proposed capability.** A core trusted executor that runs a declared, fixed, read-only invocation with a different identity under an operation policy, outside the plugin, audited, with the plugin never holding the privilege (SS01 §9).
- **Upstream acceptance.** (1) Ono runs unprivileged; a package can request exactly one declared invocation (`pvesh get /cluster/resources --output-format json`) as root and receives only its output. (2) Any other argv, program or identity is refused before exec. (3) No general sudo rule or setuid helper is installed. (4) The privileged component's own policy file is root-owned and audited.

### C-03 Plugin access to an authorized remote execution context

- **Contract.** Spec §31.39/§31.40, manifest `remote` section (`local-analysis`, `remote-component`, `split`), capabilities `remote.read` / `remote.mutate` (scope `links`), protocol dimension `remote_extension: ono-remote-ext/1`, error `remote.extension_unavailable`.
- **Limitation (source search).** At v0.8.0 the manifest parser reads `remote`, but no supervisor or CLI code path consumes it or serves a package host call across a link; `remote.read` / `remote.mutate` are declared but not served. ADR-0599 keeps provider remote sessions a non-capability until the terminal-ownership contract exists. A plugin can learn the current link name from `context.get`, nothing more.
- **Affected.** The whole remote-pvesh backend.
- **Security consequence.** Any remote-pvesh built today would have to open its own SSH or TLS session — a private remote-execution path that bypasses link trust, client authorization and remote policy (forbidden by PSG-034).
- **Safe temporary behaviour.** None needed: remote-pvesh is not in v0.1/v0.2 scope.
- **Proposed capability.** The §31.39 `remote-component` mode: the package's component runs on the remote agent under the remote host's policy, and its results arrive as `remote-provider` origin contributions.
- **Upstream acceptance.** (1) A package declaring `remote: {mode: remote-component, links: [...]}` runs its component under `ono --agent` on the linked host only after a remote-side grant. (2) Local grants never become remote grants. (3) Results carry the link and remote package id as origin. (4) `remote.extension_unavailable` when the remote side lacks the component.

### C-04 Credential mediation

- **Contract.** `secret.use`, `secrets.request` / `secrets.release` (opaque handles), `network.request.credential`.
- **Limitation.** No secret store; `secrets.request` answers `provider.unavailable` (ADR-1016). No host call consumes a handle (ADR-0573).
- **Affected.** F03-H, F04-H; any future SSH-based backend.
- **Security consequence.** The PVE API token is read by the plugin (scoped `filesystem.read`) and is in component memory for the duration of the call. The spike shows it never reaches values, logs, audit or Ono state (B18/B19), but the plugin can see it.
- **Safe temporary behaviour.** Provider-native authentication (external-system-provider §8.2): one token file per instance, readable only through a narrow path scope, dedicated privilege-separated read-only token, no mediation claimed (ADR-0007).
- **Proposed capability.** #314 Credential Broker plus a handle-consuming HTTPS call (with C-05).
- **Upstream acceptance.** As #314 G-CRED-01…05; for this provider additionally: a request authenticated with `PVEAPIToken` from a handle, where the component never receives the token bytes (verified by a canary test).

### C-05 Brokered TLS and HTTP

- **Contract.** `network.connect` `protocol: tls` ("the host performs the handshake and applies the operator's trust store"); `network.request`.
- **Limitation.** Both answer `provider.unavailable`; only `tcp` is carried (ADR-0573, `kuang_services.rs`).
- **Affected.** F03-H.
- **Security consequence.** TLS lives in the plugin: certificate and hostname verification are plugin-enforced (proven in B06/B07/B16), not host-enforced. The crypto provider (`ring`) is compiled into a WASM component and needs a C toolchain at build time (W-01/W-02).
- **Safe temporary behaviour.** Plugin-side rustls with per-instance CA trust from a scoped file; no insecure mode; no system trust store unless explicitly configured (ADR-0008).
- **Proposed capability.** `network.connect` with `protocol: tls` and a per-grant trust anchor (CA bundle path or pinned fingerprint) the operator sets, plus optionally an HTTP request call whose method/path the broker can check (this is the substrate C-06 needs).
- **Upstream acceptance.** (1) A `tls` connection to a host whose certificate does not chain to the grant's anchor, or does not match the name, is refused by the host. (2) The plugin receives plaintext only. (3) The audit shows the verified peer certificate fingerprint.

### C-06 Host-enforced HTTP operation policy

- **Contract.** None. `provider.mutate` scopes are `advisory` because "the wire it would otherwise check is a protocol the host does not speak" (`capabilities.v1.yaml`).
- **Limitation (observed).** The audit records only `{host, port, protocol}` (B20). GET-only and the path allowlist are plugin-enforced (B04, B05).
- **Affected.** F03-H, F12, SECURITY read-only claims.
- **Security consequence.** "Read-only" is a property of the plugin's code plus the upstream token's privileges, not a broker guarantee.
- **Safe temporary behaviour.** Plugin-side allowlist with request-capture tests; dedicated `PVEAuditor`-class token as the upstream boundary; documentation states the enforcement level (ADR-0010).
- **Proposed capability.** With C-05: a brokered HTTP call whose method and path template are a broker-enforced scope.
- **Upstream acceptance.** A request whose method or path is outside the granted scope is refused by the host and audited with method and path template.

### C-07 `network.connect` scope enforcement

- **Contract.** `capabilities.v1.yaml` `network.connect` scope keys `hosts` and `ports` (enforcement level `broker`).
- **Limitation.** The feasibility spike observed that scope enforcement does not match the documented contract in certain grant shapes (spike B01b, B08, recorded before confidential handling was requested). Further detail is withheld here and handled through **confidential security triage** owned by the core owner (§4).
- **Affected.** F03, F04, F12; the T2 network boundary of this package.
- **Safe temporary behaviour (plugin side; not a core boundary).** The package never relies on an install-time network grant: `network.connect` is requested with phase `jit`/`explicit`, and every grant names an exact host and port (F04). Tests demonstrate broker refusals for other hosts and ports.
- **Classification.** Public release blocker until a stable core release resolves the finding (ADR-0017).
- **Resolution (2026-12-08).** Core v0.9.1 resolves the findings (core ADR-1483–ADR-1486; advisories GHSA-2hpr-3qh9-p844, GHSA-vcxr-mq7q-27rv, GHSA-gfcf-v53h-4gf3, published 2026-12-08). The plugin gate passes on the released v0.9.1 binary; release baseline v0.9.1 (ADR-0023). Residual: the manifest cannot exclude older, affected hosts (host API unchanged at 11.3); the minimum `ono 0.9.1` is documented, not enforced.

### C-08 Per-object identity assurance and contributed identity tier

- **Contract.** `spatial.yaml` identity tiers `stable` / `lifetime` / `observation`; external-system-provider §11.1–§11.3 (tombstones, no automatic rebinding).
- **Limitation (source + Spike C).** `contributed_types.identity_tier`: "Always `lifetime`" — a package cannot declare `observation`, and there is no per-object assurance field. A target becomes a kind of place exactly when its schema has identity fields; re-resolution matches identity projections (Spike C1: a recreated VMID is absorbed as the same place); pins re-resolve by display name in a new session.
- **Affected.** F05, F06 (v0.1, degraded); S04, S-G04, S-G10 (v0.2, blocking).
- **Security consequence.** The host treats a PVE guest place keyed by `(instance, kind, vmid)` as lifetime-stable. A deleted-and-recreated VMID would be presented as the same place — exactly the silent rebinding ADR-0002 forbids.
- **Safe temporary behaviour.** v0.1: identity-less schemas, so no places and no host identity claim (ADR-0020); identity assurance exposed as typed fields (`identity_doc` has no runtime effect). v0.2: S04 gate stays BLOCKED until the host can represent observation-tier places or a verified incarnation signal exists for every family (ADR-0011).
- **Proposed capability.** A contributed target may declare `identity_tier: observation` (weakening is always allowed per §10.1), and the host then refuses to re-enter an old place reference without re-selection.
- **Upstream acceptance.** A contributed place of an `observation`-tier kind is not re-resolved by identity after the session that observed it; `enter` on a stale reference answers a stale/tombstone refusal; test with delete/recreate of the same identity fields.
- **Re-assessment against v0.9.1 (2026-12-08).** Unchanged: `git diff v0.8.0 v0.9.1` over the spatial contracts and the place/pin code is empty; contributed `identity_tier` is still always `lifetime` (core ADR-0584 §3) and pins still rebind by display name (`crates/ono-cli/src/pins.rs`). No issue covers it (related: #129, closed). v0.1.0 stays unaffected by design; v0.2.0 stays Spec + Dev blocked; v0.2.0 was not started. Draft D-C08 stands.

### C-09 Coverage and freshness metadata

- **Contract.** external-system-provider §4.11, §13; PSG-022/023. The host stamps provenance with the package id; a package cannot set provenance (`protocol.v1.yaml`).
- **Limitation.** No generic per-object coverage, freshness or source-endpoint metadata for contributed objects.
- **Affected.** F07, F09, S05.
- **Security consequence.** None directly; a semantic risk that consumers treat filtered inventory as complete.
- **Safe temporary behaviour.** Typed schema fields on every record (`coverage`, `observed_at`, `source_route`, `backend`) and relation evidence fields (ADR-0012).
- **Proposed capability.** Host-level coverage/freshness metadata a provider can attach and the host renders and serializes uniformly.
- **Upstream acceptance.** A contributed record can carry `coverage ∈ {complete, visible-only, partial, unknown}` and `observed_at`, shown by `inspect` and preserved by `to json`.

### C-10 Native process isolation

- **Contract.** `kuang_confinement_controls.yaml`: `native-confined` (rlimits, setsid, no_new_privs; no filesystem/network isolation), `native-isolated` `available: false`; #313.
- **Limitation.** The component itself is T2, but a `process.exec` child (e.g. `pvesh`) runs native-confined with the user's authority outside the WASM sandbox.
- **Affected.** local-pvesh and remote-pvesh threat models; T1 fallback (not adopted).
- **Safe temporary behaviour.** T2 for the component (ADR-0009); local-pvesh not shipped.
- **Upstream acceptance.** As #313.

### C-11 Shared plugin conformance suite

- **Contract.** Guidelines §10: "A central conformance suite is recommended as a subsequent Core/SDK work item". `ono-kuang-testhost` exists; guidelines F9 asks whether it counts as a mock.
- **Limitation.** Each plugin repository must produce equivalent evidence itself.
- **Safe temporary behaviour.** Repository-local gates (TESTING tiers 1–5). Since 2026-12-08 the contract tier (`tests/contract/`) loads the packaged component in the core test host at the v0.9.1 tag (real supervisor, broker and limits; virtual clock) and checks handshake, grants, consent, audit, limits and cancellation.
- **Upstream acceptance.** A versioned conformance runner that executes PSG/PVD checks against a packaged plugin and a real host, with a machine-readable report.

### C-12 Several independent exact grants of one capability

- **Contract, evidence, root cause, proposal, measurable acceptance.** [D-C12](core-requests/D-C12-independent-grants.md).
- **Limitation (v0.8.0 and v0.9.1).** Each new grant or JIT answer for `network.connect` replaces the package's previous one (core `kuang_permissions.rs:960-969`; one stored decision per capability, `kuang_host.rs:252-255`); repeated or comma-separated scope values grant a cross product of hosts and ports, not pairs. Core ADR-1483:92-94 records the replacement as intended.
- **Affected.** F-G02 multi-instance witness (real and live), unattended reads of several instances, F08 (exact grants).
- **Class.** Integration and public-release blocker (D-13). Sequential re-authorization (one instance granted at a time) is a documented limitation, not a replacement for the requirement.
- **Safe temporary behaviour.** One exact grant at a time; never a cross-product or unscoped grant.

### C-13 `network.close` after host completion

- **Limitation (observed).** `network.close` on a connection whose stream the host already completed is `runtime.protocol_violation` and quarantines the instance, although `network.close` is documented as idempotent.
- **Safe temporary behaviour.** The plugin closes only connections whose stream has not completed.
- **Upstream acceptance.** Closing an already-completed connection is a no-op, consistent with "Idempotent".

### C-14 Risk classification of read-only provider commands

- **Limitation (observed).** A command needing `network.connect` or `process.exec` must declare `risk: mutate` (K11P §6.6, ADR-1000), although the command only reads. The family boundary for writes is `provider.mutate`, which a read-only provider never requests.
- **Consequence.** Help, explain and confirmation policy present the read-only inventory commands as mutating; PVD-06's "read-only release" is harder to communicate.
- **Resolution for this package.** v0.1 reads are contributed as target providers, which declare no capability and therefore no risk (core ADR-1000); no command is contributed. `mutate` would in any case not prompt (core ADR-1001).
- **Upstream acceptance.** A provider command's risk can reflect its effect on the external system (`read`) when it holds no `provider.mutate`, with transport risk shown separately.

## 3. Deduplicated issue drafts (not filed)

Searched on 2026-12-07: all 345 core issues (open and closed) by title for secret, credential, exec, timeout, kill, cancel, network, port, resolve, TLS, HTTP, request, remote, link, agent, identity, coverage, freshness, privilege, root, sudo, no_new_privs, conformance, plugin, wasm, grant, scope, quarantine, close. Related: #314, #313, #312 (open, Security Specification 01 S3/S2/S1), #279 (open, credential store for model providers), #276 (open, model-provider conformance), #203/#317/#327/#128 (closed). No existing issue covers C-01, C-03 (for plugins), C-05, C-07, C-08, C-09, C-11, C-12, C-13 or C-14.

| Draft | Title | Covers | Labels (suggested) |
|---|---|---|---|
| D-C01 | `process.exec`: a cancelled or timed-out program keeps running, and a non-adapter package's argv is unscoped | C-01 | kuang, process, security |
| D-C02 | Comment on #314: a provider needs a fixed read-only privileged invocation (`pvesh get … --output-format json`) without Ono running as root | C-02 | — (comment) |
| D-C03 | KUANG/11 remote components (§31.39 `remote-component`) are parsed but not run | C-03 | kuang, remote |
| D-C04 | Comment on #314 / #279: a provider needs a handle-consuming HTTPS credential path (`PVEAPIToken`) | C-04 | — (comment) |
| D-C05 | `network.connect` `tls` and a broker-checkable HTTP request call for provider packages | C-05, C-06 | kuang, network |
| D-C07 | *withdrawn from public drafts — confidential security triage (§4)* | C-07 | — |
| D-C08 | A contributed place kind cannot declare the `observation` identity tier | C-08 | spatial, kuang |
| D-C09 | Coverage and freshness metadata for contributed objects | C-09 | provider, kuang |
| D-C11 | Shared KUANG/11 plugin conformance runner | C-11 | kuang, plugins |
| D-C12 | Several independent, exactly scoped grants of one capability for one package ([full draft](core-requests/D-C12-independent-grants.md), supersedes the 2026-12-07 title) | C-12 | kuang, permissions |
| D-C13 | `network.close` on a completed connection quarantines the instance | C-13 | kuang, network |
| D-C14 | Read-only provider commands must declare `risk: mutate` because of their transport capability | C-14 | kuang, permissions |
| D-C15 | `network.connect` takes a caller deadline, held to the call deadline ([full draft](core-requests/D-C15-connect-deadline.md)) | C-15 | kuang, network |
| D-C16 | Remove the unmaintained `unsafe-libyaml` from the crates plugins link ([full draft](core-requests/D-C16-unmaintained-yaml.md)) | C-16 | dependencies |
| D-C17 | A package can refuse hosts below a stated core release ([full draft](core-requests/D-C17-minimum-core-version.md)) | C-17 | kuang, packaging, security |
| D-C18 | Recovery and visibility after a stateless component traps ([full draft](core-requests/D-C18-trap-recovery.md)) | C-18 | kuang, lifecycle |

Second search on 2026-12-08 against v0.9.1: all 345 core issues and 1 pull request, titles, bodies and comments, plus core ADR titles, for network.connect, grant, replace, scope, timeout, deadline, connect, unsafe-libyaml, serde_yaml, RUSTSEC, unmaintained, kuang_api, minimum version, older host, identity_tier, observation, rebind, restart, trap. No issue covers C-08, C-12, C-15, C-16, C-17 or C-18. Related only: #128, #323 (C-12); #327 / ADR-1412 (C-15, the deadline precedent); #172 / ADR-1040, #101 (C-16); #129 (C-08). The drafts D-C12 and D-C15–D-C18 are complete documents in [core-requests/](core-requests/README.md); none was filed.

Each older draft's body is the corresponding §2 entry (contract, observed limitation with the evidence case ID, consequence, proposed capability, acceptance criteria), plus the reproduction script `spikes/transport-feasibility/scripts/spike-a-local-pvesh.sh` or `spike-b-https.sh` and the case ID.

## 4. Confidential security triage

The scope-enforcement findings behind C-07 (and one related source observation) are handled confidentially. A triage dossier with evidence, reproduction instructions, affected versions and suggested remediation was prepared for the owner **outside this repository** and has not been published or filed. The core repository has GitHub private vulnerability reporting enabled; filing and disclosure are the owner's decisions. The findings are present in the core v0.9.0 candidate as well as v0.8.0; the owner was advised to triage them before tagging v0.9.0. Public documents in this repository add no further detail.

Update 2026-12-08: core v0.9.1 resolves the findings; its security advisories (GHSA-2hpr-3qh9-p844, GHSA-vcxr-mq7q-27rv, GHSA-gfcf-v53h-4gf3) were published with the release. This repository publishes no reproduction material.

## 5. Entries recorded at the v0.9.1 release baseline (2026-12-08)

### C-15 Enforceable caller deadline of `network.connect`

- **Contract, evidence, proposal, measurable acceptance.** [D-C15](core-requests/D-C15-connect-deadline.md).
- **Limitation (source, v0.9.1).** `network.connect` takes no deadline; the host resolves with a fixed 10 s timeout (`host.rs:134-142`) and connects with a fixed 10 s per address (`kuang_services.rs:1002-1010`), serially; the component is blocked meanwhile.
- **Affected.** F10 ("TCP connect ≤ 5 s"), F-G08.
- **Consequence.** Against a black-holed or slow-resolving endpoint a read can exceed the 5 s budget; only the 30 s invocation deadline bounds it.
- **Owner decision D-12 (2026-12-08).** Keep the 5 s budget; C-15 is a public-release blocker; F10 and F-G08 are not relaxed.

### C-16 Unmaintained YAML parser in the SDK

See [D-C16](core-requests/D-C16-unmaintained-yaml.md). Debt; waiver limited to RUSTSEC-2024-0449.

### C-17 Enforceable minimum core release

- **Question.** Can a KUANG/11 package refuse a core release below v0.9.1 (which fixed C-07), independently of the host API version?
- **Answer (2026-12-08): no supported mechanism.** Contract and source at v0.9.1, and a probe against the verified v0.8.0, v0.9.0 and v0.9.1 releases (`tests/real/probe_min_version.py`, evidence `evidence/v0.1.0/min-version/`):
  - *Install time:* `Manifest::check_host` compares `kuang_api` and `platforms` only; there is no release dimension. `ono_language` is parsed but not compared (diverges from `lifecycle.v1.yaml:390`).
  - *Runtime load/invocation:* the init contract carries the host API version, not the release; there is no documented call returning the host release. Inferring it from behaviour would rely on undocumented behaviour (excluded).
  - *Host API:* 11.3 on v0.7.0 through v0.9.1, so `kuang_api` cannot separate affected from fixed releases; `>=11.4` would refuse every host including v0.9.1.
  - *Unknown fields:* the `compatibility` section is closed (`deny_unknown_fields`) on all three releases, so an unknown field is refused, not ignored — fail-closed, but it also refuses v0.9.1, so it is not a usable mechanism; inventing a field is excluded.
  - *Downgrade:* after installing and granting on v0.9.1, the v0.8.0 and v0.9.0 binaries keep loading the package and answering with the stored grants.
- **Class.** Public-release blocker. The documented minimum (v0.9.1) is not enforcement and does not make the package safe on affected older cores.
- **Proposal and acceptance.** [D-C17](core-requests/D-C17-minimum-core-version.md).

### C-18 Recovery after a stateless component trap

See [D-C18](core-requests/D-C18-trap-recovery.md). Debt.
