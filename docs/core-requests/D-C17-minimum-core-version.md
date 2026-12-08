# D-C17: A package can refuse hosts below a stated core release

Ledger: C-17 (new, 2026-12-08). Class for this package: **public-release blocker** — a documented minimum is not enforcement, and the package must not be distributed where an affected older core would run it with broken network-scope enforcement (C-07).

## Contract

- `manifest.v1.yaml:182-230` `compatibility` (`closed: true`, `:185`): `kuang_api`, `ono_language`, `value_protocol`, `schema_language`, `view_protocol`, `platforms` — protocol dimensions only (spec §31.62, "independent version dimensions"); no product-release dimension.
- `lifecycle.v1.yaml:91` and `:385-390`: the install-time compatibility check covers "`kuang_api`, `ono_language` and `platforms`".
- `protocol.v1.yaml` `lifecycle.init` (`:1129-1136`): the negotiated contract carries the host API version, grants and limits — no host release version (`crates/ono-kuang-protocol/src/contract.rs:79-96`).
- Plugin guidelines PSG-055 ask for a mismatched-version refusal.

## Observed (v0.8.0, v0.9.0, v0.9.1; evidence `docs/evidence/v0.1.0/min-version/`, probe `tests/real/probe_min_version.py`)

| Question | v0.8.0 / v0.9.0 (affected) | v0.9.1 |
|---|---|---|
| Package (`kuang_api ">=11.3 <12"`) installs and answers | yes | yes |
| Installed and granted on v0.9.1, then the older binary on the same state (downgrade) | keeps loading and answering with the stored grants | — |
| `compatibility.ono_language: ">=99"` | installs (not checked) | installs (not checked) |
| Unknown field in `compatibility` (probe: `minimum_host_release`) | refused at install: `provider.schema_violation` … `package.invalid: … compatibility: unknown field` (closed section) | refused as well — not a supported mechanism |
| `kuang_api: ">=11.4 <12"` | refused, `package.incompatible` | refused (host is 11.3) |

Source: `Manifest::check_host` (`crates/ono-kuang-protocol/src/manifest.rs:475-505`) compares only `kuang_api` and `platforms`; `ono_language` is parsed (`:894`) but never compared, diverging from `lifecycle.v1.yaml:390`. `HOST_API` is 11.3 from v0.7.0 through v0.9.1 (`crates/ono-kuang-protocol/src/version.rs:20-23`) although v0.9.1 changed security semantics (ADR-1483–ADR-1486; ADR-1485:78-84 "packages, the SDK, the protocol crate and the wire protocol are unchanged").

Fail-closed property of a future field (verified): `RawCompatibility`/`RawManifest` are `#[serde(deny_unknown_fields)]` at v0.8.0, v0.9.0 and v0.9.1; the manifest is parsed at install and re-parsed on every scan, so an older host refuses a package carrying a new field at install (observed, reported as `provider.schema_violation` wrapping `package.invalid` — fail-closed, but under a provider-level code); by the same parse path an installed package carrying the field would not load after a downgrade (source reading; not observable today because no host accepts such a field). Catalog releases are also `deny_unknown_fields` (`catalog.rs:611-624`): the field belongs in the manifest, not the catalog, or the catalog format needs a version.

## Consequence for a provider package

The package can state a minimum core only in documentation. An operator on v0.8.0 or v0.9.0 — or one who downgrades after installing — runs it under the broken scope enforcement that v0.9.1 fixed. No plugin-side check is possible: the component never learns the host release through a documented channel, and inferring it from behaviour would rely on undocumented behaviour.

## Proposed (generic; the core owner chooses)

- (A) `compatibility.ono: "<semver range>"`, checked at install, at load and on every scan against the host binary's own compiled-in release version (covered by the release's signed provenance) — never read from the package, the catalog or the environment.
- (B) A policy to raise the host API minor for every security-relevant change of broker semantics, so `kuang_api` can exclude affected hosts.
- (C) Enforce `ono_language` as `lifecycle.v1.yaml` documents, or remove it from the check's description.

## Acceptance criteria (measurable)

1. Install refusal: on a host below the range, `install plugin` refuses with `package.incompatible`, metadata `dimension: ono`, the required range and the host version, before any file is placed or any grant minted.
2. Load refusal: a package placed on disk without `install` is refused at load with the same error; `get plugin` shows it incompatible.
3. Downgrade: after installing on a newer host, an older binary that knows the field leaves the package unloaded and says why; grants and decisions are retained, not revoked; upgrading again restores it without new consent.
4. Hosts that do not know the field (v0.8.0, v0.9.0, v0.9.1) refuse at install and at load and never ignore it — kept as a core regression test.
5. A malformed range is `package.invalid`.
6. The host version comes only from the binary: tests show environment variables, catalog data and manifest data cannot change it.
7. `ono_language: ">=99"` is refused, or `lifecycle.v1.yaml` no longer claims the check.

## Related

None found. The core's own Kubernetes plugin baseline review (`docs/plugins/reviews/ono-sendai-kubernetes-v0.2.3-baseline.md:13`, `:77`) shows the same gap.
