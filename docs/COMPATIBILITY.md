# Compatibility and baseline lock

No compatibility claim is verified yet. Proposed first test range: PVE 8.x and 9.x, with a maintained patch release in each major selected by the implementer and owner before spec freeze. If upstream maintenance or lab availability invalidates this range, propose a documented owner-approved change; do not silently narrow it. Record API version, PVE package versions, test topology and exact image/checksum. Unsupported versions fail visibly unless a documented experimental read-only opt-in is added by spec change.

Initial platform target: Linux x86_64; arm64 host package is future until tested. PVE guest architecture is not a requirement on Ono. No Windows claim. Use compatible Rust toolchain from pinned upstream, no mutable git dependency or floating action version. Runtime and build compatibility may differ; test the minimum advertised host and the intended current host. Do not assume the reference Kubernetes version constraints apply to Proxmox.

Upstream facts below were verified read-only on 2026-12-07 ([bootstrap reconciliation](reviews/2026-12-07-bootstrap-reconciliation.md) §4). "Verified" means the source was read at the stated revision; it is not a tested compatibility claim. The build pin is chosen and locked at v0.1 Phase A.

| Item | Status/value |
|---|---|
| Core repository | https://github.com/godspeed-you/ono-sendai (MIT) |
| Core commit / release | Candidate: newest published tag at Phase A. Verified 2026-12-07: `v0.8.0` = `f31bd7a95e224b3670977c7b2374c21736ff68e9` (= `origin/main`). Unreleased 0.9 line on `implementation-v090` at `b4e0f2f9769ee3a38201caa35243203f052c35ae`. Selection open (Q-07). |
| Plugin guidelines | KUANG/11 Plugin Specification Guidelines 0.2.0, Conformance Profiles 0.2.0, Template, Checklist — `docs/plugins/` at core commit `b4e0f2f9769ee3a38201caa35243203f052c35ae` (ADR-1500, adopted 2026-12-06). Not yet on `main` or a tag; pin by full commit, never by branch (guidelines §1.2). Guideline baseline: core `v0.8.0`. |
| Provider contract | `docs/architecture/external-system-provider.md` (maturity Levels 0–5 §5, 20 invariants §3). Digest UNRESOLVED until the build pin is chosen. |
| KUANG/11 contracts | `docs/contracts/kuang/*.v1.yaml`, `docs/contracts/capabilities.yaml`, `docs/contracts/hardening/kuang_confinement_controls.yaml`, `docs/contracts/spatial/`, `docs/contracts/temporal/`, K11P/K11A in `docs/specs/kuang11/` |
| Host API / manifest format | `kuang-host/11.3` (core `v0.8.0` and `b4e0f2f9`); manifest `format: kuang-package/2`; declared range (`kuang_api`) UNRESOLVED |
| SDK | `ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value` — core workspace crates, not on crates.io; consumed by git `rev` (reference pattern). Exact rev UNRESOLVED |
| Isolation / execution tier | UNRESOLVED (Q-03): T1 `native-process` / `native-confined` or T2 `wasm-component` / `wasm` |
| Network, TLS, credentials | Verified constraints: brokered `network.connect` carries bytes; no host HTTP, no host TLS (ADR-0573); no secret store or usable handle (ADR-1016). Design open (Q-01, Q-02) |
| Reference plugin revision | `ono-sendai-kubernetes` `ac4ef7edcab7ab8924a24e9479db458441f20eab` (v0.2.3 + README commits; Apache-2.0), built against core `e2f20eea` (pre-v0.5.0) — integration example only, not a contract source |
| Rust toolchain / target | `1.95` (core `rust-toolchain.toml`); target linux-amd64 proposed, depends on Q-03 |
| This repository | Apache License 2.0 (ADR-0005); crates declare `license = "Apache-2.0"` |
| PVE 8 patch / image digest | UNRESOLVED |
| PVE 9 patch / image digest | UNRESOLVED |
| Minimum / current host test | NOT RUN |

## Baseline acceptance

Preflight records `git rev-parse HEAD`, tag if any, actual source paths, SHA256 of relevant contracts, SDK dependency resolution, ABI bindings, actual PVE schema routes and permission conditions, supported host OS. Run minimal host handshake, manifest validation, authenticated broker transport and registry probe with test credentials before full implementation. If generic guideline documents conflict with this draft, propose revision and obtain owner approval. Lock selected revisions in repo and CI; update through reviewed ADR with regressions. Record exact tested versions in every release note; no claims for untested versions.
