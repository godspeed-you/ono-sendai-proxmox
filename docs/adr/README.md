# Architecture decision records

ADRs 0001–0004 are proposed for maintainer adoption and amended by later ADRs as noted in each; ADR-0005 to ADR-0022 are accepted (ADR-0016 by owner decision D-11 on 2026-12-07); accepted status must be recorded before freeze. Subsequent ADRs use sequential identifiers; never rewrite history to erase superseded decisions.

- [0001: External provider boundary](0001-provider-boundary.md)
- [0002: Identity and visibility](0002-identity-visibility.md)
- [0003: Read-only first and brokered access](0003-read-only-security.md)
- [0004: Incremental specification](0004-incremental-specification.md)
- [0005: Apache License 2.0](0005-apache-2-0-license.md) — Accepted
- [0006: Transport-agnostic provider with explicit backends](0006-transport-agnostic-backends.md) — Accepted
- [0007: Provider-native token files for https-api](0007-provider-native-token-files.md) — Accepted (temporary)
- [0008: Plugin-side TLS over brokered connections](0008-plugin-side-tls.md) — Accepted (temporary)
- [0009: T2 WASM component, no automatic T1 fallback](0009-t2-wasm-isolation.md) — Accepted
- [0010: Read-only enforcement at every layer](0010-read-only-enforcement-layers.md) — Accepted
- [0011: Observation identity semantics](0011-observation-identity.md) — Accepted, with core deviation
- [0012: Metadata as typed schema fields](0012-metadata-as-schema-fields.md) — Accepted (temporary)
- [0013: Core, SDK and guideline pins](0013-compatibility-pins.md) — Accepted
- [0014: Package identity and naming](0014-package-identity.md) — Accepted
- [0015: Containment, dependencies and navigation](0015-navigation-mapping.md) — Accepted as design
- [0016: Release strategy — https-api first](0016-release-strategy.md) — Accepted (owner, D-11)
- [0017: Core baseline and release sequencing](0017-core-baseline-and-release-sequencing.md) — Accepted
- [0018: Release signing and verification](0018-release-signing-and-verification.md) — Accepted (D-04)
- [0019: TLS crypto provider for the WASM component](0019-tls-crypto-provider.md) — Accepted
- [0020: v0.1.0 declares no host place identity](0020-v010-no-host-place-identity.md) — Accepted
- [0021: Instance configuration file and credential layout](0021-instance-configuration.md) — Accepted
- [0022: Network permission model](0022-network-permission-model.md) — Accepted
- [0023: Release baseline core v0.9.1](0023-release-baseline-core-v091.md) — Proposed (tentative until the core v0.9.1 release)

Template: title, date, status, context, decision, alternatives, consequences, verification, related requirement IDs, supersedes/superseded by.
