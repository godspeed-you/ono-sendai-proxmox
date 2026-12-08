# D-C16: Remove the unmaintained `unsafe-libyaml` from the crates plugins link

Ledger: C-16. Class for this package: debt (not a vulnerability; permanent advisory waiver).

## Contract

Spec §45.1/§45.2 and core ADR-0449 (dependency policy); core ADR-0005:104 ("revisit `serde_yaml_ng` if unsuitable; replacing it is a local change").

## Observed

- `cargo tree -i unsafe-libyaml --target all -e normal` in this repository: `unsafe-libyaml 0.2.11` ← `serde_yaml_ng 0.10.0` ← `ono-value`, `ono-kuang-protocol` (and through them `ono-kuang-sdk`). With `--target wasm32-wasip2` the path remains, so the parser is compiled into the plugin component.
- `serde_yaml_ng 0.10.0` is the latest release and still depends on `unsafe-libyaml`. RUSTSEC-2024-0449 (unmaintained, no patched version) names maintained alternatives.
- Core v0.9.1 uses only `serde_yaml_ng` (workspace `Cargo.toml:125`); core's own gate does not see the crate (`deny.toml:16 unmaintained = "workspace"`). A plugin that checks `unmaintained = "all"` must carry a waiver (this repository: `deny.toml`, `scripts/gate.sh`).

## Consequence

An unmaintained, machine-translated C parser is linked into every plugin component built with the SDK, and every plugin carries a permanent waiver that hides future advisories of the same crate.

## Proposed

A maintained safe-Rust YAML implementation, or YAML parsing feature-gated out of `ono-value`, `ono-kuang-protocol` and `ono-kuang-sdk` for component builds (a component does not parse manifests).

## Acceptance criteria (measurable)

1. `cargo tree -i unsafe-libyaml --target all -e normal` finds nothing in core and in a plugin pinned to the release.
2. `cargo deny check advisories` passes with `unmaintained = "all"` and no RUSTSEC-2024-0449 ignore, in core and in a plugin.
3. Every `docs/contracts/**/*.yaml` transcodes to byte-identical JSON before and after the change.
4. `policy.yaml`, permission stores and manifests written by v0.6–v0.9.1 parse identically (golden tests); the YAML depth limit still refuses deep documents; existing fuzz corpora pass.
5. Any YAML 1.1/1.2 scalar difference is documented.

## Related

#172 (closed; ADR-1040: an archived `rustls-pemfile` was replaced and its waiver removed — the precedent), #101 (closed; cargo-deny policy).
