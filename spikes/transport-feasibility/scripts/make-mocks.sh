#!/usr/bin/env bash
# Generates mode-specific copies of the mock into $1/bin (copies, not symlinks: the host
# canonicalizes the program path before checking its scope).
set -euo pipefail
out="$1/bin"; here="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$out"
for mode in normal hang flood fail sudo-probe recreated deleted; do
  sed -e "s|@MODE@|$mode|" -e "s|@FIXTURES@|$here/fixtures|" "$here/tools/mock-pvesh.py" > "$out/mock-pvesh-$mode"
  chmod 0755 "$out/mock-pvesh-$mode"
done
