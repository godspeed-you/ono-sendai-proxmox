# ADR-0023: Release baseline core v0.9.1

Date: 2026-12-08
Status: Proposed — tentative until the core `v0.9.1` tag and release exist; accepted when the gate passes on the released binary (§Verification)
Amends: ADR-0017 (chooses the release baseline it left open); ADR-0013 (pin)

## Context

ADR-0017 requires a stable core release that resolves the release-blocking findings behind C-07 before v0.1.0 is published. Core v0.9.1 is a hardening release that addresses them. On 2026-12-08 it was complete on the core's release branch at `160376064d16073845bc694bbb4cd8dcd3d3b43e` but not tagged or released.

## Decision

- **Release baseline:** core **v0.9.1**. The SDK crates (`ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value`, `ono-core`) are pinned by `rev` to the release commit. Until the tag exists the pin is the candidate commit `16037606`; if the tag names a different commit, the pin moves to the tag commit and every gate runs again.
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

- 2026-12-08: full gate on the candidate commit's binary (SDK pinned to `16037606`): all 10 stages PASS (13/13 real-host, 6/6 signing). Evidence held privately until the core advisories are public; not release evidence.
- To accept: v0.9.1 tag commit equals the pin (or re-pin); release binary and `kuang-compile` checked against `SHA256SUMS` and Sigstore (ADR-0018); full gate on that binary; evidence committed under `docs/evidence/v0.1.0/gate-release-baseline/`. IDs F13, F14; gates F-G00, F-G12.
