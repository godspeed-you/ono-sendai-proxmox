# ADR-0012: Coverage, freshness, provenance and identity limits as typed schema fields (Q-06)

Date: 2026-12-07
Status: Accepted (until core offers host-level metadata, DEPENDENCIES C-09)

## Decision

The host stamps only the package as provenance and offers no per-object coverage or freshness metadata. Every record therefore carries these typed fields (names bound to the registry at Phase A):

| Field | Type | Meaning |
|---|---|---|
| `instance` | string | Enrolled instance ID (not alias) |
| `backend` | enum `https-api`, `local-pvesh`, `remote-pvesh` | Transport that produced the record |
| `source_route` | string | API route template, e.g. `GET /cluster/resources` |
| `observed_at` | timestamp | Local acquisition time (`clock.read`); not a remote event time |
| `coverage` | enum `visible-to-credential`, `partial`, `unknown` | Never `complete` in v0.1/v0.2 (ACL filtering cannot be excluded) |
| `identity_assurance` | enum `locator-only`, `verified-incarnation` | v0.1 always `locator-only` (ADR-0011) |
| `diagnostics` | list<string> (optional) | Sanitized, bounded reasons for partial/unknown fields |

Relation records (v0.2) carry the same plus `evidence_class` (`provider-declared`, `deterministic-parse`), `source_fields` and `continuity`. A command's outcome summary (counts of unknown row types and invalid rows) is emitted as a typed record of its own kind or as diagnostics, never as text.

## Verification

F-G06, F-G07 (fields present, failure not labelled fresh); S-G03, S-G05. IDs F06, F07, F09, S05.
