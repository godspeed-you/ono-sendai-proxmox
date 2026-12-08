# Ono-Sendai Proxmox — user guide (v0.1.0)

Read-only access to Proxmox VE clusters, nodes, QEMU VMs, LXC containers and storage views as typed Ono values, over the PVE REST API. v0.1.0 is **not released**; this guide describes the implemented behaviour of the integration candidate on Ono v0.9.1 (release baseline; requires Ono 0.9.1 or later within 0.9.x). Commands that are not listed here do not exist.

## What you get, and what you do not

- `get pve-cluster`, `get pve-node`, `get pve-vm`, `get pve-container`, `get pve-storage` — typed records you can filter, sort, select and serialize with core operators.
- **Read-only.** Only `GET` requests to four API routes (`/version`, `/cluster/status`, `/cluster/resources`, `/nodes`). No write path exists in the package.
- **No navigation.** Records are values, not places: `enter`, pins and `trail` do not apply to them in v0.1.0. VMIDs and names are reused by Proxmox, so two reads showing `qemu/100` are not proof of the same VM (`identity_assurance: locator-only`).
- **Coverage is per token.** `coverage: visible-to-credential` means "complete for what this token may see", never "complete for the cluster". An empty result means "nothing visible to this token".

## 1. Prepare Proxmox (once per installation)

Create a dedicated user, an audit-only role and a **privilege-separated** API token. Never use `root@pam`, an administrator role or a token without privilege separation.

```sh
pveum role add OnoReadOnly --privs "Sys.Audit,VM.Audit,Datastore.Audit"
pveum user add ono-ro@pve --comment "Ono read-only"
pveum acl modify / --users ono-ro@pve --roles OnoReadOnly
pveum user token add ono-ro@pve ono --privsep 1
pveum acl modify / --tokens 'ono-ro@pve!ono' --roles OnoReadOnly
```

Grant narrower ACL paths instead of `/` if you want Ono to see less; the plugin reports exactly what the token may see. `/cluster/status` needs `Sys.Audit` on `/`; without it `pve-cluster` shows `mode: unknown` and `cluster_status_access: denied`. (Check the commands against `pveum help` of your PVE version.)

Export the CA that issued the API certificate: for the default self-signed setup, copy `/etc/pve/pve-root-ca.pem` from a node. The certificate must be valid for the host name you configure.

## 2. Configure Ono's side

Everything lives under `~/.config/ono-proxmox/` (the package may read nothing else):

```text
~/.config/ono-proxmox/instances.toml
~/.config/ono-proxmox/credentials/<instance-id>.token   # mode 0600
~/.config/ono-proxmox/ca/<instance-id>.pem
```

`instances.toml`:

```toml
format = "ono-proxmox-instances/1"

[[instance]]
id = "lab9"                                  # lower-case letters, digits, '-'; stable
alias = "Lab PVE 9"
backend = "https-api"                        # required; the only backend of v0.1.0
endpoint = "https://pve9-a.example.test:8006"  # https, host[:port]; nothing else
```

The token file holds one line, `USER@REALM!TOKENID=SECRET`, e.g. `ono-ro@pve!ono=…`. Never put a token into `instances.toml`; unknown keys are rejected (without echoing their values).

## 3. Install and grant

```text
install plugin path:/path/to/proxmox --confirm      # or from a catalog, after verification (below)
```

Installation grants read access to the three paths above and nothing else. It grants **no network access**. Each endpoint is granted separately, for exactly its host and port:

- interactively: the first read asks `hosts=<host> ports=<port>`; answer `a` (always) or `s` (this session) and press Enter — any other answer denies the endpoint for the rest of the session;
- in scripts: `grant capability network.connect --plugin io.github.godspeed-you.proxmox --scope hosts=<host> --scope ports=<port> --duration always`

Never grant `network.connect` without both `hosts` and `ports`, and never use `set permission … pve-api --decision allow` without both scopes.

