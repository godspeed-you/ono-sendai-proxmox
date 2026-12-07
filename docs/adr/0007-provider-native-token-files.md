# ADR-0007: Provider-native token files for https-api (Q-01)

Date: 2026-12-07
Status: Accepted (temporary architecture until core credential mediation exists; DEPENDENCIES C-04)
Refined by: ADR-0021 (fixed configuration and credential layout under `~/.config/ono-proxmox/`; configuration no longer names file paths).

## Context

Core v0.8.0 keeps no secret store and issues no usable secret handle (core ADR-1016); no host call consumes one (ADR-0573). external-system-provider §8.2 permits provider-native authentication; guideline PSG-043 requires saying so and claiming no brokered handling.

## Decision

- `local-pvesh` uses no Proxmox API token (it runs as root@pam, P-01) — which is a privilege problem, not a credential advantage (ADR-0010, ADR-0016).
- `https-api` authenticates with a **dedicated, privilege-separated, read-only PVE API token** (`USER@REALM!TOKENID`, privsep on, role limited to audit privileges on the intended paths). Root, `root@pam` tokens and administrator roles are refused by documentation and detected where the API allows (see F04-H).
- The token lives in a **token file per instance**, referenced by path in the instance configuration — never inline, never in argv, environment or URL. The plugin reads it through `filesystem.read` scoped to that exact path (or the instance's credential directory), immediately before use, and drops it after building the request.
- The file format is one line `USER@REALM!TOKENID=SECRET`; the parser refuses whitespace, control characters and extra separators (spike B11).
- No private secret store, no keyring integration, no caching of the token across invocations, no claim of credential mediation in any document, prompt or manifest comment.

## Alternatives

User/password tickets (rejected: broader, interactive, CSRF token handling); environment variables (rejected: spec §31.20 forbids bulk environment access, and env is not a store, ADR-1016); a private encrypted store in the plugin (rejected: PSG-062/PSG-043, "no private replacement").

## Consequences

The token is in component memory during a call (disclosed in SECURITY). Operators must create and protect the file (mode 0600, own user). When core ships credential mediation (#314), a new ADR replaces this one and the file path becomes a secret reference.

## Verification

F-G04: canary token never appears in values, errors, logs, audit, history or Ono state (spike B18/B19 show the mechanism); file outside scope refused (B10); malformed file refused (B11). IDs F03, F04, F08, F12.
