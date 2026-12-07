# ADR-0003: Read-only first and brokered access

Date: 2026-12-07
Status: Proposed
Amended by: ADR-0010 (each read-only control is labelled with the layer that enforces it; the broker does not enforce HTTP methods) and ADR-0007 (credential source).

Context: API credentials can manage critical infrastructure. Decision: GET allowlist, host grants and scoped credentials, strict TLS, no unsafe fallback, no write capability before v0.4. Native trusted process is not kernel sandbox. Alternatives: admin token or direct arbitrary API, rejected. Consequence: narrower first release and explicit blockers if broker insufficient. Verify denied grants, redaction, method capture, TLS, redirects. IDs F03,F04,F08,F12.
