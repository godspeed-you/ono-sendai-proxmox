#!/usr/bin/env bash
# Ephemeral test PKI under $1 (never committed): CA "lab", server certificates for each name
# given in $2.. signed by it, a certificate for `wrong-name.test`, and an unrelated CA.
set -euo pipefail
d="$1"; shift; mkdir -p "$d"; cd "$d"
q() { openssl "$@" 2>/dev/null; }
q req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 2 -subj "/CN=ono-proxmox-test-ca" -keyout ca.key -out ca.pem
q req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 2 -subj "/CN=ono-proxmox-other-ca" -keyout other-ca.key -out other-ca.pem
for name in "$@" wrong-name.test; do
  q req -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -subj "/CN=$name" -keyout "$name.key" -out "$name.csr"
  if [[ "$name" =~ ^[0-9.]+$ ]]; then san="IP:$name"; else san="DNS:$name"; fi
  printf "subjectAltName=%s\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n" "$san" > "$name.ext"
  q x509 -req -in "$name.csr" -CA ca.pem -CAkey ca.key -CAcreateserial -days 2 -extfile "$name.ext" -out "$name.pem"
done
