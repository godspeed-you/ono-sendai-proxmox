# Architecture — master design

Status: proposed baseline, 2026-12-07. Normative invariants for all releases once adopted; future feature descriptions are design constraints, not permission to implement. Exact ABI follows the pinned host contract.

## Authority

Core owns grammar, registry, typed values, stream cancellation, places, generic relations/evidence, temporal integration, permission and package lifecycle. The plugin owns PVE API translation, identity, coverage, typed schemas, PVE relationships and selected actions. The reference Kubernetes provider is an integration example, never a runtime dependency. See [source register](REFERENCES.md). No core fork or PVE-specific core types.

## Components

```mermaid
flowchart TD
  U[Ono CLI / Deck / assistant] --> H[Ono host and KUANG/11]
  H --> A[Proxmox host adapter]
  A --> D[Pure PVE domain model]
  A --> T[Bounded transport via host contract]
  T --> P[PVE REST API]
  D --> A
  A --> H
```

Logical crates proposed: `ono-provider-proxmox` for domain types, parsers, mapping, evidence rules and mock transport interface; `ono-proxmox-plugin` for SDK entry point, configuration, broker and transport adapters. `package/` contains canonical manifest/schema/target/command declarations; `scripts/` builds gates and packages. Names may be reconciled in bootstrap ADR with actual SDK. Domain layer has no Ono runtime or live network dependency. Do not duplicate schema truth in multiple hand-maintained registries; validate generated docs against dispatch.

## Instances and sessions

An instance is an explicitly enrolled logical PVE administrative domain, with persistent locally assigned instance ID, display alias, approved HTTPS origin, trust material reference, credential handle and optional verified remote fingerprint/identity evidence. A standalone node is one administrative domain; do not manufacture a multi-node cluster. Aliases, DNS and endpoint names are not identity. A changed origin or replacement cluster requires explicit rebind with new trust review; if same domain cannot be proven create a new instance ID. Do not auto-merge endpoints by cluster name. A session is scoped to one instance, principal, credential/grant epoch and requested resources. No implicit enumeration of all instances. All-provider fanout, if later supported, is an explicit host operation with per-scope coverage.

Configuration uses host-supported facilities. Conceptual fields: instance ID, alias, endpoint, credential reference, CA reference, optional expected remote identity. No credentials in example config or argv. Resolve relative paths and scopes under host policy. Validate HTTPS origin without userinfo, query, fragment or unexpected path; append only fixed `/api2/json` routes. No arbitrary URL, redirects or discovered-node connections. Explicit new connection only after relevant grants. Configuration changes invalidate sessions, caches and evidence tied to old enrollment.

## Read pipeline

Resolve scope → check grants → read version and inventory → validate envelope and types → normalize fields and native identity → emit typed values plus source/coverage → host presentation. `/cluster/resources` is an efficient inventory seed but not proof of global visibility. Fetch node or guest detail only when required; no N+1 config sweep for ordinary list. Guest config may be read in v0.2 only via allowlisted safe field projection. Never serialize full untrusted raw records. API response shape differences are adaptation concerns, not a reason to default to zeros. See [resource model](RESOURCE_MODEL.md).

## Identity and incarnation

Native VMID is cluster-scoped and survives migration/rename but can be reused. Use it as a locator, not immutable lifetime identity. Compose instance, native family and native locator; add verified incarnation if available, otherwise a conservative host observation handle with generation and continuity state. Node is placement, not guest identity. Do not invent a persistent UUID from mutable config, name, MAC or SMBIOS value; these may be cloned or changed. A complete authorized observation showing deletion retires its handle; denied/unreachable/gap only makes it unverified. After any unproven continuity (including new session unless independently verifiable), old handle cannot silently navigate or act on current object. Resolve anew through explicit selection. Within continuous observations, placement may change; preserve locator continuity but mark incarnation unverified when PVE cannot prove it. Do not assert uninterrupted identity even when polling misses rapid delete/recreate. If host cannot represent this safety distinction, gate spatial feature pending generic contract; no fake stable identity. Apply equivalent caution to node/storage/bridge names and volume IDs. Future mutation must re-read and bind exact current target plus strongest supported preconditions; block if required identity assurance cannot be achieved.

## Evidence and coverage

Each value: instance, scope, native type and locator, observed_at, source endpoint template, sanitized field reference, optional remote timestamp, source-vs-derived distinction, coverage and freshness (host-native metadata). Each relationship: endpoints, direction, evidence class, source fields, time, coverage, validity/uncertainty. Only assert provider-declared or deterministically derived facts; inferred candidates stay labeled. No IP/name-only identity equality. No topology from display strings. Stale edges are not current. Negative claims require proven relevant coverage; use `unknown` when visibility is ACL-filtered. Distinguish unsupported, missing, denied, malformed, not-found, timeout, TLS, incompatible and partial. HTTP 200 with filtered inventory is coverage of visible scope, not full administrative domain. Do not claim `deleted` on 404 alone when permissions may hide the resource.

## Cache, resource and lifecycle policy

Default explicit reads are fresh requests; request-scoped inventory reuse prevents redundant calls. No persistent disk cache, automatic all-cluster discovery or daemon in v0.1/v0.2. Host-controlled lifetime; cancel in-flight calls on cancellation, deadline, revoke or shutdown. Key any optional session cache by instance, principal, grant/config epoch, resource scope and schema version; expose age and completeness, never reuse on failure silently. No global mutable provider lock held across I/O. Bound requests, queues and parsing per [TESTING](TESTING.md). Unknown upstream enum preserved as unknown with sanitized native code. Emit diagnostics through host, not arbitrary terminal rendering.

## Spatial model (v0.2)

Datacenter/instance → node → guest/storage/bridge; a guest is also linked to its node, its configured storage and interfaces. Containment is navigation, dependency is a typed directed edge; do not conflate. Places reference host values; migration changes placement but not native locator. `enter`, `near`, `follow`, back/history and inspect are host operations; implement only actual advertised capabilities. Do not create plugin verbs mimicking host. On stale place refresh: show unknown/unavailable/tombstone, retain last known display separately; never switch scope or implicitly rebind. A configured bridge is not a verified working network path.

## Future constraints

- v0.3: bounded on-demand polling of status and tasks; no assumed PVE watch stream. UPID is a task locator, not identity for guest lifetime; distinguish local acquisition from remote timestamps, clock uncertainty, retention and poll gaps. No event causality inferred from temporal proximity.
- v0.4: explicit allowlisted single-target lifecycle and selected configuration operations only; plan/read preconditions, task tracking and verification from first write. No retry on ambiguous write. Fail closed if capability missing.
- v0.5: migration, snapshots and selected backup/recovery only when per-operation preconditions and support proved; no automatic rollback, no deletion by default. Storage/network/HA changes require separate later spec.
- v0.6: evidence export and host-controlled cross-provider links; independent authentication to guest OS, no QEMU agent shell or LXC host command escape. No automatic SSH from guessed IP. Ansible inventory export is data, not execution; no automatic provisioning.
- v1.0: audited compatibility, packaging, security and performance. Each family/operation declares actual maturity, not a blanket claim. New ABI requirements go to core as generic issues.
