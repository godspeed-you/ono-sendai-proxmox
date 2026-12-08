# Core requirement drafts (not filed)

Deduplicated requirement drafts for the Ono-Sendai core, prepared by this repository for the core owner (AGENTS.md: report a minimal generic core issue with reproduction; never bypass an absent broker capability). **None has been filed.** Filing, wording and priority are the core owner's decisions; this repository does not modify core.

Baseline: published core **v0.9.1** = `160376064d16073845bc694bbb4cd8dcd3d3b43e` (ADR-0023). Citations are `path:line` at that tag unless stated otherwise.

Duplicate search, 2026-12-08: all 345 core issues and 1 pull request (`gh issue list --state all --limit 1000`, titles, bodies and comments), plus core ADR titles. Search terms: network.connect, grant, replace, scope, timeout, deadline, connect, unsafe-libyaml, serde_yaml, RUSTSEC, unmaintained, kuang_api, minimum version, older host, identity_tier, observation, rebind, restart, trap. **No existing issue covers any draft below.** The related issues are listed in each draft.

| Draft | Ledger | Class for v0.1.0 | Title |
|---|---|---|---|
| [D-C12](D-C12-independent-grants.md) | C-12 | Integration + release blocker (D-13) | Several independent, exactly scoped grants of one capability |
| [D-C15](D-C15-connect-deadline.md) | C-15 | Release blocker (D-12) | `network.connect` takes a caller deadline, held to the call deadline |
| [D-C16](D-C16-unmaintained-yaml.md) | C-16 | Debt | Remove the unmaintained `unsafe-libyaml` from the crates plugins link |
| [D-C17](D-C17-minimum-core-version.md) | C-17 | Release blocker | A package can refuse hosts below a stated core release |
| [D-C18](D-C18-trap-recovery.md) | C-18 | Debt | Recovery and visibility after a stateless component traps |

The C-08 re-assessment against v0.9.1 (unchanged; v0.2.0 stays blocked) is recorded in [DEPENDENCIES](../DEPENDENCIES.md) §2 C-08; the existing draft D-C08 stands.
