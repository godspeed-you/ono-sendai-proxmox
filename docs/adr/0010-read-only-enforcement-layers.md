# ADR-0010: Read-only enforcement at every layer, labelled by who enforces it (Q-04)

Date: 2026-12-07
Status: Accepted (supersedes in part ADR-0003, whose decisions stand but whose wording implied broker enforcement of GET-only)
Refined by: ADR-0022 (network grants are JIT or explicit, exact host and port, never install-time).

## Decision

Read-only is enforced at each applicable layer, and every document names the layer:

| Layer | https-api | local-pvesh | Enforced by |
|---|---|---|---|
| L1 Plugin code | Fixed method GET, route allowlist, typed parameters, no redirects | Fixed argv `get <route> --output-format json`, route allowlist, `--noproxy`-style refusal of node-proxied routes | **Plugin** (advisory to the host) |
| L2 Ono capability | `network.connect` scoped to the instance host **and explicit port**; `filesystem.read` scoped to the token and CA paths; no `provider.mutate`, no `process.exec` | `process.exec` scoped to the absolute `pvesh` path; no `network.connect`, no `provider.mutate` | **Broker** (enforcement level `broker`) — but the broker sees destinations and programs, never HTTP methods or argv (DEPENDENCIES C-01, C-06) |
| L3 Contribution declaration | No command declares an `action`, `mutates: true` or `provider.mutate`; the host refuses mutating contributions without it | same | **Host** (family-level `provider.mutate` check) |
| L4 OS authorization | Plugin process is the Ono user; component has no OS access of its own | `pvesh` requires EUID 0 (P-01); Ono must not run as root; no sudo (A11) | **OS** — blocks local-pvesh today |
| L5 Proxmox RBAC | Dedicated privsep token with an audit-only custom role (v0.1: `Sys.Audit`, `VM.Audit`, `Datastore.Audit` on the intended paths; built-in `PVEAuditor` only after its per-version privilege set is verified); the upstream boundary | None: root@pam bypasses ACLs (P-02) | **Proxmox** |

Rules:
- The broker is never described as enforcing HTTP methods or paths.
- A local read-only grant never implies a read-only upstream credential (PSG-045); the token's role is the upstream boundary and is documented per route.
- Commands declare `risk: mutate` where core requires it for their transport capability (DEPENDENCIES C-14) and say in their help that they perform only GET requests.

## Verification

F-G03/F-G04/F-G12: request capture shows only GET to allowlisted routes even with a broader token; broker refusals for host, port and file scope; absence of `provider.mutate` in the manifest. IDs F03, F04, F12.
