#!/usr/bin/env bash
# Pinned build environment (ADR-0019). Source it: `. scripts/env.sh`.
# wasi-sdk is needed only for ring's C parts on wasm32-wasip2; it is fetched once into a cache
# directory and verified against the digest reviewed on 2026-12-07 (the release publishes none).
WASI_SDK_VERSION=34.0
WASI_SDK_SHA256=b761e3a0721dbae9c09a0059e5fdb2bf917d1b4a8a7b430fb3b5aafb0984b2c4
WASI_SDK_CACHE="${ONO_PROXMOX_CACHE:-$HOME/.cache/ono-proxmox}"
WASI_SDK="$WASI_SDK_CACHE/wasi-sdk-$WASI_SDK_VERSION-x86_64-linux"
export CC_wasm32_wasip2="$WASI_SDK/bin/clang" AR_wasm32_wasip2="$WASI_SDK/bin/llvm-ar" CFLAGS_wasm32_wasip2="--sysroot=$WASI_SDK/share/wasi-sysroot"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
