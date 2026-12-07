# ADR-0019: TLS crypto provider for the WASM component (O-03)

Date: 2026-12-07
Status: Accepted

## Context

ADR-0008 puts TLS in the component. Feasibility probes (W-01…W-04): rustls 0.23 with `ring` builds for `wasm32-wasip2` only with a wasm-capable C compiler (wasi-sdk); `rustls-rustcrypto` builds without one but is an alpha release; `aws-lc-rs` does not target WASM; `rustls::crypto::ring::default_provider()` carries a deprecation note because ring offers no post-quantum key exchange.

## Decision

- Provider: **rustls + ring**, TLS 1.3 preferred, TLS 1.2 allowed (PVE 8/9 pveproxy defaults to be confirmed in the lab), rustls' safe default cipher suites only; no custom verifier.
- Build: a **pinned wasi-sdk release** with its sha256 recorded in the repository (the release publishes no digest; the first download's digest is reviewed and committed), used only for the `wasm32-wasip2` C parts of ring. CI uses the same pinned archive.
- The deprecation note is accepted: PVE's API does not offer post-quantum key exchange; revisit when rustls/ring or the core host TLS (C-05) changes.
- `rustls-rustcrypto` and any alpha provider are excluded.
- **Residual risk (documented, not a control):** ring's assembly paths are not used on WASM; its portable C and Rust code runs under the host's WASM JIT, so constant-time properties are not guaranteed by the platform. The exposure is client-side handshake operations against the configured endpoint; an attacker needs precise local timing observation of the Ono process. Recorded in SECURITY T-13.

## Verification

F-G11 checks the pinned toolchain digest and the lockfile; F-G03 exercises TLS 1.2 and 1.3 against the lab and fixtures. IDs F03, F13.
