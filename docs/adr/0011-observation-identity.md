# ADR-0011: Observation identity semantics for PVE objects (Q-05)

Date: 2026-12-07
Status: Accepted, with a recorded spec deviation against the host's fixed `lifetime` tier for contributed places (DEPENDENCIES C-08)
Refined by: ADR-0020 (v0.1.0 declares no host place identity; stale-reference rules apply from v0.2).

## Context

A VMID is unique within a cluster at one time but is reused after deletion; node, storage and bridge names are reused and renamed. PVE offers no lifetime identifier for every family (candidate signals such as QEMU `meta` creation time or `vmgenid` are unverified and absent for LXC). core `spatial.yaml` defines tiers `stable` / `lifetime` / `observation`; a provider must not claim a tier stronger than its weakest family. For contributed place kinds the host fixes the tier at `lifetime`.

## Decision

- The provider's identity claim is **`observation`** for every family until a verified stronger identity exists for every applicable family. VMIDs, node names, storage IDs, bridge names and volume IDs are **reusable scoped locators**.
- Identity fields of every schema are `(instance, native_kind, locator)`; the locator is never presented as lifetime identity. Every record carries `identity_assurance` (`locator-only` in v0.1) and the target's `identity_doc` states the limitation.
- **Stale-reference refusal:** a value or place obtained in an earlier observation is re-validated before any follow-up read (v0.2 navigation): if the locator is absent, the reference is a tombstone (`absent`); if present but continuity cannot be shown, the plugin answers with the current object as a *new observation* and marks `continuity: unverified`; it never presents it as the same object. Gaps (denied, unreachable, partial) never retire a reference — they make it `unknown`.
- **Spec deviation (core):** because the host renders contributed places as `lifetime`, v0.1 exposes no navigation promise, and the v0.2 gates that depend on safe re-resolution (S04, S-G04, S-G10 handle refusal) stay BLOCKED until core lets a contributed kind declare `observation` or equivalent (DEPENDENCIES C-08).

## Verification

F-G02, F-G05 (v0.1); S-G04 (v0.2, blocked). IDs F05, S04.
