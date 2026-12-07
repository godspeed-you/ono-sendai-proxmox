#!/usr/bin/env bash
# DISPOSABLE SPIKE helpers. Everything runs under a fresh, isolated HOME with a cleared
# environment; nothing of the operator's own Ono state, keys or environment is read.
set -euo pipefail
SPIKE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ONO="${ONO:?set ONO to an ono 0.8.0 binary}"
WASM="$SPIKE/target/wasm32-wasip2/release/pvespike.wasm"
fresh_work() {
  WORK="$(mktemp -d /tmp/pvespike.XXXXXX)"
  mkdir -p "$WORK/home" "$WORK/pkg/runtime"
  "$SPIKE/scripts/make-mocks.sh" "$WORK"
}
stage_package() { # $1 = manifest template
  sed "s|@WORK@|$WORK|g; s|@PORT@|${PORT:-0}|g" "$1" > "$WORK/pkg/manifest.yaml"
  cp "$WASM" "$WORK/pkg/runtime/pvespike.wasm"
}
ono_run() { # $1 = script; prints combined output and the exit status
  local status=0
  env -i HOME="$WORK/home" XDG_CONFIG_HOME="$WORK/home/config" XDG_STATE_HOME="$WORK/home/state" \
    XDG_CACHE_HOME="$WORK/home/cache" XDG_DATA_HOME="$WORK/home/data" ONO_PLUGIN_PATH="$WORK/home/plugins" \
    PATH="$(dirname "$ONO"):/usr/bin:/bin" LANG=C.UTF-8 timeout 90 "$ONO" -c "$1" 2>&1 || status=$?
  echo "[exit=$status]"
}
case_() { # $1 = id, $2 = description, $3 = ono script
  echo "### $1 — $2"
  echo "\$ ono -c '${3//$WORK/\$WORK}'"
  ono_run "$3" | sed "s|$WORK|\$WORK|g"
  echo
}
