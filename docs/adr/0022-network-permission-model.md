# ADR-0022: Network permission model — exact host and port, never an install-time network grant

Date: 2026-12-07
Status: Accepted
Refines: ADR-0010 (layer L2)

## Context

Instance hosts are unknown when the package is built. Core grants for `network.connect` must therefore be decided after installation. The feasibility phase found that certain grant shapes are enforced more broadly than the documented contract (DEPENDENCIES C-07, under confidential triage). Plugin-side checks cannot compensate for a broad core grant, so the package must never ask for one. `network.connect` is consent class B (phases `install`, `jit`, `explicit`); JIT consent mints a grant scoped to exactly the destination the call names.

## Decision

- Manifest `kuang-package/2` with an explicit `permissions` section. The network permission `pve-api` (kind `external-observe`, capability `network.connect`) has phase **`jit`** and is listed in **no profile**. Installing, enabling or loading the package therefore creates no network grant.
- Interactive use: the first call to a new instance endpoint asks for consent for that exact `host` and `port`; the grant stores exactly that entry.
- Non-interactive use: the operator grants each endpoint explicitly before use: `grant capability network.connect --plugin io.github.godspeed-you.proxmox --scope hosts=<host> --scope ports=<port> --duration <d>`. The documentation never shows a grant without both keys, a wildcard host, or an unscoped grant.
- The plugin connects only to the configured endpoint host and port of the selected instance (plugin rule), so a consent prompt never names anything else.
- `filesystem.read` (ADR-0021) is phase `install` in the `recommended` profile with its concrete paths; `clock.read` is automatic. No other capability is requested.
- Verification O-10: before F-G02 real-host runs, confirm on the development baseline that grants for two instance endpoints can coexist (JIT consents or explicit grants). If they cannot, multi-instance real-host tests are BLOCKED (DEPENDENCIES C-12), and the limitation is documented rather than worked around.

## Verification

F-G03/F-G04: after `install plugin --confirm`, `get permission proxmox` shows the network permission undecided/denied; a call without a grant is refused (`permission.required`); with an exact grant, other hosts and ports are refused by the broker. IDs F04, F12.
