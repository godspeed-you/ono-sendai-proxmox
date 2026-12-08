#!/usr/bin/env bash
# v0.1.0 gate (TESTING "Gate tooling"): every independently executable check, locally and in CI.
# It does NOT run live Proxmox tests (lab tier), does NOT sign with publisher credentials and does
# NOT decide owner/review gates: a green gate is "all local checks passed", never "accepted"
# (see the coverage statement written beside the summary). Every stage keeps its exit code.
#
#   scripts/gate.sh [evidence-dir]
#   GATE_STAGES="fmt clippy" scripts/gate.sh dir   # a subset, in gate order (CI jobs)
#   ONO=/path/to/ono                               # override the verified release binary
#   GATE_DISK_FLOOR_GIB=20                         # local safety floor (AGENTS.md)
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
. scripts/pins.env
ALL_STAGES="tools spec-freeze fmt clippy test lockfile deny audit build repro core-release real signing contract min-version"
STAGES="${GATE_STAGES:-$ALL_STAGES}"
TOOLS="$WASI_SDK_CACHE/tools/bin"
export PATH="$TOOLS:$PATH"
RELEASE_ONO="$WASI_SDK_CACHE/ono-$ONO_VERSION/usr/bin/ono"
ONO="${ONO:-$RELEASE_ONO}"
KUANG_SIGN="${KUANG_SIGN:-$TOOLS/kuang-sign}"
FLOOR="${GATE_DISK_FLOOR_GIB:-20}"
EVIDENCE="${1:-docs/evidence/v0.1.0/gate-$(date -u +%Y%m%dT%H%M%SZ)}"
mkdir -p "$EVIDENCE"
SUMMARY="$EVIDENCE/summary.tsv"
printf 'stage\tstatus\texit\tseconds\n' > "$SUMMARY"
FAILED=0

wants() { case " $STAGES " in *" $1 "*) return 0 ;; *) return 1 ;; esac; }

resources() {
  local free_gib avail_gib
  free_gib=$(df -BG --output=avail . | tail -1 | tr -dc 0-9)
  avail_gib=$(awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo)
  echo "$(date -u +%FT%TZ) cpus=$(nproc) mem_avail_gib=$avail_gib disk_free_gib=$free_gib load=$(cut -d' ' -f1-3 /proc/loadavg) jobs=$CARGO_BUILD_JOBS" >> "$EVIDENCE/resources.log"
  if [ "$free_gib" -lt "$FLOOR" ]; then echo "disk floor ($FLOOR GiB) reached: $free_gib GiB free" >&2; exit 3; fi
}

stage() { # name, command...
  local name="$1"; shift
  wants "$name" || return 0
  resources
  local started=$SECONDS status=0
  { echo "\$ $*"; "$@"; } > "$EVIDENCE/$name.log" 2>&1 || status=$?
  local verdict=PASS; [ "$status" -eq 0 ] || { verdict=FAIL; FAILED=1; }
  printf '%s\t%s\t%s\t%s\n' "$name" "$verdict" "$status" "$((SECONDS - started))" >> "$SUMMARY"
  echo "$name: $verdict ($status, $((SECONDS - started)) s)"
}

# Reproducible build (F-G11): two clean target directories must yield the dist component.
repro() {
  local scratch a b want
  scratch=$(mktemp -d)
  want=$(sha256sum dist/proxmox/runtime/proxmox.wasm | cut -d' ' -f1)
  for dir in a b; do
    CARGO_TARGET_DIR="$scratch/$dir" cargo build --locked --release --target wasm32-wasip2 -p ono-proxmox-plugin
  done
  a=$(sha256sum "$scratch/a/wasm32-wasip2/release/proxmox.wasm" | cut -d' ' -f1)
  b=$(sha256sum "$scratch/b/wasm32-wasip2/release/proxmox.wasm" | cut -d' ' -f1)
  rm -rf "$scratch"
  printf 'dist %s\nclean-a %s\nclean-b %s\n' "$want" "$a" "$b"
  # Builder independence: no absolute builder path may be embedded (scripts/env.sh remaps them).
  local leaked
  leaked=$(grep -a -o -E "($HOME|$(cd .. && pwd)|/home/[a-z_][a-z0-9_-]*|/Users/[^/]+)/" dist/proxmox/runtime/proxmox.wasm | sort -u | wc -l)
  printf 'embedded builder paths: %s\n' "$leaked"
  [ "$a" = "$b" ] && [ "$a" = "$want" ] && [ "$leaked" = 0 ]
}

# The C-17 probe needs the older, affected releases, verified the same way as the baseline.
min_version() {
  local entry version commit sha status=0
  for entry in $ONO_OLD_RELEASES; do
    IFS=: read -r version commit sha <<< "$entry"
    scripts/fetch-ono.sh "$version" "$commit" "$sha" > "$EVIDENCE/min-version-fetch-$version.log"
    python3 tests/real/probe_min_version.py "$ONO" "$WASI_SDK_CACHE/ono-$version/usr/bin/ono" \
      > "$EVIDENCE/min-version-$version.json" || status=1
  done
  return "$status"
}

