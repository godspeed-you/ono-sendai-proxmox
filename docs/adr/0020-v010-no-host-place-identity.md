# ADR-0020: v0.1.0 declares no host place identity (C-08 resolution for v0.1)

Date: 2026-12-07
Status: Accepted
Refines: ADR-0011 (observation semantics), ADR-0012

## Context

Core v0.8.0 turns every contributed target whose schema declares identity fields into a kind of **place** with the fixed identity tier `lifetime`. Places can be entered, pinned, listed in `trail` and re-resolved; re-resolution re-enumerates the target and matches the identity projection; pins re-resolve by display name in a new session. Spike C (evidence `spike-c-identity.txt`) shows the consequence for a PVE guest keyed by its VMID: after VM 100 is deleted and a different VM is created with VMID 100, the host presents the **same place** with an unchanged `first_observed` — an identity-continuity guarantee PVE cannot support. The v0.1 routes offer no generation discriminator (no creation time or generation id in `/cluster/resources`). A schema with **no identity fields** is not a place (`spatial.not_enterable … is a value, not a place`, Spike C; core `session.rs`: such a target "stays a `get` and no more").

## Decision

- Every v0.1.0 schema declares **no identity fields**. The targets are typed `get` providers only; their records are values, not places. No `enter`, pin, `trail` or re-resolution exists for them, so the host makes no identity claim.
- The native identification stays fully inspectable as ordinary typed fields: `instance`, `native_kind`, `locator` (and `vmid`, `node`, `storage`), with `identity_assurance: locator-only`. Documentation states that these are reusable locators and that equal locators in two reads are not proof of the same object.
- No alternative identity system is built: no generated UUIDs, no hashes of mutable attributes, no observation tokens in identity fields, no plugin-side place store.
- **SHOULD deviation (recorded):** external-system-provider §11.2 says an implementation SHOULD reuse the host's place identity machinery. v0.1 deliberately does not, because the only available tier would overstate continuity. external-system-provider §5.2 Level 1 "native identity" is met by the inspectable native locator fields.
- v0.2.0 (spatial) requires places and therefore identity fields; it stays blocked until core can represent observation-tier contributed places (or another supported means prevents silent continuity and name-based pin rebinding), or until a verified generation discriminator exists for every family (DEPENDENCIES C-08).

## Consequences

C-08 is **not** a v0.1.0 blocker under this decision. Users cannot navigate PVE objects in v0.1 (already a non-goal). Joining two reads must use `instance` + `locator` explicitly and accept reuse.

## Verification

F-G05: every target's schema declares an empty identity list; `get pve-vm … | take 1 | enter` is refused with `spatial.not_enterable` on the real host; records carry the locator fields and `identity_assurance`. IDs F05, F06.
