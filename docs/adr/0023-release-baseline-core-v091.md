# ADR-0023: Release baseline core v0.9.1

Date: 2026-12-08
Status: Accepted 2026-12-08 (owner direction to adopt v0.9.1 once released; core v0.9.1 published 2026-12-08, gate PASS on the released binary)
Amends: ADR-0017 (chooses the release baseline it left open); ADR-0013 (pin)

## Context

ADR-0017 requires a stable core release that resolves the release-blocking findings behind C-07 before v0.1.0 is published. Core v0.9.1 is a hardening release that addresses them. On 2026-12-08 it was complete on the core's release branch at `160376064d16073845bc694bbb4cd8dcd3d3b43e`; the same day it was released as tag `v0.9.1` on that commit, with security advisories GHSA-2hpr-3qh9-p844, GHSA-vcxr-mq7q-27rv, GHSA-gfcf-v53h-4gf3.

## Decision

- **Release baseline:** core **v0.9.1**. The SDK crates (`ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value`, `ono-core`) are pinned by `rev` to the release commit `160376064d16073845bc694bbb4cd8dcd3d3b43e` (tag `v0.9.1`).
- **Development baseline** stays v0.8.0 for the recorded evidence; new evidence is collected on the release baseline.
- **Declared range:** `ono >= 0.9.1, < 0.10.0`; manifest `kuang_api: ">=11.3 <12"` unchanged (v0.9.1 still serves `kuang-host/11.3`).
- **Contract delta v0.8.0 → v0.9.1** (KUANG/11 contracts; plugin guidelines unchanged since `b4e0f2f9`):
  - `capabilities.v1.yaml` — `host-list`/`port-list`/`signal-list`: a scoped grant that omits a key reaches nothing for it (ADR-1484); port ranges and `*`; how the host decides resolved addresses (ADR-1485).
  - `permissions.v1.yaml` — `runtime-derived` is decided at the use; a decision ahead of use must name the exact `--scope`; stored grants that name no value are no grant (ADR-1483, ADR-1486).
  - `protocol.v1.yaml` — `network.connect` audit records the requested host and the address connected to or refused (ADR-1485).
  - `errors.v1.yaml` — `permission.scope_unavailable` also answers `set permission … --decision allow` without a concrete scope.
  - `hardening/limits.yaml`, `hardening/expected_test_skips.yaml` — core-internal.
  This package already requests `network.connect` only at `jit` with scope `runtime-derived` and documents grants naming both `hosts` and `ports` (ADR-0022), so no manifest or code change follows from the delta.
- **Unchanged core limitations** carried into the release: C-12 (one network grant at a time, D-13), C-15 (10 s host connect timeout, D-12), C-08 (identity; v0.2.0).

## Alternatives

- v0.9.0 — rejected: the C-07 findings are present in its KUANG/11 code.
- Wait for v0.10.0 — rejected: no further core change is needed for the v0.1.0 scope.

## Consequences

- C-07 is resolved for the release baseline. It remains a property of the host, not of this package: the manifest cannot express a minimum shell version (`compatibility` has only `kuang_api`, `ono_language` and protocol ranges, and v0.9.1 kept host API 11.3), so an older, affected host still loads the package. Release notes and the user guide state the minimum `ono 0.9.1`; enforcement would need a core change (host API minor bump or a shell-version range).
- Release candidates built before the tag remain candidates; only a gate on the released, signature-verified binary counts for F-G12.

## Verification

- 2026-12-08: full gate on the candidate commit's binary (SDK pinned to `16037606`): all 10 stages PASS (13/13 real-host, 6/6 signing). Candidate evidence, not committed; superseded by the release run below.
- 2026-12-08, release: tag `v0.9.1` = pinned commit; `SHA256SUMS` and `build-provenance.json` verified with cosign against the core release workflow identity for `refs/tags/v0.9.1`; `ono_0.9.1_amd64.deb` matches `SHA256SUMS` and the provenance (source commit `16037606`); full gate on the released `ono` and its `kuang-compile`: all 10 stages PASS; Phase A re-run (O-12 PASS, O-10 still negative). Evidence: `docs/evidence/v0.1.0/gate-release-baseline/`, `phase-a-release-baseline/`. IDs F13, F14; gates F-G00, F-G12.
