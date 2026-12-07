#!/usr/bin/env bash
# Fetches the pinned wasi-sdk into the cache and verifies its digest. Idempotent.
set -euo pipefail
. "$(dirname "$0")/env.sh"
[ -x "$WASI_SDK/bin/clang" ] && { echo "wasi-sdk $WASI_SDK_VERSION present"; exit 0; }
mkdir -p "$WASI_SDK_CACHE"
archive="$WASI_SDK_CACHE/wasi-sdk-$WASI_SDK_VERSION-x86_64-linux.tar.gz"
if [ -n "${WASI_SDK_ARCHIVE:-}" ]; then cp "$WASI_SDK_ARCHIVE" "$archive"; else
  curl -fsSL --retry 3 -o "$archive" "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-${WASI_SDK_VERSION%%.*}/wasi-sdk-$WASI_SDK_VERSION-x86_64-linux.tar.gz"
fi
echo "$WASI_SDK_SHA256  $archive" | sha256sum -c -
tar -xzf "$archive" -C "$WASI_SDK_CACHE"
rm -f "$archive"
