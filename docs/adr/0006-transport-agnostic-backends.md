# ADR-0006: Transport-agnostic provider with explicit backends

Date: 2026-12-07
Status: Accepted (architectural direction set by the owner on 2026-12-07; the backend shipped first is ADR-0016, an open owner decision)
Supersedes in part: ADR-0001 (the clause "no CLI wrapper" becomes "no exposed CLI wrapper", below)

## Context

The owner requires one provider that can obtain PVE observations through three transports: `local-pvesh` (the native API CLI on a PVE node), `remote-pvesh` (the same through an authorized Ono remote execution context) and `https-api` (the PVE REST API). ADR-0001 rejected any CLI wrapper. The spikes (evidence 2026-12-07) show the REST API and `pvesh get … --output-format json` return the same `data` structures (P-09), so one normalizer can serve both.

## Decision

1. **One domain, several transports.** Resource model, identity, normalization, relations, coverage and error semantics are backend-independent and live in the pure domain layer. A backend is an internal adapter with one operation: *perform an allowlisted read of an API path template with typed parameters and return bounded bytes plus transport facts* (route, timing, status/exit, framing).
2. **Allowlist is shared and declared once.** The read routes (by release) are a single table in the domain layer; every backend refuses anything else before any I/O. Backends add their own transport limits but never extend the table.
3. **No exposed backend language.** No command, option or value lets a user pass a `pvesh` argument, a path, a method or a URL. `pvesh` is used only as an internal transport with fixed argument vectors; the plugin is not a `pvesh` wrapper (ADR-0001's intent stands).
4. **Explicit, deterministic selection.** Each enrolled instance names exactly one backend in its configuration. There is no default backend, no probing, no automatic choice and **no fallback** — a backend failure is reported as that backend's failure. Changing the backend is a configuration change that invalidates the instance's sessions and caches (as any enrollment change).
5. **Backends are optional per release.** A release declares which backends it supports; an instance naming an unsupported backend is refused at configuration validation with `provider.unsupported`.
6. **Backend is visible.** Every record and relation carries `backend` and the transport route as typed fields (ADR-0012); `inspect` shows them.

## Alternatives

- One backend forever (REST only): rejected by the owner's direction; also forecloses root-less local reads if core later mediates privilege.
- Backend fallback chain (try local, then HTTPS): rejected — it can cross a privilege boundary (root@pam vs. an RBAC-bounded token, P-02) or a trust boundary (local process vs. network) silently.
- Expose `pvesh`-like generic read (`get pve-api /some/path`): rejected — a generic API passthrough (VISION non-goals, PSG-010).

## Consequences

- The shared allowlist and normalizer are unit-testable without any backend (spike `common/`).
- Backend-specific requirements are conditional (F03-H/F03-L, F04-H/F04-L) and gated separately.
- `local-pvesh` and `remote-pvesh` are blocked on core capabilities (DEPENDENCIES C-01–C-03); `https-api` is feasible on core v0.8.0 (ADR-0016).

## Verification

Same fixture through both framings yields identical normalized output (spike test `both_framings_normalize_identically`; production: F-G13). No configuration path selects a backend implicitly (F-G13). IDs F03, F15, S02.
