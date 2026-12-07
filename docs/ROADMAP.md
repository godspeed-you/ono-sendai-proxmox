# Release roadmap

Only v0.1.0 and v0.2.0 have detailed requirement sets; v0.1.0 is awaiting the owner's freeze, v0.2.0 is blocked on core identity semantics. Everything later is a planning hypothesis. Core maturity numbers are not version numbers; use the pinned provider contract to assess each resource family.

| Release | Outcome | Prerequisite | Scope boundary |
|---|---|---|---|
| 0.1.0 | HTTPS Foundation and Discovery | Owner-approved spec (D-11: `https-api` only, T2); development against core v0.8.0; public release on a stable core that resolves the release-blocking security findings (ADR-0017) | Read-only cluster, nodes, VM, CT, storage via `https-api` only |
| 0.2.0 | Spatial Integration | 0.1 accepted; **correct core identity semantics for contributed places** (C-08) | Read-only graph, volume refs, bridges, place lifecycle |
| 0.3.0 | Live and Temporal Integration | 0.2 review; generic live/temporal contract | Bounded polling, task feed, gap-aware changes; no full metrics history |
| 0.4.0 | Infrastructure Operations | Task tracking, permissions, preconditions; EXE profile | Start, graceful shutdown, selected reboot and supported config; no generic API write or bulk action |
| 0.5.0 | Safe Change Management | 0.4 action evidence; safe plans | Migration, selected snapshots/backups, explicit recover; destructive ops separate opt-in if justified |
| 0.6.0 | Cross-System Integration | Generic identity and remote-link contracts | Linux/SSH links, Kubernetes identity evidence, Ansible inventory data; no implicit execution |
| future (no version) | Alternative `pvesh` backends (`local-pvesh`, `remote-pvesh`) | Core restricted process execution (C-01), privilege mediation (C-02), plugin remote contexts (C-03) | Same domain and resource model; never a fallback |
| 1.0.0 | Production Readiness | All declared capabilities independently verified | Version matrix, packaging, upgrade, performance, documentation, threat review |

Alternative backends carry no binding version; each enters through a reviewed spec amendment once its core prerequisites are released.

## Review checkpoint after 0.2

Measure actual API calls, latency, memory, permission filtering, identity uncertainty and graph coverage on standalone and clustered PVE. Compare plugin behavior with Kubernetes and core guidelines. Review SDK gaps, duplicated code and whether a generic abstraction is justified. Write ADRs and feedback issues; no speculative core rewrite. Decide whether to retain or split later releases. Then elaborate v0.3, freeze and implement it. A feature not listed above (e.g. SDN, firewall changes, HA control, provisioning, cloning, deletion, restore, pools) may be proposed in a later detailed spec but is not promised by 1.0. Do not equate release readiness with API parity.

## Release definition

Every release needs scope-specific acceptance IDs, coverage and live evidence, signed verifiable package, pinned compatibility, reference/user documentation, migration notes, and owner release decision. A missing required core capability is a blocker, not license to downgrade acceptance. Version bumps after v0.2 may be revisited based on review.
