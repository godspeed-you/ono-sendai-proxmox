# Architecture — master design

Status: final specification candidate, 2026-12-07 (ADR-0006 to ADR-0022; owner decisions D-03, D-04, D-10, D-11). Normative invariants for all releases once adopted; future feature descriptions are design constraints, not permission to implement. Exact ABI follows the pinned host contract (ADR-0013: core `v0.8.0` = `f31bd7a9`, `kuang-host/11.3`).

## Authority

Core owns grammar, registry, typed values, stream cancellation, places, generic relations/evidence, temporal integration, permission and package lifecycle. The plugin owns PVE API translation, identity, coverage, typed schemas, PVE relationships, transport backends and selected future actions. The reference Kubernetes provider is an integration example, never a runtime dependency or contract source. See [source register](REFERENCES.md) and [core dependency ledger](DEPENDENCIES.md). No core fork or PVE-specific core types.

## Components

```mermaid
flowchart TD
  U[Ono CLI / Deck / assistant] --> H[Ono host and KUANG/11 broker]
  H -->|invoke, typed values| C[Proxmox component T2 wasm]
  subgraph C[Proxmox component, T2 wasm-component]
    A[Host adapter: commands, targets, schemas, emission]
    D[Pure PVE domain: route allowlist, normalization, identity, coverage, relations]
    B{{Backend interface: allowlisted read}}
    BH[https-api backend: TLS + HTTP/1.1 in component]
    BL[local-pvesh backend: fixed argv]
    BR[remote-pvesh backend: future]
    A --> D --> B
    B --> BH
    B --> BL
    B -.-> BR
  end
  BH -->|network.connect tcp| H
  BL -->|process.exec| H
  H -->|TCP to configured endpoint| P[PVE REST API :8006]
  H -->|exec /usr/bin/pvesh| X[pvesh on this node]
  BR -.->|remote component via link, core C-03| R[remote Ono agent]
```

Logical crates: `ono-provider-proxmox` (pure domain: route table, parsers, normalization, identity, coverage, relation derivation, backend trait, mock transport) and `ono-proxmox-plugin` (component entry, configuration, SDK adapter, backend implementations). `package/` holds manifest, contribution and schema declarations; `scripts/` builds gates and packages; `spikes/` holds disposable prototypes only and is never a dependency. The domain layer has no Ono runtime, no I/O and no network dependency. Schema truth exists once; generated docs are validated against dispatch.

## Backends (ADR-0006)

| | https-api | local-pvesh | remote-pvesh |
|---|---|---|---|
| Transport | Brokered `network.connect` (TCP) to the configured endpoint; TLS + HTTP/1.1 in the component (ADR-0008) | Brokered `process.exec` of the absolute `pvesh` path with argv `get <route> --output-format json` | A remote component under `ono --agent` on the PVE node (core §31.39) |
| Authentication | Dedicated read-only privsep API token from a scoped token file (ADR-0007) | Runs as root@pam (P-01) | Remote policy + the remote side's identity |
| Upstream boundary | Proxmox RBAC on the token | none — root@pam bypasses ACLs (P-02) | as local-pvesh on the remote node |
| Framing | `{"data": …}` envelope | bare `data` | bare `data` |
| Status on core v0.8.0 | **Feasible** (Spike B) | **Blocked** (C-01, C-02) | **Blocked** (C-03) |
| Release | **v0.1.0 (owner decision D-11, ADR-0016 accepted)** | deferred, no version | deferred, no version |

The backend interface is one operation: `read(route: AllowlistedRoute, params: TypedParams, limits) -> Result<RawAnswer, TransportError>`, where `RawAnswer` carries bytes, framing, transport facts (backend, route, status or exit code, timing) and nothing else. The route table is the domain's; a backend cannot add routes. All parsing, normalization, coverage and error classification above the transport is shared.

Selection is explicit per instance: configuration field `backend` is required, has no default, and is never inferred, probed or changed at runtime. There is no fallback between backends (privilege and trust boundaries differ). An instance whose backend the running release does not support is refused at validation (`provider.unsupported`).

Backend-specific hazards the shared layer must not paper over:
- `local-pvesh` proxies node-scoped routes for other nodes over root SSH (P-03); any route with a `{node}` parameter is allowed only for the local node, and the backend refuses others rather than letting `pvesh` proxy them.
- `https-api` connects only to the configured host and port; `/cluster/resources` lists other nodes but never causes a connection to them.

## Instances and sessions

An instance is an explicitly enrolled logical PVE administrative domain: persistent locally assigned instance ID, display alias, **backend**, and backend-specific settings (https-api: HTTPS origin `https://<host>[:<port>]` without userinfo, query, fragment or path; its token and CA files sit at fixed paths derived from the instance id, ADR-0021). Optional verified remote identity evidence (cluster name and node fingerprints observed at enrollment) is kept for drift detection, never as identity. A standalone node is one administrative domain; do not manufacture a multi-node cluster. Aliases, DNS and endpoint names are not identity. A changed origin, backend or replacement cluster requires explicit re-enrollment; if the same domain cannot be proven, create a new instance ID. Do not auto-merge endpoints by cluster name.

A session is scoped to one instance, its backend, credential/grant epoch and requested resources. No implicit enumeration of all instances. All-provider fanout, if later supported, is an explicit host operation with per-scope coverage.

Configuration is the TOML file `~/.config/ono-proxmox/instances.toml` read through `filesystem.read` scoped to the three ADR-0021 paths (core offers packages no configuration API); no credentials in configuration, argv, environment or examples. Network grants are JIT or explicit with exact host and port, never created at installation (ADR-0022). Validate the origin strictly; append only fixed `/api2/json` routes. No arbitrary URL, redirects or discovered-node connections. Configuration changes invalidate sessions, caches and evidence tied to the old enrollment.

