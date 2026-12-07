# ADR-0017: Core baseline and release sequencing

Date: 2026-12-07
Status: Accepted (owner direction, 2026-12-07)
Amends: ADR-0013 (the pin stays; its role is split into development baseline and release baseline)

## Context

Ono-Sendai core v0.9.0 is being finalized; a hardening release (tentatively v0.9.1) is planned before v0.10.0, with scope and version subject to a separate core specification. The feasibility work found core security findings that affect this provider's T2 network boundary (DEPENDENCIES C-07, under confidential triage).

## Decision

- **Development baseline:** core **v0.8.0** (`f31bd7a9`), SDK crates at that commit. Development and controlled integration testing of v0.1.0 may proceed against it once the specification is approved.
- **No assumption of future core capabilities.** Nothing in the v0.1.0 specification depends on a capability that is not in a released core. Proposed capabilities (C-01…C-14) are dependencies, not features.
- **No interference with core.** This repository never modifies the core repository, its branches or its release process.
- **Release baseline:** public release acceptance of v0.1.0 requires a **stable core release that resolves the applicable release-blocking security findings** (DEPENDENCIES §1, class "public release blocker"). Its version is not fixed here (v0.9.0, a v0.9.x hardening release or later).
- **Revalidation before release:** when the release baseline is chosen, re-pin the SDK crates, re-run every F-gate on that core, record the contract delta (as ADR-0013 did for v0.8.0 → `b4e0f2f9`), and update COMPATIBILITY and the manifest's `kuang_api`/`ono` ranges. A gate PASS on v0.8.0 is not a PASS on the release baseline.
- **Guidelines:** remain pinned at `b4e0f2f9` (0.2.0) until a later guideline version is adopted by ADR.

## Consequences

The declared compatibility range of a release names the release baseline, not v0.8.0, unless v0.8.0 itself is shown to be acceptable (it is not, while C-07 is open). Release candidates built on v0.8.0 are integration candidates only.

## Verification

F-G00 records both baselines; F-G12 confirms the release baseline and the gate re-run. IDs F13, F14.
