#!/usr/bin/env bash
# Spike B — https-api over host network.connect with TLS and HTTP inside a T2 wasm-component.
# Local deterministic endpoints and synthetic credentials only. No Proxmox system is contacted.
source "$(dirname "$0")/lib.sh"
fresh_work
stage_package "$SPIKE/package/manifest-https.yaml.in"
PKI="$WORK/pki"; CREDS="$WORK/creds"; LOG="$WORK/server.log"
"$SPIKE/scripts/gen-test-pki.sh" "$PKI"
mkdir -p "$CREDS"; chmod 700 "$CREDS"
CANARY="CANARY-$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
TOKEN="ono-spike@pve!readonly=$CANARY"
printf '%s\n' "$TOKEN" > "$CREDS/token"; printf 'not a token\r\nX-Injected: 1\n' > "$CREDS/token-malformed"
cp "$PKI/ca.pem" "$CREDS/ca.pem"; cp "$PKI/other-ca.pem" "$CREDS/other-ca.pem"; chmod 600 "$CREDS"/*
BASE=$((20000 + RANDOM % 20000)); PIDS=()
serve() { # $1 port offset, $2 mode, $3 cert name
  python3 "$SPIKE/tools/pve-test-server.py" --port $((BASE + $1)) --mode "$2" --cert "$PKI/$3.pem" --key "$PKI/$3.key" \
    --fixtures "$SPIKE/fixtures" --log "$LOG" --expect-token "$TOKEN" > /dev/null 2>&1 & PIDS+=($!)
}
serve 0 normal localhost; serve 1 normal pve.invalid; serve 2 unauthorized localhost; serve 3 redirect localhost
serve 4 big localhost; serve 5 hang localhost; serve 6 plain localhost
trap 'kill "${PIDS[@]}" 2>/dev/null || true' EXIT
sleep 1.5
P=io.github.godspeed-you.pvespike; L="load plugin $P"
# One effective grant per capability (a new grant replaces the old): each case grants the one
# port it uses, plus read access to the per-instance credential directory only.
g() { echo "grant capability filesystem.read --plugin $P --scope \"paths=$CREDS/*\" --duration always | select capability scope | to json; grant capability network.connect --plugin $P --scope hosts=localhost --scope ports=$((BASE + $1)) --duration always | select capability scope enforcement | to json; $L;"; }
q() { echo "pvespike:https-get --host ${H:-localhost} --port $((BASE + $1)) --path ${PATHX:-/cluster/resources} --ca_file $CREDS/${CA:-ca.pem} --token_file $CREDS/${TOK:-token} ${2:-}"; }
echo "# Spike B run $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "ono: $("$ONO" --version)  component sha256: $(sha256sum "$WASM" | cut -d' ' -f1)  ports: \$BASE+0..6"
echo
{
case_ B00 "install from path" "install plugin path:$WORK/pkg --confirm | select target status | to json"
case_ B01a "grants install --confirm derived from the manifest (network.connect declares hosts but no ports)" "get permission pvespike | select id state scope | to json"
case_ B01b "contract check: with no ports key in the derived grant, is an arbitrary port reachable? (capabilities.v1.yaml says absent = no port)" "$L; $(q 0) | select kind locator | take 1 | to json"
for p in /cluster/resources /cluster/status /nodes /storage; do
  PATHX=$p case_ "B02$p" "allowlisted GET over plugin-side TLS, trusted per-instance CA" "$(g 0) $(PATHX=$p q 0) | select kind locator vmid node name status backend source | to json"
done
case_ B03 "composition with core operators" "$(g 0) $(q 0) | where kind == \"lxc\" or kind == \"qemu\" | sort vmid | select vmid name | to json"
case_ B04 "plugin refuses a non-GET method before connecting" "$(g 0) $(q 0 '--method POST') | to json"
PATHX=/access/users case_ B05 "plugin refuses a path off the allowlist" "$(g 0) $(PATHX=/access/users q 0) | to json"
CA=other-ca.pem case_ B06 "untrusted issuer is refused (no insecure mode)" "$(g 0) $(CA=other-ca.pem q 0) | to json"
case_ B07 "hostname mismatch is refused (cert for pve.invalid served at localhost)" "$(g 1) $(q 1) | to json"
case_ B08 "broker refuses a host name outside scope (127.0.0.1, same address as localhost)" "$(g 0) $(H=127.0.0.1 q 0) | to json"
case_ B09 "broker refuses a port outside scope" "$(g 0) $(q 1) | to json"
TOK=../../../../etc/hostname case_ B10 "broker refuses a file outside the credential directory" "$(g 0) $(TOK=../../../../etc/hostname q 0) | to json"
case_ B11 "plugin refuses a malformed token file (header injection attempt)" "$(g 0) $(TOK=token-malformed q 0) | to json"
case_ B12 "401 is an authentication failure, not an empty result, and not retried" "$(g 2) $(q 2) | to json"
case_ B13 "a redirect is not followed" "$(g 3) $(q 3) | to json"
case_ B14 "oversized answer is refused at the plugin ceiling" "$(g 4) $(q 4 '--max_bytes 1048576') | to json"
case_ B15 "peer that never answers: plugin-side deadline" "$(g 5) $(q 5 '--timeout_ms 2000') | to json"
case_ B16 "plaintext HTTP peer: TLS handshake fails, no HTTP fallback" "$(g 6) $(q 6) | to json"
case_ B20 "host audit trail of network.connect decisions (destination only: the broker cannot see HTTP)" "get audit --plugin $P --capability network.connect | select capability target result | take 4 | to json"
} > "$WORK/transcript.txt" 2>&1
cat "$WORK/transcript.txt"
echo "### B17 — server-side log (method, path, auth present/matching; never the header value)"
sed "s|$WORK|\$WORK|g" "$LOG"
echo
echo "### B18 — canary secret occurrences in the whole transcript and server log (expected 0)"
grep -c "$CANARY" "$WORK/transcript.txt" "$LOG" | sed "s|$WORK|\$WORK|g" || true
echo
echo "### B19 — canary secret occurrences in the session's state, audit and history files (expected 0)"
grep -rl "$CANARY" "$WORK/home" | sed "s|$WORK|\$WORK|g" || echo "(none)"
