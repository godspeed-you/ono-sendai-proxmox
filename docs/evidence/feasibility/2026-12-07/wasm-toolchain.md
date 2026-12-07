# WASM toolchain findings — 2026-12-07

| ID | Probe | Result |
|---|---|---|
| W-01 | `rustls 0.23` + `ring` for `wasm32-wasip2`, no C compiler on the host | **Fails**: `ring`'s build script needs `clang` for the wasm target (`failed to find tool "clang"`). |
| W-02 | Same, with `CC_wasm32_wasip2` / `AR_wasm32_wasip2` / sysroot from wasi-sdk-34.0 (user-space download, no system change) | **Builds.** The spike component uses this configuration. A production build must pin the wasi-sdk release and record its digest; the release publishes none (observed sha256 in `environment.md`). |
| W-03 | `rustls 0.23` + `rustls-rustcrypto 0.0.2-alpha` (pure Rust) for `wasm32-wasip2` | **Builds without a C compiler**, but the provider is an alpha release and pulls a second `rustls-webpki` (0.102) and the `rsa` crate. Not acceptable for production without a security review. |
| W-04 | `rustls::crypto::ring::default_provider()` | Deprecated in rustls 0.23.48 ("no support for post-quantum algorithms"); the spike accepts the warning. Production must decide the provider (`ring` vs `aws-lc-rs`, which does not target WASM) in an ADR. |
| W-05 | Core SDK (`ono-kuang-sdk`, `ono-kuang-protocol`, `ono-value` at `f31bd7a9`) for `wasm32-wasip2` | Builds; core's own conformance suite builds its example plugin the same way. Not on crates.io: consumed by git `rev`. |
| W-06 | Runtime needs: wall clock (certificate validity) and randomness (TLS) inside the component | Available: the TLS handshakes in Spike B validated certificates and completed, so the WASI context the host builds provides clocks and random even though it provides no files, network or environment. |
| W-07 | Component size / memory | 2,045,825 bytes release build; instance memory reported by `get plugin` after a 10-row read: 1,245,184 bytes. `memory_max: 64MiB` was never approached in the spike, including the 1 MiB-capped oversize case. |
| W-08 | `cargo audit` on the spike lockfile | One allowed warning (RUSTSEC-2024-0449, `unsafe-libyaml` unmaintained, from the core dependency tree). See `cargo-audit.txt`. |