**Known limitation (Ono v0.8.0 and v0.9.1):** Ono keeps only one network grant for the package at a time — a new grant (explicit or interactive "always") replaces the previous one. With several instances, grant the endpoint of the instance you are about to read before switching (core dependency C-12). Re-granting one endpoint at a time is a workaround for this Ono limitation, not the intended behaviour: unattended scripts cannot read several instances, and v0.1.0 will not be released until Ono supports several exact grants.

The package shows as `degraded` ("network.connect not granted") until an endpoint is granted; that is expected.

## 4. Use

```text
get pve-cluster --instance lab9
get pve-vm --instance lab9 | where status == "running" | select vmid name node
get pve-container --instance lab9 | sort memory_used desc | take 5
get pve-storage --instance lab9 | select storage node disk_used disk_total coverage
get pve-vm --instance lab9 | where memory_limit >= 4GiB | to json
```

`--instance` may be omitted when exactly one instance is configured. Options: `--node` (all but `pve-cluster`), `--vmid` (`pve-vm`, `pve-container`), `--storage` (`pve-storage`), all exact matches. Field reference: `help get pve-vm`, `get pve-vm --instance lab9 | take 1 | type`.

Every record carries `instance`, `native_kind`, `locator`, `backend`, `source_route`, `observed_at` (local acquisition time), `coverage`, `identity_assurance` and, when a field was unusable, `diagnostics`.

## 5. Troubleshooting

| Message | Meaning | Remedy |
|---|---|---|
| `permission.required … hosts=H ports=P` | No grant for this endpoint | Grant exactly that host and port (§3) |
| `capability.scope_violation … network.connect` | The current grant names another endpoint (often: the grant was replaced) | Grant this endpoint |
| `resolve.ambiguous` | Several instances, no `--instance` | Add `--instance <id>` |
| `provider.unsupported … backend` | `local-pvesh`/`remote-pvesh` are not in v0.1.0 | Use `https-api` |
| `provider.unavailable [tls] … configured CA` | Certificate not issued by the CA in `ca/<id>.pem` | Export the right CA |
| `provider.unavailable [tls] … host name` | Certificate not valid for the configured host | Use the certificate's DNS name in `endpoint` |
| `provider.unavailable [unreachable]` | Endpoint did not answer | Network / pveproxy |
| `provider.authentication_failed` | Token rejected (deleted, wrong secret) | Fix the token file |
| `provider.authorization_denied` | Token lacks a privilege for the route | Adjust the role/ACL |
| `provider.unsupported … PVE N` | PVE major other than 8 or 9 | — |
| `provider.inconclusive … row(s) omitted` | Some rows were invalid; the valid ones were emitted with `coverage: partial` | Usually a PVE data issue; see `diagnostics` |
| `provider.schema_violation` | The answer was malformed or larger than 16 MiB | — |
| `runtime.trap` / `runtime.memory_limit` | The package's component stopped (for example at its memory ceiling); the shell keeps working | Run `load plugin io.github.godspeed-you.proxmox` or start a new session; until then, reads of this package are refused although `get plugin` still shows `enabled` (core C-18) |

## 6. Security notes

- Enforced by Ono's broker: which host/port the package may connect to and which files it may read. **Enforced only by the package's own code:** GET-only, the route allowlist, TLS verification. Ono cannot see HTTP methods.
- The token is read into the package's memory for each request; Ono (v0.8.0, v0.9.1) has no credential mediation (core C-04). Protect the token file (0600) and keep the token audit-only.
- Proxmox names, notes and tags are treated as data and passed through unchanged.
- Use **Ono 0.9.1 or later** (within 0.9.x). Ono v0.8.0 and v0.9.0 have security findings about network grant scopes that v0.9.1 fixes; neither the package nor its manifest can detect or refuse an older shell (core C-17), so older versions will install and run it — the minimum is your responsibility, and it also applies after a downgrade. On any version, grant exactly one host and port as described above.

## 7. Verifying a release (when published)

Releases will be signed (Sigstore bundle from the release workflow and an ed25519 key). Enrol the publisher in `~/.config/ono/kuang/trust.yaml`, run `verify plugin …` and install only if `signature: valid`, `trust` is a trusted value and `blocking_failures` is empty. `trust: unknown` is not acceptance.
