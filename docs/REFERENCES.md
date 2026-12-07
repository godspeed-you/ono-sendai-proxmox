# Source register

Public source material consulted for the design on 2026-12-07. Links to moving branches are not an ABI pin; implementation must establish immutable revisions in COMPATIBILITY.

- [Ono core repository](https://github.com/godspeed-you/ono-sendai): README describes typed pipelines, KUANG/11 permissions, package acquisition and limits of native confinement.
- [External-system provider contract](https://github.com/godspeed-you/ono-sendai/blob/main/docs/architecture/external-system-provider.md): provider maturity, identity, scope, provenance, coverage, navigation and actions. Core remains canonical.
- [Cloud-native vision](https://github.com/godspeed-you/ono-sendai/blob/main/docs/strategy/cloud-native-vision.md): referenced by Kubernetes README; read pinned copy at preflight.
- [Kubernetes reference provider](https://github.com/godspeed-you/ono-sendai-kubernetes): README documents native package, broker capabilities, typed targets and live testing; specification at `docs/architecture/kubernetes-provider.md` (read at `ac4ef7ed` on 2026-12-07). It is built against core `e2f20eea` (pre-v0.5.0) and its baseline review lists gaps this design must not repeat.
- [PVE user management source](https://github.com/proxmox/pve-docs/blob/master/pveum.adoc): token/ACL behavior. Consult version-specific API permission definitions as well.
- [PVE API viewer](https://pve.proxmox.com/pve-docs/api-viewer/) and [PVE API overview](https://pve.proxmox.com/wiki/Proxmox_VE_API): official verification targets; direct retrieval was unavailable during preparation. Endpoint and permission tables here are proposed and must be verified against selected PVE versions and real API fixtures.

## Added at bootstrap (2026-12-07)

Pinned links use full commits; see [COMPATIBILITY](COMPATIBILITY.md) and the [bootstrap reconciliation](reviews/2026-12-07-bootstrap-reconciliation.md).

- [KUANG/11 Plugin Specification Guidelines 0.2.0](https://github.com/godspeed-you/ono-sendai/blob/b4e0f2f9769ee3a38201caa35243203f052c35ae/docs/plugins/specification-guidelines.md), [Conformance Profiles](https://github.com/godspeed-you/ono-sendai/blob/b4e0f2f9769ee3a38201caa35243203f052c35ae/docs/plugins/conformance-profiles.md), [Specification Template](https://github.com/godspeed-you/ono-sendai/blob/b4e0f2f9769ee3a38201caa35243203f052c35ae/docs/plugins/specification-template.md), [Conformance Checklist](https://github.com/godspeed-you/ono-sendai/blob/b4e0f2f9769ee3a38201caa35243203f052c35ae/docs/plugins/conformance-checklist.md) — adopted by core ADR-1500.
- [Kubernetes v0.2.3 baseline gap report](https://github.com/godspeed-you/ono-sendai/blob/b4e0f2f9769ee3a38201caa35243203f052c35ae/docs/plugins/reviews/ono-sendai-kubernetes-v0.2.3-baseline.md): credential-mediation claims, native-tier disclosure, implicit write target.
- [KUANG/11 contracts](https://github.com/godspeed-you/ono-sendai/tree/f31bd7a95e224b3670977c7b2374c21736ff68e9/docs/contracts/kuang) at `v0.8.0`: manifest, contributions, capabilities, permissions, lifecycle, protocol, errors.
- Core ADR-0573 (a request is the package's protocol over the brokered connection), ADR-1016 (no secret store, `secrets.request` issues no handle), ADR-0601 (short name and canonical id), ADR-1035 (Security Specification 01 not implemented).
- Core spatial contracts (`docs/contracts/spatial/spatial.yaml`: identity tiers, tombstones) and verbs (`docs/contracts/verbs.yaml`).

No code or live PVE operation was performed during design or bootstrap. Contract checks against the selected build pin, the SDK and a real host remain mandatory before freezing the first release spec.

## Added at architecture reconciliation (2026-12-07)

- Core at `v0.8.0` (`f31bd7a9`): `docs/contracts/kuang/protocol.v1.yaml` (`process.exec`, `network.connect`, `filesystem.read`, `secrets.request`), `capabilities.v1.yaml` (scope enforcement levels, `provider.mutate`, `relation.write`), `manifest.v1.yaml` (`runtime.kind`, `remote`), `contributions.v1.yaml` (`parent`, `roles`, `scope`, relation shapes), `docs/contracts/spatial/spatial.yaml` (identity tiers, `contributed_types`), `docs/contracts/verbs.yaml`, `docs/reference/remote-trust.md`, ADR-0599 (provider remote sessions), ADR-0601 (plugin naming); source of `ono-kuang-supervisor` (`wasm.rs`, `supervisor.rs`, `platform.rs`) and `ono-cli/src/kuang_services.rs`.
- Proxmox source (public mirrors of git.proxmox.com, branch tips listed in [pve-api-source-review](evidence/feasibility/2026-12-07/pve-api-source-review.md)): pve-manager (`PVE/CLI/pvesh.pm`, `PVE/API2.pm`, `PVE/API2/Cluster.pm`, `PVE/API2/Nodes.pm`, `PVE/API2/Network.pm`), pve-common (`RESTEnvironment.pm`), pve-access-control (`RPCEnvironment.pm`, `AccessControl.pm`), pve-storage (`API2/Storage/Config.pm`), qemu-server (`API2/Qemu.pm`), pve-container (`API2/LXC/Config.pm`).
- Toolchain: rustls 0.23 / ring 0.17 for `wasm32-wasip2`, wasi-sdk 34.0 ([wasm-toolchain](evidence/feasibility/2026-12-07/wasm-toolchain.md)).
