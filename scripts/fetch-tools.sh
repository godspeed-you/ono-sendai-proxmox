#!/usr/bin/env bash
# Fetches the pinned verification and supply-chain tools into $ONO_PROXMOX_CACHE/tools/bin and
# checks each against its pinned digest; builds kuang-sign from the core release commit.
# Idempotent: a tool already present at its pinned version is kept.
#   scripts/fetch-tools.sh [--no-kuang-sign]   (skip the kuang-sign build when no stage signs)
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
. scripts/pins.env
BIN="$WASI_SDK_CACHE/tools/bin"
mkdir -p "$BIN"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

fetch() { # url, sha256, file
  curl -fsSL --retry 3 -o "$3" "$1"
  echo "$2  $3" | sha256sum -c - >/dev/null
}

if ! "$BIN/cosign" version 2>/dev/null | grep -q "GitVersion: *$COSIGN_VERSION\$"; then
  fetch "https://github.com/sigstore/cosign/releases/download/$COSIGN_VERSION/cosign-linux-amd64" "$COSIGN_SHA256" "$scratch/cosign"
  install -m 755 "$scratch/cosign" "$BIN/cosign"
fi
if ! "$BIN/cargo-deny" --version 2>/dev/null | grep -q " $CARGO_DENY_VERSION\$"; then
  name="cargo-deny-$CARGO_DENY_VERSION-x86_64-unknown-linux-musl"
  fetch "https://github.com/EmbarkStudios/cargo-deny/releases/download/$CARGO_DENY_VERSION/$name.tar.gz" "$CARGO_DENY_SHA256" "$scratch/deny.tgz"
  tar -xzf "$scratch/deny.tgz" -C "$scratch"
  install -m 755 "$scratch/$name/cargo-deny" "$BIN/cargo-deny"
fi
if ! "$BIN/cargo-audit" --version 2>/dev/null | grep -q " $CARGO_AUDIT_VERSION\$"; then
  name="cargo-audit-x86_64-unknown-linux-musl-v$CARGO_AUDIT_VERSION"
  fetch "https://github.com/rustsec/rustsec/releases/download/cargo-audit%2Fv$CARGO_AUDIT_VERSION/$name.tgz" "$CARGO_AUDIT_SHA256" "$scratch/audit.tgz"
  tar -xzf "$scratch/audit.tgz" -C "$scratch"
  install -m 755 "$scratch/$name/cargo-audit" "$BIN/cargo-audit"
fi
if [ "${1:-}" != "--no-kuang-sign" ] && ! grep -qs "rev=$ONO_COMMIT" "$WASI_SDK_CACHE/tools/.crates.toml"; then
  cargo install --quiet --locked --git "https://github.com/$ONO_RELEASE_REPO" --rev "$ONO_COMMIT" \
    ono-kuang-sdk --bin kuang-sign --root "$WASI_SDK_CACHE/tools" --force
fi
for tool in cosign cargo-deny cargo-audit kuang-sign; do
  [ -x "$BIN/$tool" ] || continue
  printf '%s sha256 %s\n' "$tool" "$(sha256sum "$BIN/$tool" | cut -d' ' -f1)"
done
