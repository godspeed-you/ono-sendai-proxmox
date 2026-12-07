# ADR-0013: Core, SDK and guideline pins (Q-07)

Date: 2026-12-07
Status: Accepted
Amended by: ADR-0017 (v0.8.0 is the development baseline; public release requires a stable core that resolves the release-blocking findings).

## Decision

- **Core / SDK:** newest published stable release **Ono v0.8.0** — tag `v0.8.0` = `f31bd7a95e224b3670977c7b2374c21736ff68e9` (GitHub release "Latest", 2026-12-06). SDK crates `ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value` by git `rev` at that commit; host API `kuang-host/11.3`; manifest `kuang-package/2`; Rust 1.95.
- **Guidelines:** KUANG/11 Plugin Specification Guidelines 0.2.0, Profiles 0.2.0, Template, Checklist, cited by immutable commit `b4e0f2f9769ee3a38201caa35243203f052c35ae` (branch `implementation-v090`; not on a tag). Verified unchanged at the later branch head `bd50cfd7` for `docs/plugins/` and `docs/contracts/`. The guidelines' own baseline is v0.8.0, matching the Core pin.
- **Contract differences checked:** between `v0.8.0` and `b4e0f2f9`, `docs/contracts/` differs only in `hardening/limits.yaml` (the core binary size budget, ADR-1481, after a `serde_json` 1.0.157 update for RUSTSEC-2026-0649/-0650), and the SDK crates only in the example plugin; the KUANG/11 protocol, capability, manifest and SDK contracts are identical; `kuang-host/11.3` on both. The 0.9 line is unreleased and is not a pin.
- **Dependency floor:** the provider's own lockfile must resolve `serde_json >= 1.0.157` (the spike lockfile does); the advisories are fixed in the dependency, not in core's pin.
- The declared range is proposed as `kuang_api: ">=11.3 <12"` and `ono >= 0.8.0, < 0.9.0` until a newer release is tested; unsupported combinations refuse to load (`package.incompatible`).
- Updates happen by ADR with a re-run of the transport spikes or their production successors.

## Verification

F-G00 records the pins and digests; CI pins the same revision. IDs F01, F13, F14.
