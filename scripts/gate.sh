#!/usr/bin/env bash
# Release-candidate gate for v0.1.0 (TESTING "Gate tooling"). Runs the deterministic and real-host
# tiers on the development baseline. It does NOT run live Proxmox tests (lab tier) and does NOT
# sign with publisher credentials. Every stage keeps its exit code; nothing is masked.
#
#   ONO=/path/to/ono KUANG_SIGN=/path/to/kuang-sign scripts/gate.sh [evidence-dir]
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
: "${ONO:?set ONO to the ono binary of the baseline under test}"
: "${KUANG_SIGN:?set KUANG_SIGN to kuang-sign built from the pinned core}"
# `install plugin` compiles components with the `kuang-compile` found on PATH; the harness puts
# the directory of $ONO first, so the matching compiler must sit beside the ono binary.
if [ ! -x "$(dirname "$ONO")/kuang-compile" ]; then
  echo "kuang-compile of the same build must be beside $ONO (a different engine version cannot load the component)" >&2
  exit 2
fi
EVIDENCE="${1:-docs/evidence/v0.1.0/gate-$(date -u +%Y%m%dT%H%M%SZ)}"
mkdir -p "$EVIDENCE"
SUMMARY="$EVIDENCE/summary.tsv"
printf 'stage\tstatus\texit\tseconds\n' > "$SUMMARY"
FAILED=0

resources() {
  local free_gib avail_gib
  free_gib=$(df -BG --output=avail . | tail -1 | tr -dc 0-9)
  avail_gib=$(awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo)
  echo "$(date -u +%FT%TZ) cpus=$(nproc) mem_avail_gib=$avail_gib disk_free_gib=$free_gib load=$(cut -d' ' -f1-3 /proc/loadavg) jobs=$CARGO_BUILD_JOBS" >> "$EVIDENCE/resources.log"
  if [ "$free_gib" -lt 20 ]; then echo "disk floor (20 GiB) reached: $free_gib GiB free" >&2; exit 3; fi
}

stage() { # name, command...
  local name="$1"; shift
  resources
  local started=$SECONDS status=0
  { echo "\$ $*"; "$@"; } > "$EVIDENCE/$name.log" 2>&1 || status=$?
  local verdict=PASS; [ "$status" -eq 0 ] || { verdict=FAIL; FAILED=1; }
  printf '%s\t%s\t%s\t%s\n' "$name" "$verdict" "$status" "$((SECONDS - started))" >> "$SUMMARY"
  echo "$name: $verdict ($status, $((SECONDS - started)) s)"
}

{
  echo "revision: $(git rev-parse HEAD)$(git diff --quiet && git diff --cached --quiet || echo ' (dirty)')"
  echo "ono: $("$ONO" --version) sha256 $(sha256sum "$ONO" | cut -d' ' -f1)"
  echo "kuang-sign: sha256 $(sha256sum "$KUANG_SIGN" | cut -d' ' -f1)"
  echo "rustc: $(rustc --version)"
  echo "wasi-sdk: $WASI_SDK_VERSION sha256 $WASI_SDK_SHA256"
  echo "host: $(uname -srm), $(nproc) cpus"
} > "$EVIDENCE/environment.txt"

stage spec-freeze  bash -c 'cd docs/specs/v0.1.0-foundation && sha256sum -c FREEZE.sha256'
stage fmt          cargo fmt --all -- --check
stage clippy       env RUSTFLAGS="-D warnings" cargo clippy --locked --workspace --all-targets
stage test         cargo test --locked --workspace
stage lockfile     bash -c 'v=$(grep -A1 "name = \"serde_json\"" Cargo.lock | sed -n "s/version = \"\(.*\)\"/\1/p"); printf "serde_json %s\n" "$v"; [ "$(printf "%s\n1.0.157\n" "$v" | sort -V | head -1)" = "1.0.157" ]'
stage deny         cargo deny --locked check
stage audit        cargo audit --ignore RUSTSEC-2024-0449
stage build        scripts/build.sh
stage real         python3 tests/real/run_real.py "$ONO" "$EVIDENCE/real"
stage signing      python3 tests/real/run_signing.py "$ONO" "$KUANG_SIGN" "$EVIDENCE/signing"
sha256sum dist/proxmox/runtime/proxmox.wasm dist/proxmox/manifest.yaml dist/proxmox/contributions/*.yaml > "$EVIDENCE/artifact.sha256"
stat -c '%s %n' dist/proxmox/runtime/proxmox.wasm >> "$EVIDENCE/artifact.sha256"
# Public repository: no home paths, user names or host names in evidence.
find "$EVIDENCE" -type f \( -name '*.log' -o -name '*.txt' -o -name '*.json' -o -name '*.tsv' -o -name '*.sha256' \) -print0 \
  | xargs -0 sed -i -e "s|$HOME|~|g" -e "s|$(hostname)|<host>|g" -e "s|$USER|<user>|g"
cat "$SUMMARY"
exit "$FAILED"
