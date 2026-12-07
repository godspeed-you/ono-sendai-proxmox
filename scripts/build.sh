#!/usr/bin/env bash
# Builds the component (release, wasm32-wasip2) and assembles the unsigned package directory
# dist/proxmox/ (manifest, contributions, runtime/proxmox.wasm). Signing is separate (ADR-0018).
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
scripts/fetch-wasi-sdk.sh >/dev/null
cargo build --locked --release --target wasm32-wasip2 -p ono-proxmox-plugin
rm -rf dist/proxmox && mkdir -p dist/proxmox/runtime
cp package/manifest.yaml dist/proxmox/
cp -r package/contributions dist/proxmox/
cp target/wasm32-wasip2/release/proxmox.wasm dist/proxmox/runtime/proxmox.wasm
sha256sum dist/proxmox/runtime/proxmox.wasm
