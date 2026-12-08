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
# Builder-independent component (2026-12-08): rustc embeds absolute source paths of dependencies
# (panic locations) — the builder's $CARGO_HOME, i.e. a home directory, made the digest
# machine-dependent and leaked the builder's user name. Remap them to fixed prefixes. The variable
# applies only to wasm32-wasip2 builds; a RUSTFLAGS setting would take precedence over it.
_ono_repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
_ono_cargo_home="${CARGO_HOME:-$HOME/.cargo}"
export CARGO_TARGET_WASM32_WASIP2_RUSTFLAGS="--remap-path-prefix=$_ono_cargo_home=/cargo --remap-path-prefix=$_ono_repo_root=/build --remap-path-prefix=$WASI_SDK=/wasi-sdk"
export CFLAGS_wasm32_wasip2="$CFLAGS_wasm32_wasip2 -ffile-prefix-map=$_ono_cargo_home=/cargo -ffile-prefix-map=$_ono_repo_root=/build -ffile-prefix-map=$WASI_SDK=/wasi-sdk"
unset _ono_repo_root _ono_cargo_home
