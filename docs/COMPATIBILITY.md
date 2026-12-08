# Compatibility and baseline lock

Pins decided in [ADR-0013](adr/0013-compatibility-pins.md); facts verified on 2026-12-07 ([bootstrap reconciliation](reviews/2026-12-07-bootstrap-reconciliation.md), [architecture and feasibility review](reviews/2026-12-07-architecture-feasibility.md)). "Verified" means read or executed at the stated revision; it is not a tested compatibility claim. No support claim exists until a release gate passes.

## Ono core, SDK and guidelines

| Item | Value | State |
|---|---|---|
| Core repository | https://github.com/godspeed-you/ono-sendai (MIT) | — |
| Core pin | **v0.8.0** = `f31bd7a95e224b3670977c7b2374c21736ff68e9`, newest published stable release (GitHub "Latest", 2026-12-06) | **Development baseline** (ADR-0013, ADR-0017); release binary executed in the spikes |
| Release baseline | **v0.9.1** = `160376064d16073845bc694bbb4cd8dcd3d3b43e` (https://github.com/godspeed-you/ono-sendai/releases/tag/v0.9.1) | **Accepted** (ADR-0023); released 2026-12-08 as tag `v0.9.1` on the pinned commit; artifacts verified (Sigstore, provenance); gate PASS on the released binary |
| 0.9 line | Tag `v0.9.0` exists on `bd50cfd7` (no GitHub release object when checked, 2026-12-07); KUANG/11 supervisor, policy, CLI host services and capability/permission/protocol contracts byte-identical to v0.8.0 | Not adopted; not assumed to add capabilities (ADR-0017) |
| Development-baseline runtime tested | ono 0.8.0 release binary, sha256 `ba7b0e73…7e75`; implementation `787d492`; component sha256 `85547576…3c04` | Gate run 2026-12-07 (`docs/evidence/v0.1.0/`) |
| Release-baseline runtime tested | ono 0.9.1 release binary from `ono_0.9.1_amd64.deb` (sha256 `26c3e277…d7d6`), binary sha256 `ed847347bab2889ff22fc1a23223680d4927c9a12ce774ae1d9ad6d3254de746`, `kuang-compile` sha256 `53f3dfc7d8d8e55c739d6815382cbbc7e8144bbc09d5164f8977297beb4697c8`; implementation `2fa46a4`; component sha256 `6e6dd93a99457192880f93423f6eed7809c3174d6b1df1b01b9ae52df12dc762` | Gate run 2026-12-08 (`docs/evidence/v0.1.0/gate-release-baseline/`) |
| SDK / protocol / value crates | `ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value`, `ono-core` by git `rev` = release-baseline pin (`16037606`); not on crates.io | Built for `wasm32-wasip2` (W-05) |
| Host API | `kuang-host/11.3`; proposed manifest range `kuang_api: ">=11.3 <12"` | Verified in source; range to freeze at Phase A |
| Manifest format | `kuang-package/2` (`/1` also read) | Verified |
| Runtime kind / tiers | `wasm-component` (T2) / execution tier `wasm` (ADR-0009) | Executed (A01) |
| Plugin guidelines | Specification Guidelines 0.2.0, Conformance Profiles 0.2.0, Template, Checklist at `b4e0f2f9769ee3a38201caa35243203f052c35ae` (`docs/plugins/`, ADR-1500); unchanged at `bd50cfd7`; not on any tag | Pinned by commit |
| Contract delta v0.8.0 → `b4e0f2f9` | `docs/contracts/hardening/limits.yaml` only (core binary budget); KUANG/11 contracts identical | Verified (git diff) |
| Rust toolchain | 1.95.0 (`rust-toolchain.toml`, exact since 2026-12-08; core uses 1.95) | Used by the gate and CI |
| Gate and CI tools | `scripts/pins.env`: cosign v3.1.6, cargo-deny 0.20.2, cargo-audit 0.22.2 (release archives, sha256-pinned), `kuang-sign` built from core `16037606` with `--locked`; GitHub actions pinned by commit in `.github/workflows/ci.yml` | Verified by digest at every run (`scripts/fetch-tools.sh`) |
| Older Ono releases for the minimum-version probe | v0.9.0 (`bd50cfd7`) and v0.8.0 (`f31bd7a9`), deb digests in `scripts/pins.env`, Sigstore- and provenance-verified (`scripts/fetch-ono.sh`) | Used only to show that the minimum cannot be enforced (C-17); not supported |
| WASM C toolchain | wasi-sdk (spikes: 34.0, observed digest in evidence) for `ring` | Required for builds (W-01/W-02) |
| Dependency floor | `serde_json >= 1.0.157` (RUSTSEC-2026-0649/-0650) | Spike lockfile complies |
| Reference plugin | `ono-sendai-kubernetes` `ac4ef7ed` (v0.2.3 + README commits; Apache-2.0), built against core `e2f20eea` (pre-v0.5.0) | Integration example only |
| This repository | Apache License 2.0 (ADR-0005) | — |

Declared Ono range: `ono >= 0.9.1, < 0.10.0` (ADR-0023); tested: ono 0.9.1 (release baseline) and 0.8.0 (development baseline, affected by C-07, not supported). The manifest cannot enforce the minimum: v0.9.1 serves host API 11.3 like v0.8.0, so older hosts load the package (documented in the user guide and release notes). Verified 2026-12-08 against the released v0.8.0 and v0.9.0 binaries (`tests/real/probe_min_version.py`): both install and run the package, a downgrade after install keeps answering, an unknown `compatibility` field is refused by every host (closed section) and `ono_language` is not checked. KUANG/11 has no supported minimum-release mechanism; this is the public-release blocker C-17 ([D-C17](core-requests/D-C17-minimum-core-version.md)), and a documented minimum does not make the package safe on affected older cores. A host outside `kuang_api` refuses to load the package (`package.incompatible`).

## Proxmox VE

| Item | PVE 9 | PVE 8 |
|---|---|---|
| Source line read | pve-manager `master` 9.3.1 (trixie), `e14bdc9a` | pve-manager `stable-8` 8.4.22 (bookworm), `5aee9c09` |
| v0.1 routes present with expected permissions | `/version` (any authenticated user, P-10), `/cluster/status` (`Sys.Audit` on `/`), `/cluster/resources` (per-row ACL filter), `/nodes` (per-entry filter) — source-verified (P-04, P-06, P-07) | same |
| `/cluster/resources` row types | `node, storage, pool, qemu, lxc, openvz, sdn, network` | `node, storage, pool, qemu, lxc, openvz, sdn` |
| Exact patch releases and image digests for the test matrix | recorded at lab provisioning ([TEST-LAB](TEST-LAB.md) §9; D-03 decided: dedicated isolated lab, nested virtualization) | same |
| Live behaviour (tokens, privsep, ACL effects, TLS defaults) | NOT RUN | NOT RUN |

Proposed matrix (unchanged from bootstrap): one maintained patch release of PVE 8 and of PVE 9; standalone on each, clustered on at least one. Unsupported PVE versions fail visibly (`/version` check) unless a documented experimental opt-in is added by spec change.

## Backend compatibility

| Backend | Requirements | v0.1 status |
|---|---|---|
| https-api | Reachable HTTPS endpoint (default port 8006), CA for its certificate, privsep audit token | **v0.1.0 backend** (D-11) |
| local-pvesh | Runs on a PVE node; `pvesh` requires EUID 0 (P-01) | Deferred — blocked by core C-01/C-02 |
| remote-pvesh | Ono link to a PVE node with a remote component | Deferred — blocked by core C-03 |

## Platforms

Component: `wasm32-wasip2`, platform-independent as an artifact; each host platform (`linux-amd64`, `linux-arm64`) is claimed only after a real-host run on it. No Windows or macOS claim.

## Baseline acceptance

Preflight (F-G00) records the pins above, the SHA-256 of `external-system-provider.md` and the KUANG/11 contracts at the pin, SDK resolution in `Cargo.lock`, the actual PVE routes and permissions on the selected versions, and the host OS. Lock selected revisions in repo and CI; update through a reviewed ADR with regressions. Record exact tested versions in every release note; no claims for untested versions.
