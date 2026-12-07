# ADR-0018: Release signing and verification (D-04)

Date: 2026-12-07
Status: Accepted (owner direction: signing and verification are mandatory before public publication; publisher credentials, keys and publication authorization stay owner-controlled)

## Context (core v0.8.0, verified in source and contracts)

- A package may carry an **ed25519** signature (`signature.yaml`, format `kuang-signature/1`, key spelled `ed25519:<hex>`) and/or a **Sigstore keyless bundle** (`signature.sigstore.json`); where both are present both must verify (`lifecycle.v1.yaml`). The bundle is verified offline against core's embedded trust root; a bundle without a transparency-log entry is refused; SCT and inclusion proof are not verified.
- Both sign the same canonical description: `kuang-signature/1`, package id, version, publisher, then one `file <sha256> <path>` line per file (all files except the two signature files).
- The catalog/install **content digest** is a separate sha256 over the file list (`kuang-sign digest`).
- A `.kuang` is an uncompressed ustar of the package directory plus the signature files. Core installs archives only from an `https://` catalog artifact, or a package **directory** by path. The manifest contract text still mentions `.k11` and a `SIGNATURE` entry — stale relative to the code (recorded, not relied on).
- Publisher trust is enrolled by editing `trust.yaml` (`<config>/kuang/trust.yaml` or `/etc/ono/kuang/trust.yaml`, format `kuang-trust/1`, `keys:` and `identities:` lists); no CLI enrollment command exists. A valid signature from an unenrolled publisher is `trust: unknown`. An invalid signature blocks installation. An unsigned package installs under local-development semantics with a warning. A signed WASM package from an unknown publisher still installs with `--confirm`.
- `verify plugin <id|path:dir>` reports integrity, signature, publisher, key, trust, transparency (always `unknown`), compatibility, manifest, runtime and blocking failures.
- Publisher tooling: `kuang-sign keygen | sign | verify | digest | describe | pack`.

## Decision

1. **Both signatures for public releases:** a Sigstore keyless bundle produced by this repository's release workflow on a tag (GitHub OIDC, `id-token: write`, no long-lived secret), **and** an ed25519 signature with an owner-held key, so that operators can enrol either a workflow identity or a key. If the owner decides against a long-lived key, keyless only is acceptable by amending this ADR; unsigned public releases are not.
2. **Publisher:** `io.github.godspeed-you`; workflow identity `https://github.com/godspeed-you/ono-sendai-proxmox/.github/workflows/release.yml@refs/tags/v*` with issuer `https://token.actions.githubusercontent.com`. Keys and OIDC permissions are owner-controlled; no key, token or signing material is ever committed or available to the implementation agent.
3. **Publisher procedure (release workflow, owner-authorized only):** build the component reproducibly → assemble the package directory (manifest, contribution files, component) → `kuang-sign describe <dir> --out description` → `cosign sign-blob --bundle <dir>/signature.sigstore.json description` (keyless) → `kuang-sign sign <dir> --key <owner key>` (owner-run or protected environment) → `kuang-sign verify <dir>` → `kuang-sign digest <dir>` (catalog digest) → `kuang-sign pack <dir> --out ono-proxmox-<version>.kuang` → publish the `.kuang`, the digest, `SHA256SUMS` and the bundle as release assets; a catalog entry (`artifact`, `digest`, optional `signing_key`) is provided for operators.
4. **Operator procedure (documented in the user guide):** enrol the workflow identity or key in `trust.yaml` → add the catalog entry (or unpack to a directory) → `verify plugin …` must show `integrity: valid`, `signature: valid`, `trust: trusted`, no blocking failures → `install plugin …`. The guide states that `trust: unknown` is not acceptance even though core would install it with `--confirm`.
5. **Local acceptance (F-G11):** test-only ephemeral ed25519 keys generated per run, never committed; tests cover valid, tampered-file, wrong-key, unenrolled (`unknown`) and revoked (`untrusted`) cases through `verify plugin` and `install plugin` on the real host.
6. **Gate:** no tag, release or catalog publication without the owner's explicit authorization; signing is executed only in the owner-controlled workflow.

## Consequences

F-G11 tests both signature forms where tooling exists in CI (cosign for keyless). Transparency is reported `unknown` by core; the release notes say so. If core changes the archive or trust format, this ADR is re-validated at the release baseline (ADR-0017).

## Verification

F-G11 and the release checklist; IDs F13, F14.
