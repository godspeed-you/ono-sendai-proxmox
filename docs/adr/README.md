# Architecture decision records

ADRs 0001–0004 are proposed for maintainer adoption and amended by later ADRs as noted in each; ADR-0005 to ADR-0015 are accepted; ADR-0016 is proposed and awaits the owner's backend decision; accepted status must be recorded before freeze. Subsequent ADRs use sequential identifiers; never rewrite history to erase superseded decisions.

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
- [0016: Release strategy — https-api first](0016-release-strategy.md) — Proposed (owner decision)

Template: title, date, status, context, decision, alternatives, consequences, verification, related requirement IDs, supersedes/superseded by.
