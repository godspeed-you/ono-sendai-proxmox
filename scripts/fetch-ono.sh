#!/usr/bin/env bash
# Downloads an official Ono-Sendai release and verifies it before anything runs it (SPEC O-07,
# ADR-0018): the Sigstore signature over SHA256SUMS and over the build provenance, both bound to
# the core release workflow for exactly this tag; the package digest against SHA256SUMS and the
# pin; the provenance naming the pinned source commit. Then extracts `ono` and its own
# `kuang-compile` (never installed system-wide) into $ONO_PROXMOX_CACHE/ono-<version>/.
#
#   scripts/fetch-ono.sh [<version> <commit> <deb-sha256>]   (default: the release baseline)
# Prints the verification record on stdout. Exit status is non-zero on any mismatch.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/env.sh
. scripts/pins.env
version="${1:-$ONO_VERSION}" commit="${2:-$ONO_COMMIT}" deb_sha="${3:-$ONO_DEB_SHA256}"
COSIGN="$WASI_SDK_CACHE/tools/bin/cosign"
[ -x "$COSIGN" ] || { echo "cosign missing: run scripts/fetch-tools.sh" >&2; exit 2; }
out="$WASI_SDK_CACHE/ono-$version"
deb="ono_${version}_amd64.deb"
base="https://github.com/$ONO_RELEASE_REPO/releases/download/v$version"
identity="https://github.com/$ONO_RELEASE_REPO/.github/workflows/release.yml@refs/tags/v$version"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
for f in SHA256SUMS SHA256SUMS.sigstore.json build-provenance.json build-provenance.json.sigstore.json "$deb"; do
  curl -fsSL --retry 3 -o "$f" "$base/$f"
done
echo "release: $base"
echo "identity: $identity"
echo "== cosign verify-blob SHA256SUMS"
"$COSIGN" verify-blob --bundle SHA256SUMS.sigstore.json --certificate-oidc-issuer "$ONO_OIDC_ISSUER" \
  --certificate-identity "$identity" SHA256SUMS 2>&1
echo "== cosign verify-blob build-provenance.json"
"$COSIGN" verify-blob --bundle build-provenance.json.sigstore.json --certificate-oidc-issuer "$ONO_OIDC_ISSUER" \
  --certificate-identity "$identity" build-provenance.json 2>&1
echo "== sha256sum --check --strict --ignore-missing SHA256SUMS"
sha256sum --check --strict --ignore-missing SHA256SUMS
echo "== pinned digest"
echo "$deb_sha  $deb" | sha256sum -c -
echo "== provenance names the package digest and the pinned commit"
grep -q "$deb_sha" build-provenance.json && echo "package digest: present"
grep -Eq "\"source_commit\": *\"$commit\"" build-provenance.json && echo "source_commit: $commit"
rm -rf "$out" && mkdir -p "$out"
dpkg-deb -x "$deb" "$out"
reported=$("$out/usr/bin/ono" --version)
[ "$reported" = "ono $version" ] || { echo "binary reports '$reported'" >&2; exit 1; }
[ -x "$out/usr/bin/kuang-compile" ] || { echo "kuang-compile missing from the package" >&2; exit 1; }
echo "== extracted"
echo "$reported"
(cd "$out/usr/bin" && sha256sum ono kuang-compile)
