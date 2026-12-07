# ADR-0008: Plugin-side TLS over brokered connections (Q-02)

Date: 2026-12-07
Status: Accepted (temporary; replaced by host TLS when DEPENDENCIES C-05 is available)

## Context

`network.connect` carries raw TCP only; its `tls` protocol and `network.request` are unserved (ADR-0573). Spike B showed rustls 0.23 with `ring` in a `wasm32-wasip2` component completes TLS over the brokered byte stream and enforces chain and hostname verification (B06, B07, B16).

## Decision

- TLS 1.2/1.3 is implemented in the plugin with rustls; certificate chain and hostname verification are always on; there is **no insecure mode**, no "accept any certificate" option, no TOFU and no fingerprint-only pinning in v0.1.
- Trust anchors come from an **explicitly configured CA file per instance** (read via scoped `filesystem.read`). Using the system trust bundle requires the operator to configure its path explicitly; no bundled public roots.
- The TLS server name is the configured endpoint host. The plugin connects only to the configured host and port; no redirects, no discovered nodes, no proxy.
- No HTTP request is written before the handshake completes and the certificate verifies (B06/B07/B16 server logs show none).
- The crypto provider is `ring` (built with a pinned wasi-sdk clang, W-02). `rustls-rustcrypto` is not used (alpha, W-03). The provider choice, its deprecation warning (W-04) and constant-time properties under WASM are reviewed again at v0.1 Phase A.

## Consequences

TLS verification is plugin-enforced, not host-enforced (stated in SECURITY). The build needs a C toolchain for the WASM target; CI must pin it. PVE's default self-signed node certificates require operators to export the cluster CA (`/etc/pve/pve-root-ca.pem`) or install a proper certificate — documented in setup.

## Verification

F-G03 (untrusted issuer, name mismatch, plaintext peer, redirect, no request before verification). IDs F03, F12.
