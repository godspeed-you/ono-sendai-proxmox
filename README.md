# Ono-Sendai Proxmox

Proxmox VE as typed objects, relationships and places inside Ono-Sendai.

This repository specifies an independent KUANG/11 external-system provider. It is not a wrapper around `qm`, `pct`, `pvesh` or the Proxmox web UI; `pvesh` may only ever serve as an internal, fixed-argument transport. The provider will discover QEMU virtual machines, LXC containers, nodes, storage and networks and expose them through Ono's existing typed language and spatial model. One shared domain sits behind explicit, per-instance transport backends — `https-api` (PVE REST API, the only backend of v0.1.0), and the deferred `local-pvesh` and `remote-pvesh` ([ADR-0006](docs/adr/0006-transport-agnostic-backends.md)). The package is a T2 WASM component.

**Status:** v0.1.0 specification frozen (2026-12-07); implementation is an **integration candidate** on branch `implementation-v010`, tested against Ono v0.9.1 (release baseline) and local fixtures only — no live Proxmox test yet, not released. See the [user guide](docs/USER-GUIDE.md) and [evidence](docs/evidence/v0.1.0/README.md). v0.1.0 uses only the `https-api` backend ([ADR-0016](docs/adr/0016-release-strategy.md)); v0.2.0 (spatial) waits for core identity semantics. All examples describe intended behavior, not currently available commands. See [STATE](docs/STATE.md) for verified progress.

## Design

- [Vision](docs/VISION.md) · [Architecture](docs/ARCHITECTURE.md) · [Resource model](docs/RESOURCE_MODEL.md)
- [Roadmap](docs/ROADMAP.md) · [Compatibility](docs/COMPATIBILITY.md) · [Security](SECURITY.md)
- [Foundation v0.1.0](docs/specs/v0.1.0-foundation/SPEC.md) · [Spatial v0.2.0](docs/specs/v0.2.0-spatial/SPEC.md)
- [Testing](docs/TESTING.md) · [Coverage](docs/COVERAGE.md) · [Decisions](docs/adr/README.md)
- [Plugin specification](docs/specs/PLUGIN-SPECIFICATION.md) · [Core dependencies](docs/DEPENDENCIES.md)
- [Test lab](docs/TEST-LAB.md)
- Reviews: [final specification readiness](docs/reviews/2026-12-07-final-specification-readiness.md) · [bootstrap reconciliation](docs/reviews/2026-12-07-bootstrap-reconciliation.md) · [architecture and feasibility](docs/reviews/2026-12-07-architecture-feasibility.md) · [feasibility evidence](docs/evidence/feasibility/2026-12-07/README.md)

## Development

Start with [AGENTS.md](AGENTS.md), then [the bootstrap prompt](docs/prompts/IMPLEMENT-v0.1.0.md). The release gate must test the actual plugin through the actual Ono host as well as deterministic API fixtures. No production cluster is required or permitted for automated testing. Read [CONTRIBUTING.md](CONTRIBUTING.md).

The [Ono core](https://github.com/godspeed-you/ono-sendai) owns the language, provider contract and KUANG/11 runtime. [Ono-Sendai Kubernetes](https://github.com/godspeed-you/ono-sendai-kubernetes) is the reference integration, not a dependency. Plugin specifications follow the [KUANG/11 Plugin Specification Guidelines](https://github.com/godspeed-you/ono-sendai/blob/b4e0f2f9769ee3a38201caa35243203f052c35ae/docs/plugins/specification-guidelines.md) 0.2.0 (pinned by commit; see [Compatibility](docs/COMPATIBILITY.md)). This repository owns only Proxmox-specific behavior. Not affiliated with Proxmox Server Solutions GmbH.

Licensed under the [Apache License 2.0](LICENSE) ([ADR-0005](docs/adr/0005-apache-2-0-license.md)). Contributions are accepted under the same license. Publishing distributable artifacts additionally requires the signing and release decisions recorded in [STATE](docs/STATE.md).
