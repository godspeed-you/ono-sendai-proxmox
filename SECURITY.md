# Security model and reporting

Status: final specification candidate 2026-12-07 against core `v0.8.0` and the feasibility spikes ([evidence](docs/evidence/feasibility/2026-12-07/README.md)). Decisions: ADR-0007 (credentials), ADR-0008/0019 (TLS), ADR-0009 (isolation), ADR-0010 (read-only layers), ADR-0011/0020 (identity), ADR-0021 (configuration), ADR-0022 (network permissions), ADR-0018 (signing). v0.1.0 has one backend, `https-api` (D-11). Missing core prerequisites: [DEPENDENCIES](docs/DEPENDENCIES.md).

## Boundaries

The PVE API is a privileged infrastructure interface. Treat remote payloads, names, descriptions, tags, notes and configuration as untrusted data, including text that looks like assistant instructions. No execution, prompt evaluation or terminal escape injection. v0.1 and v0.2 are strictly read-only: only allowlisted GET routes, no arbitrary HTTP or API passthrough, no guest shell. No plugin write path exists in these releases regardless of the credential's upstream privileges.

## Threat model (PSG-040)

**Assets:** PVE API token (https-api); the inventory and configuration data read (guest names, node addresses, storage configuration); the integrity of the operator's view (coverage, identity); root access on a PVE node (local-pvesh); the operator's Ono grants.

**Actors and trust:** the operator (trusted, makes grant decisions); Ono core and broker (trusted computing base for scopes it enforces); this component (trusted for plugin-side rules, sandboxed at T2); the PVE API server and its data (authenticated by TLS, content untrusted); other tenants' resources visible through shared PVE (untrusted content); network attackers between Ono and PVE; a compromised or buggy component (must stay inside broker scopes).

**Entry points:** configuration files, token and CA files, API responses (headers, JSON, sizes, timing), `pvesh` stdout/exit (local-pvesh), user-supplied command options, host protocol messages.

**Data flow (https-api):** token file → (scoped `filesystem.read`) → component memory → TLS session over brokered TCP → PVE. Response → bounded parse → typed records → host. Nothing flows back to disk.

| ID | Threat | Mitigation | Enforced by | Residual risk |
|---|---|---|---|---|
| T-01 | Token disclosure via values, errors, logs, audit, history, argv, env | Token never placed in records or diagnostics; `Debug` redacts; dropped after request construction; canary tests | Plugin; tested (B18/B19) | Token is in component memory during a call (no core mediation, C-04) |
| T-02 | MITM / server impersonation | rustls chain + hostname verification against the instance CA; no insecure mode; no request before verification | Plugin (ADR-0008); tested B06/B07/B16 | Plugin-side, not host-side (C-05) |
| T-03 | Connection to unintended hosts or ports (SSRF, redirect, discovered node) | Fixed configured origin; no redirects; no install-time network grant; every grant names exact host and port (ADR-0022) | Broker (destination) + plugin; tested B08/B09/B13 | Core scope-enforcement findings under confidential triage (C-07); public release blocked until a stable core resolves them (ADR-0017). Plugin rules do not replace the core boundary |
| T-04 | Mutation through the read credential | GET-only, route allowlist, no `provider.mutate`, audit-only token role | Plugin (method/route), host (`provider.mutate` family), Proxmox RBAC (token) | Broker cannot see methods (C-06) |
| T-05 | Reading unintended local files | `filesystem.read` scoped to the instance's token and CA paths | Broker; tested B10 | none known |
| T-06 | Hostile response content (oversize, deep JSON, injection-like names, escapes) | Size/depth/time ceilings; strict typing; values passed as data | Plugin; tested B14/B15, A03 | Rendering safety is the host's |
| T-07 | Header/request injection through the token file | Strict single-line token grammar | Plugin; tested B11 | none known |
| T-08 | Silent completeness claims (filtered ACLs read as "empty") | `coverage` field, never `complete`; distinct denial/unreachable/partial | Plugin | Semantics depend on consumers reading the field (C-09) |
| T-09 | Silent rebinding to a recreated VMID | v0.1: no places at all (identity-less schemas, ADR-0020; Spike C); v0.2: observation identity | Host (no place exists) | v0.2 blocked until core supports observation-tier places (C-08) |
| T-10 | Root API access via local-pvesh | Not shipped; would need core privilege mediation | OS (EUID 0 check, NoNewPrivs) | n/a while deferred |
| T-11 | Unbounded child process (local-pvesh) | Plugin deadline | Plugin only; cancellation does not stop the child (A09b, C-01) | n/a while deferred |
| T-12 | Compromised component code | T2 sandbox: no own FS/network/env; broker scopes are the only paths | Runtime + broker | Within scopes the component can do anything its grants allow, including sending any bytes to the granted host:port |
| T-13 | Supply chain (crates, wasi-sdk, crypto provider) | Pinned lockfile, `cargo deny`/`cargo audit`, pinned toolchain and wasi-sdk digest, signed package | CI + release review | Crypto provider runs in WASM (ADR-0008) |

