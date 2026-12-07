# State

Date: 2026-12-07. Phase: specification bootstrap complete; v0.1.0 Phase A not started. No code, tests, package, tag, release branch, issue or milestone exists. All acceptance IDs are NOT RUN. Specification readiness (guidelines checklist §A): **DRAFT**.

## Bootstrap record

- Repository `godspeed-you/ono-sendai-proxmox`, branch `main`. Pre-existing history preserved: `f1a1d99` (Initial commit, Apache-2.0 `LICENSE`), `d34953d` (placeholder README, `.gitignore`).
- Design bundle `ono-sendai-proxmox-bootstrap.zip` (sha256 `c3a6ad96e1c07ce600208aa4900d2c7b23b2ff5d4dfcd9fc113c470761eb9887`, 31 files) imported at repository root; README and `.gitignore` reconciled with the existing files; license statements updated to Apache-2.0 (ADR-0005).
- Upstream verified read-only on 2026-12-07 against core `v0.8.0` (`f31bd7a9`), core `implementation-v090` (`b4e0f2f9`, plugin guidelines 0.2.0) and the Kubernetes reference (`ac4ef7ed`). Results: [bootstrap reconciliation](reviews/2026-12-07-bootstrap-reconciliation.md).
- The archive checksum is provenance only; it is not a spec freeze (BOOTSTRAP).

## Next

1. Owner review of the bootstrap commit and the open questions below; adopt or amend ADR-0001–0004.
2. Start v0.1 with `docs/prompts/IMPLEMENT-v0.1.0.md` on `implementation-v010`. Phase A: pin core/SDK/guidelines, resolve Q-01–Q-08, add the PSG-004 contract map, profile and tier declaration, threat model (PSG-040) and AI exposure statement (PSG-060–062), bind fields/flags to the host registry, then freeze SPEC/ACCEPTANCE checksums.
3. Implement and verify v0.1; do not begin v0.2 automatically. Review foundation, then resolve Q-09/Q-10, freeze the spatial spec and implement it separately.

## Owner decisions and blockers

| ID | Item | State / owner |
|---|---|---|
| D-01 | Plugin license | **Closed 2026-12-07:** Apache License 2.0, established at repository creation ([ADR-0005](adr/0005-apache-2-0-license.md)). |
| D-02 | Exact Ono release/commit, SDK, plugin guidelines, package format and broker semantics | Partly verified (COMPATIBILITY). Baseline choice open: Q-07. Broker semantics contradict bundle assumptions: Q-01–Q-04. |
| D-03 | PVE 8/9 patch targets and standalone/clustered lab | Open. Agent proposes; owner provides/approves isolated lab. |
| D-04 | Signing publisher, trust enrollment and publication workflow | Open. Owner before release. |
| D-05 | Host representation of identity assurance and coverage | Refined: core offers provider-level identity tiers and tombstones, no per-object assurance or coverage metadata (Q-05, Q-06). Blocks F05/F06/F07 freeze. |
| D-06 | Resource limits beyond conservative AGENTS defaults | Open. Owner may supply machine-specific limits. |
| D-07 | Credential path without a core secret store (Q-01) and plugin-side TLS/HTTP (Q-02) | Open. Blocks v0.1 freeze. |
| D-08 | Isolation tier T1 `native-process` vs T2 `wasm-component` (Q-03) | Open. Blocks v0.1 freeze and platform matrix. |
| D-09 | Package identity `io.github.godspeed-you.proxmox` / short name `proxmox` (Q-08) | Proposed. |
| D-10 | Security reporting channel (Q-11); private vulnerability reporting is disabled | Open. Owner before first public release. |

## Current work and evidence

None. Add entries with requirement, commit, test command, status PASS/FAIL/BLOCKED/NOT RUN and evidence path. Keep historical failures and resolutions. Later release changes belong to roadmap review, not this active scope.
