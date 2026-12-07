#!/usr/bin/env bash
# Spike C — what identity guarantee does the host attach to a contributed target on ono 0.8.0?
# Variant "identity": schema identity = [locator] (e.g. qemu/100). Variant "no-identity": schema
# declares no identity fields. Mock pvesh only; VM 100 is deleted and a different VM is created
# with the same VMID between two observations in one session.
# Build first: target/pvespike-identity.wasm and target/pvespike-no-identity.wasm (README).
source "$(dirname "$0")/lib.sh"
P=io.github.godspeed-you.pvespike
M=/tmp/pvespike-c/mock-pvesh     # fixed path the spike's target provider runs
san() { sed -e "s|$WORK|\$WORK|g" -e "s|\"hostname\":\"[^\"]*\"|\"hostname\":\"<host>\"|g" -e "s|host:[A-Za-z0-9.-]*|host:<host>|g"; }
look_fields='look --json | from json | select place.spatial_id place.name place.identity_tier place.lifetime place.tombstone | to json'
echo "# Spike C run $(date -u +%Y-%m-%dT%H:%M:%SZ) — ono: $("$ONO" --version)"
for variant in identity no-identity; do
  fresh_work
  WASM="$SPIKE/target/pvespike-$variant.wasm" stage_package "$SPIKE/package/manifest-pvesh.yaml.in"
  mkdir -p "$(dirname "$M")"; cp "$WORK/bin/mock-pvesh-normal" "$M"
  echo "## variant: $variant  (component sha256 $(sha256sum "$SPIKE/target/pvespike-$variant.wasm" | cut -d' ' -f1))"
  ono_run "install plugin path:$WORK/pkg --confirm | select status | to json" | san
  G="grant capability process.exec --plugin $P --scope programs=$M --scope executables=mock-pvesh --duration always | select capability | to json; load plugin $P;"
  E="pvespike:pvesh-get --path /cluster/resources --program $M | where locator == \"qemu/100\" | enter"
  echo "### C1-$variant — enter VM qemu/100, then VM 100 is deleted and a DIFFERENT VM is created with VMID 100"
  ono_run "$G $E; $look_fields; exec:cp $WORK/bin/mock-pvesh-recreated $M; $look_fields" | grep -v 'answerable\|^loaded' | san
  cp "$WORK/bin/mock-pvesh-normal" "$M"
  echo "### C2-$variant — enter VM qemu/100, then VM 100 is deleted (no replacement)"
  ono_run "$G $E; $look_fields; exec:cp $WORK/bin/mock-pvesh-deleted $M; $look_fields" | grep -v 'answerable\|^loaded' | san
  echo
  rm -rf "$WORK"
done
rm -rf "$(dirname "$M")"
