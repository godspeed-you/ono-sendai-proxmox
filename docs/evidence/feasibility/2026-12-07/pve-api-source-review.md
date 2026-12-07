# PVE API and `pvesh` source review — 2026-12-07

Read-only review of public Proxmox source code. **No Proxmox VE system was contacted and no `pvesh` binary was executed.** Everything below is "verified from source at the named branch tip", not observed runtime behaviour. Live confirmation on PVE 8 and PVE 9 is a mandatory gate (F-G10) that remains NOT RUN.

## Sources

Fetched from the public GitHub mirrors of `git.proxmox.com`, branch tips read on 2026-12-07:

| Repository | PVE 9 line (`master`) | PVE 8 line |
|---|---|---|
| pve-manager | `e14bdc9a7d367b9e73dbec9456b4cd46f4f90753` (debian/changelog 9.3.1, trixie) | `stable-8` `5aee9c094b1d5608e36fec9cf35c6f71c38a1bdc` (8.4.22, bookworm) |
| pve-storage | `3ac027fd9fcd8fdfe6bb3acb1e4b58e8cd1cfde8` | `stable-8` `9aab8f6f52b314fda5e2aceef6472ffd21b7d5b3` |
| pve-common | `54925b0ac565c164355f154b7f97d9cc031005cc` | `stable-bookworm` `91962804ffce2cdb70261f03b2df5c0b7a0a2c4d` |
| pve-access-control | `7596eb2310938e19cb64b61e1d0544f5eaeab264` | `stable-bookworm` `0f258e710ec5a7dfd23d054a29cf0ba65fec2362` |

`master` may be ahead of the newest released PVE 9 packages; the exact tested patch releases remain open (D-03).

## Findings

| ID | Finding | Evidence | Consequence |
|---|---|---|---|
| P-01 | `pvesh` runs every call as `root@pam` and refuses to start unless the effective UID is 0: `die "please run as root\n" if ($username eq 'root@pam') && ($> != 0)`. | pve-common `src/PVE/RESTEnvironment.pm` `setup_default_cli_env` (both lines); `PVE/CLI/pvesh.pm` `setup_environment` calls it. | `local-pvesh` needs root. A non-root Ono cannot run it directly. |
| P-02 | `root@pam` bypasses every ACL check ("root can do anything"). | pve-access-control `src/PVE/RPCEnvironment.pm` (`$user eq 'root@pam'` short-circuits). | `local-pvesh` has **no** upstream least-privilege boundary. Proxmox RBAC does not limit it; read-only rests entirely on what the plugin and any helper allow. |
| P-03 | For a node-scoped path whose node is not the local node, `pvesh` proxies the call to that node over root SSH (`PVE::SSHInfo::ssh_info_to_command`, `pvesh --noproxy …` on the far side). With `--noproxy` it refuses with "proxy loop detected". | `PVE/CLI/pvesh.pm` `proxy_handler`, `check_proxyto` (both lines). | `local-pvesh` on a cluster can open hidden root SSH connections to other nodes for `/nodes/{other}/…` paths. The four v0.1 paths are not node-proxied; v0.2 guest-config and node-network reads are. |
| P-04 | `GET /cluster/resources`: `permissions => { user => 'all' }`, rows filtered per row by `VM.Audit` on `/vms/{vmid}`, `Sys.Audit` on `/nodes/{node}`, `Datastore.Audit` on `/storage/{id}`, `Pool.Audit`, `SDN.Audit`. | pve-manager `PVE/API2/Cluster.pm` `resources` (both lines). | HTTP 200 with filtered rows is normal; coverage is "visible to the credential". |
| P-05 | `/cluster/resources` row `type` enum: PVE 8 `node, storage, pool, qemu, lxc, openvz, sdn`; PVE 9 adds `network`. | same file, return schema (both lines). | Unknown row types must be counted, not fail the answer (fixture covers `sdn` and `network`). |
| P-06 | `GET /cluster/status`: `check => ['perm', '/', ['Sys.Audit']]`. | `PVE/API2/Cluster.pm` `get_status` (both lines). | Needs `Sys.Audit` on `/`; denial must leave cluster properties unknown. |
| P-07 | `GET /nodes`: `user => 'all'`, entries filtered by `Sys.Audit` on `/nodes/{node}`; rows include `ssl_fingerprint`. | `PVE/API2/Nodes.pm` package `PVE::API2::Nodes` `index` (both lines). | Same filtered-coverage semantics. |
| P-08 | `GET /storage` lists **storage configuration** (`user => 'all'`, filtered by `Datastore.Audit` or `Datastore.AllocateSpace` on `/storage/{id}`); entries can carry server addresses, export paths, mount paths and user names. | pve-storage `src/PVE/API2/Storage/Config.pm` `index` (both lines). | Not needed for v0.1 (storage views come from `/cluster/resources`). If ever allowlisted, only identifier and type may leave the plugin (the spike does exactly that). |
| P-09 | The REST API wraps answers in `{"data": …}`; `pvesh get … --output-format json` prints the `data` member itself. | `pvesh.pm` output path; REST convention. | One normalizer with two framings (spike `Framing::{Pvesh, RestEnvelope}`, unit test `both_framings_normalize_identically`). |

## Not verified here

Live response shapes, token privilege-separation behaviour, ACL propagation and the effect of `PVEAuditor` on each route on a running PVE 8 and PVE 9 system; `pvesh` exit codes and stderr; pveproxy TLS defaults and certificate layout. All are F-G10 / F-G00 work.