## Read pipeline

Resolve instance and backend → check route against the allowlist → check grants (broker) → backend read → validate framing and types → normalize fields and native locators → emit typed values with coverage and provenance fields → host presentation. `/cluster/resources` is an efficient inventory seed but not proof of global visibility (P-04). Fetch node or guest detail only when required; no N+1 config sweep for an ordinary list. Guest config may be read in v0.2 only via allowlisted safe field projection. Never serialize full untrusted raw records. API response shape differences are adaptation concerns, not a reason to default to zeros. See [resource model](RESOURCE_MODEL.md).

## Identity and incarnation (ADR-0011, ADR-0020)

**v0.1.0 declares no host place identity:** schemas carry no identity fields, so core creates no places and asserts no continuity (Spike C). The rules below govern the native locator fields in v0.1 and the places of v0.2. The provider's semantic claim is the `observation` identity tier. Native VMID is cluster-scoped and survives migration/rename but can be reused: it is a locator, not lifetime identity. Identity fields are `(instance, native_kind, locator)`; every record carries `identity_assurance` (`locator-only` in v0.1/v0.2). Node is placement, not guest identity. Do not invent a persistent UUID from mutable config, name, MAC or SMBIOS. A complete authorized observation showing deletion retires a reference to a tombstone; denied/unreachable/gap only makes it `unknown`. After unproven continuity, an old reference never silently navigates to or reads the current object: the current object is returned as a new observation with `continuity: unverified`. Core currently fixes contributed place kinds at `lifetime` (DEPENDENCIES C-08); this is a recorded deviation and blocks the v0.2 gates that need safe re-resolution. Equivalent caution applies to node, storage and bridge names and volume IDs. Future mutation must re-read and bind the exact current target plus the strongest supported preconditions.

## Evidence and coverage (ADR-0012)

Each record carries `instance`, `backend`, `source_route`, `observed_at` (local acquisition), `coverage`, `identity_assurance` and optional sanitized `diagnostics`; the host adds the package provenance stamp. Each relationship (v0.2): endpoints, direction, `evidence_class`, `source_fields`, `observed_at`, `coverage`, `continuity`. Only provider-declared or deterministically derived facts; inferred candidates stay labeled. No IP/name-only identity equality. No topology from display strings. Stale edges are not current. Negative claims require proven coverage; use `unknown` when visibility is ACL-filtered. Distinguish unsupported, missing, denied, malformed, not-found, timeout, TLS, incompatible and partial. HTTP 200 with filtered inventory is coverage of the credential's visible scope, never of the whole domain. Do not claim `deleted` on 404 alone.

## Cache, resource and lifecycle policy

Default explicit reads are fresh requests; request-scoped inventory reuse prevents redundant calls. No persistent disk cache, automatic all-cluster discovery or daemon in v0.1/v0.2. Host-controlled lifetime; cancel in-flight calls on cancellation, deadline, revoke or shutdown (https-api closes the connection; local-pvesh cannot stop a running `pvesh` on core v0.8.0, C-01). Key any optional session cache by instance, backend, grant/config epoch, resource scope and schema version; expose age and completeness, never reuse on failure silently. No global mutable lock held across I/O. Bound requests, queues and parsing per [TESTING](TESTING.md). Unknown upstream enum preserved as unknown with sanitized native code. Emit diagnostics through host, not terminal rendering.

## Spatial model (v0.2, ADR-0015)

Containment uses target `parent` (`pve-vm`/`pve-container` → `pve-node` → `pve-cluster`; node-scoped `pve-storage` and `pve-network` → `pve-node`; `pve-volume` → `pve-storage` view) with schema scope dimensions `[instance, node]`. Dependencies are separate relation shapes (runs-on, attached-volume, volume-on-storage, attached-network). Roles: `workload`, `compute-node`, `storage`. Navigation is core's: `enter`, `leave`, `up`, `back`, `trail`, `look`, `map`, `near`, `follow`, `inspect`; no plugin verbs and no `history` verb. On stale place refresh: tombstone/unknown, retain last known display separately; never switch scope or implicitly rebind. A configured bridge is not a verified working network path.

## Untrusted content

Names, descriptions, tags, notes and any other provider-controlled text are data. They are never instructions, authorization or command fragments, never evaluated, and never used to select routes, hosts or files. Rendering escapes are the host's job; the plugin passes values unchanged in typed fields (spike fixture with an injection-like name and an ANSI escape, A03/B03).

## Future constraints

- v0.3: bounded on-demand polling of status and tasks; no assumed PVE watch stream. UPID is a task locator, not identity for guest lifetime; distinguish local acquisition from remote timestamps, clock uncertainty, retention and poll gaps. No event causality inferred from temporal proximity.
- v0.4: explicit allowlisted single-target lifecycle and selected configuration operations only, through the canonical action contract (`provider.mutate`, v0.6 change contracts); plan/read preconditions, task tracking and verification from the first write. No retry on ambiguous write. Fail closed if capability missing. A write-capable token is a separate credential from the read token.
- v0.5: migration, snapshots and selected backup/recovery only when per-operation preconditions and support are proved; no automatic rollback, no deletion by default.
- v0.6: evidence export and host-controlled cross-provider links; independent authentication to guest OS, no QEMU agent shell or LXC host command escape. No automatic SSH from guessed IP. Ansible inventory export is data, not execution.
- v1.0: audited compatibility, packaging, security and performance. Each family/operation declares actual maturity. New ABI requirements go to core as generic issues ([DEPENDENCIES](DEPENDENCIES.md)).
- Backends: `local-pvesh` becomes eligible only after core C-01 and C-02; `remote-pvesh` after C-03. Both reuse the domain unchanged.
