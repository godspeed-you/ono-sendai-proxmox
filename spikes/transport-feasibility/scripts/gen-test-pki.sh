#!/usr/bin/env bash
# Ephemeral test PKI under $1 (never committed): a trusted CA with a server certificate for
# `localhost`, a second certificate from the same CA for `pve.invalid` (hostname mismatch), and
# an unrelated CA (untrusted issuer). Keys stay in the throw-away work directory.
set -euo pipefail
d="$1"; mkdir -p "$d"; cd "$d"
q() { openssl "$@" 2>/dev/null; }
q req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 2 -subj "/CN=spike-test-ca" -keyout ca.key -out ca.pem
q req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 2 -subj "/CN=spike-other-ca" -keyout other-ca.key -out other-ca.pem
for name in localhost pve.invalid; do
  q req -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -subj "/CN=$name" -keyout "$name.key" -out "$name.csr"
  printf "subjectAltName=DNS:%s\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n" "$name" > "$name.ext"
  q x509 -req -in "$name.csr" -CA ca.pem -CAkey ca.key -CAcreateserial -days 2 -extfile "$name.ext" -out "$name.pem"
done
