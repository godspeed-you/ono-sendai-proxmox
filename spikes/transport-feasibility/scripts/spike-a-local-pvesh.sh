#!/usr/bin/env bash
# Spike A — local-pvesh over host process.exec, T2 wasm-component, MOCK pvesh only.
source "$(dirname "$0")/lib.sh"
fresh_work
stage_package "$SPIKE/package/manifest-pvesh.yaml.in"
P=io.github.godspeed-you.pvespike
L="load plugin $P"
echo "# Spike A run $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "ono: $("$ONO" --version)  component sha256: $(sha256sum "$WASM" | cut -d' ' -f1)"
echo
case_ A00 "install from path (grants the declared process.exec programs scope)" "install plugin path:$WORK/pkg --confirm | select target status | to json"
# A capability holds one effective grant: a second `grant capability process.exec` replaces the
# first (observed in this spike). Each case therefore grants exactly the one program it runs.
g() { echo "grant capability process.exec --plugin $P --scope programs=$WORK/bin/mock-pvesh-$1 --scope executables=mock-pvesh-$1 --duration always | select capability decision scope enforcement | to json; $L;"; }
case_ A00b "explicit operator grant, scoped to one mock program (process.exec is never granted by install)" "$(g normal)"
case_ A01 "loaded under the wasm execution tier" "$L; get plugin | where id == \"$P\" | select id execution_tier state | to json"
for p in /cluster/resources /cluster/status /nodes /storage; do
  case_ "A02$p" "allowlisted path via mock pvesh, typed and normalized" "$(g normal) pvespike:pvesh-get --path $p --program $WORK/bin/mock-pvesh-normal | select kind locator vmid node name status backend coverage | to json"
done
case_ A03 "composition with core operators" "$(g normal) pvespike:pvesh-get --path /cluster/resources --program $WORK/bin/mock-pvesh-normal | where kind == \"qemu\" | sort vmid desc | select vmid name status | take 2 | to json"
case_ A04 "plugin refuses a path off the allowlist before any exec" "$(g normal) pvespike:pvesh-get --path /access/users --program $WORK/bin/mock-pvesh-normal | to json"
case_ A05 "plugin refuses traversal / suffix spellings" "$(g normal) pvespike:pvesh-get --path /cluster/resources/../../access --program $WORK/bin/mock-pvesh-normal | to json"
case_ A06 "broker refuses a program outside the granted scope (/bin/sh while only mock-pvesh-normal is granted)" "$(g normal) pvespike:pvesh-get --path /nodes --program /bin/sh | to json"
case_ A07 "broker refuses /usr/bin/pvesh (not granted in this spike; also absent on this machine)" "$(g normal) pvespike:pvesh-get --path /nodes --program /usr/bin/pvesh | to json"
case_ A08 "nonzero exit is a failure, stderr is not echoed" "$(g fail) pvespike:pvesh-get --path /nodes --program $WORK/bin/mock-pvesh-fail | to json"
case_ A09 "plugin-side timeout (hung program)" "$(g hang) pvespike:pvesh-get --path /nodes --program $WORK/bin/mock-pvesh-hang --timeout_ms 1500 | to json"
case_ A09b "same session: is the hung program still alive 3 s after the plugin cancelled its stream?" "$(g hang) try { pvespike:pvesh-get --path /nodes --program $WORK/bin/mock-pvesh-hang --timeout_ms 1500 } catch e { \$e | select name | to json }; sleep 3s; get process | where name == \"mock-pvesh-hang\" | select pid name state | to json"
echo "### A09c — after the shell exited (host kills recorded children on exit, ADR-0959)"
sleep 1; pgrep -af "$WORK/bin/mock-pvesh-hang" | sed "s|$WORK|\$WORK|g" || echo "(no process)"; echo
case_ A10 "plugin-side output ceiling (flood)" "$(g flood) pvespike:pvesh-get --path /nodes --program $WORK/bin/mock-pvesh-flood --max_bytes 1048576 | to json"
case_ A11 "privilege probe: sudo -n from a process.exec child" "$(g sudo-probe) pvespike:pvesh-get --path /nodes --program $WORK/bin/mock-pvesh-sudo-probe | to json"
case_ A14 "host audit trail of process.exec decisions (what the broker saw)" "get audit --plugin $P --capability process.exec | select capability target result | take 4 | to json"
echo "### A12 — what the mock recorded (argv, uid, NoNewPrivs, environment keys)"
find "$WORK/home" -name mock-pvesh.log -exec cat {} + | sed "s|$WORK|\$WORK|g"
echo
echo "### A13 — leftover processes from this run after the shell exited"
sleep 2; pgrep -af "$WORK/bin/" | sed "s|$WORK|\$WORK|g" || echo "(none)"
pkill -f "$WORK/bin/" 2>/dev/null || true