if wants signing; then stage tools scripts/fetch-tools.sh; else stage tools scripts/fetch-tools.sh --no-kuang-sign; fi
{
  echo "revision: $(git rev-parse HEAD)$(git diff --quiet && git diff --cached --quiet || echo ' (dirty)')"
  echo "stages: $STAGES"
  echo "rustc: $(rustc --version)"
  echo "wasi-sdk: $WASI_SDK_VERSION sha256 $WASI_SDK_SHA256"
  echo "host: $(uname -srm), $(nproc) cpus"
} > "$EVIDENCE/environment.txt"
stage spec-freeze  bash -c 'cd docs/specs/v0.1.0-foundation && sha256sum -c FREEZE.sha256'
stage fmt          bash -c 'cargo fmt --all -- --check && cargo fmt --manifest-path tests/contract/Cargo.toml -- --check'
stage clippy       bash -c 'export RUSTFLAGS="-D warnings"; cargo clippy --locked --workspace --all-targets && cargo clippy --locked --manifest-path tests/contract/Cargo.toml --tests'
stage test         cargo test --locked --workspace
stage lockfile     bash -c 'v=$(grep -A1 "name = \"serde_json\"" Cargo.lock | sed -n "s/version = \"\(.*\)\"/\1/p"); printf "serde_json %s\n" "$v"; [ "$(printf "%s\n1.0.157\n" "$v" | sort -V | head -1)" = "1.0.157" ]'
stage deny         cargo deny --locked check
# RUSTSEC-2024-0449 (unmaintained unsafe-libyaml via core's serde_yaml_ng): DEPENDENCIES C-16.
stage audit        bash -c 'cargo audit --ignore RUSTSEC-2024-0449 && cargo audit --no-fetch --file tests/contract/Cargo.lock --ignore RUSTSEC-2024-0449'
stage build        scripts/build.sh
stage repro        repro
stage core-release bash -c 'scripts/fetch-ono.sh'
if [ -x "$ONO" ]; then
  {
    echo "ono: $("$ONO" --version) sha256 $(sha256sum "$ONO" | cut -d' ' -f1)"
    if [ "$ONO" -ef "$RELEASE_ONO" ]; then echo "ono provenance: the verified $ONO_VERSION release (core-release stage)"
    else echo "ono provenance: local override, not the verified release"; fi
    [ -x "$KUANG_SIGN" ] && echo "kuang-sign: sha256 $(sha256sum "$KUANG_SIGN" | cut -d' ' -f1)"
  } >> "$EVIDENCE/environment.txt"
fi
# `install plugin` compiles components with the `kuang-compile` found on PATH; the harness puts the
# directory of $ONO first, so the matching compiler must sit beside the ono binary.
stage real         python3 tests/real/run_real.py "$ONO" "$EVIDENCE/real"
stage signing      python3 tests/real/run_signing.py "$ONO" "$KUANG_SIGN" "$EVIDENCE/signing"
stage contract     bash -c "cd tests/contract && KUANG_COMPILE='$(dirname "$ONO")/kuang-compile' cargo test --locked -- --test-threads=2"
stage min-version  min_version
if [ -f dist/proxmox/runtime/proxmox.wasm ]; then
  sha256sum dist/proxmox/runtime/proxmox.wasm dist/proxmox/manifest.yaml dist/proxmox/contributions/*.yaml > "$EVIDENCE/artifact.sha256"
  stat -c '%s %n' dist/proxmox/runtime/proxmox.wasm >> "$EVIDENCE/artifact.sha256"
fi

# What a green gate does and does not mean (ACCEPTANCE tiers; no unavailable tier counts).
cat > "$EVIDENCE/COVERAGE-SCOPE.md" <<'EOF'
# Scope of this gate run

A PASS of every stage means: all **independently executable** checks passed — unit, fixture,
real-host (local fixture servers, the verified Ono release binary), contract (core's test host),
supply chain, reproducibility, signing with ephemeral keys, and the C-17 probe.

It does **not** mean acceptance. Not covered here, and never counted as PASS by this gate:
- live tier — every check against a Proxmox VE 8.x/9.x lab (F-G10 and the live parts of
  F-G02–F-G06, F-G09, F-G14): BLOCKED until the owner provisions the lab;
- owner and review gates — F-G00 review, F-G12 release review, F-G15 public release (D-04
  publisher signing, D-10 private vulnerability reporting, authorization);
- open core dependencies that keep gates FAIL/BLOCKED regardless of this run: C-12 (F-G02),
  C-15 (F-G08), C-17 (minimum core version, public release).
The acceptance matrix is docs/COVERAGE.md and docs/evidence/v0.1.0/README.md.
EOF

# Public repository: no home paths, user names or host names in evidence.
# (On a CI runner the account is the runner's, not a person's; only paths and host are replaced.)
host=$(hostname) user="${USER:-$(id -un)}"
user_rule="s|\\b$user\\b|<user>|g"; [ -n "${GITHUB_ACTIONS:-}" ] && user_rule="s|/$user/|/<user>/|g"
find "$EVIDENCE" -type f \( -name '*.log' -o -name '*.txt' -o -name '*.json' -o -name '*.tsv' -o -name '*.sha256' -o -name '*.md' \) -print0 \
  | xargs -0 sed -i -e "s|$HOME|~|g" -e "s|$host|<host>|g" -e "$user_rule"
if grep -rlI -e "$HOME" -e "$host" "$EVIDENCE" >/dev/null 2>&1; then
  printf 'evidence-sanitized\tFAIL\t1\t0\n' >> "$SUMMARY"; FAILED=1
  grep -rlI -e "$HOME" -e "$host" "$EVIDENCE" >&2
else
  printf 'evidence-sanitized\tPASS\t0\t0\n' >> "$SUMMARY"
fi
cat "$SUMMARY"
exit "$FAILED"