## Enforcement matrix (PSG-042)

Only `broker` enforcement may be presented as a security boundary. Execution tier: **T2 `wasm-component` / `wasm`** for the component (ADR-0009); a `process.exec` child is native-confined with the user's authority (C-10).

| Claim | Layer | Enforcement level | Available on core v0.8.0 | Evidence |
|---|---|---|---|---|
| Component cannot open files or sockets except through the broker | WASM runtime | runtime | yes | `wasm.rs` (core), A01 |
| Only the configured host name and port are reachable | Broker `network.connect` scope with exact host and port | broker | yes for exact grants (B08, B09); contract deviations under confidential triage (C-07) | B08, B09 |
| Only the token and CA files are readable | Broker `filesystem.read` scope | broker | yes | B10 |
| TLS chain and hostname verified | Plugin | advisory (plugin code) | yes | B06, B07, B16 |
| Only GET, only allowlisted routes | Plugin | advisory (plugin code) | yes | B04, B05, B17 |
| No mutating contribution can run | Host `provider.mutate` family check | broker | yes (none declared) | manifest review |
| Upstream least privilege | Proxmox RBAC on the token | upstream | yes (operator setup) | F-G10 (live, NOT RUN) |
| Token never handled by plugin | Credential mediation | — | **no** (C-04) | — |
| Kernel filesystem/network isolation of children | `native-isolated` | — | **no** (#313) | — |

## Credential and privilege lifecycle (PSG-043, PSG-045)

**https-api.** Operator creates a dedicated user (e.g. `ono-ro@pve`) and a **privilege-separated** API token, assigns an audit-only custom role (v0.1: `Sys.Audit`, `VM.Audit`, `Datastore.Audit`) on the intended ACL paths, and writes `USER@REALM!TOKENID=SECRET` to `~/.config/ono-proxmox/credentials/<instance-id>.token`, owned by the Ono user, mode 0600 (ADR-0021). Installation grants `filesystem.read` for exactly the configuration file and the credential and CA directories; network access is granted per endpoint with exact host and port (ADR-0022) — never decide the network permission without both. Per call the plugin reads the file, validates it, builds the `Authorization: PVEAPIToken=…` header in memory, sends one request and drops it; nothing is cached across invocations. Rotation: replace the file; the next call uses it. Revocation: delete the token in PVE (next call fails `401`, reported as authentication failure, not retried) and/or revoke the Ono grant (`filesystem.read` or `network.connect`), which the broker enforces on the next call. Removal of the package removes its grants; the token file is the operator's and stays. Never recommend root, `root@pam` tokens, administrator roles or non-privsep tokens.

**local-pvesh (deferred).** Needs EUID 0; Ono must not run as root; no sudo rule, setuid helper or privileged daemon is installed or recommended without owner approval. Any future design goes through core privilege mediation (C-02).

**remote-pvesh (deferred).** Remote authority is the remote agent's policy intersected with local grants (core §31.40); private keys are never handed to the plugin (C-03).

## Data classification and egress (PSG-044)

Inventory data (names, statuses, sizes, node names) is operational data of the operator's infrastructure: emitted as typed values, retained only as the host retains values. Storage configuration (`/storage`: paths, server addresses, user names) and guest configuration (v0.2) are sensitive: only allowlisted fields leave the plugin. The only egress destination is the configured PVE endpoint. Audit entries the host writes contain destinations and programs, never tokens.

## Native and WASM confinement

The component runs in the WASM tier: no descriptors, filesystem, network or environment of its own; memory bounded; CPU preempted but not capped. A `process.exec` child (local-pvesh only) runs as a native process of the Ono user with rlimits, a new session and `no_new_privs`, but no filesystem or network isolation. Do not implement private enforcement inside the provider. Packages are signed and verified through the host's normal trust model; installation is acquisition, not authorization.

## Future mutation boundary

Separate explicit operation grants, exact target identity, current authorization and preconditions; canonical action declarations (`provider.mutate`, v0.6 change contracts). Plan must not perform writes; no universal PVE dry-run is assumed. Task receipt is not success; poll its terminal result and re-read actual state. Indeterminate execution stays indeterminate; never blindly retry. Recovery is an independently authorized operation, not a promise of atomic rollback. A write-capable token is a separate credential. Do not expose mutation commands until their release spec and gates pass.

## Reporting

GitHub private vulnerability reporting is not enabled on this repository yet (checked 2026-12-07). Enabling it is an **owner prerequisite for the first public release** (D-10; gate F-G15); repository security settings are changed only by the owner. Until then, contact the maintainer privately through the repository's published contact mechanism. Do not post tokens or exploitable details in public issues. Do not invent an address or SLA.
