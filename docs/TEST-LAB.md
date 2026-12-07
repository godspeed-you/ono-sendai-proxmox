# Acceptance test lab — Proxmox VE 8.x and 9.x

Status: specification and setup instructions (owner decision D-03, 2026-12-07). **Nothing here has been provisioned or executed.** No agent provisions infrastructure; the owner (or someone the owner authorizes) builds the lab and records the exact versions in §9. Production Proxmox installations are never used.

The lab serves the **real Proxmox integration tier** (TESTING tier 5; gates F-G10, F-G03/F-G04 real-host parts, F-G02 real, F-G06/F-G07 real) and later v0.2 S-gates. Deterministic **fixture tests** (TESTING tiers 1–3) never need the lab and always run first. Evidence states which tier produced it; a fixture result is never reported as a Proxmox result.

## 1. Topology (minimal footprint)

Preferred model: nested virtualization on one dedicated lab hypervisor.

```text
 lab hypervisor (any KVM host with nested virt; not production)
 ├── isolated virtual network "ono-lab" (no route to production networks)
 │   ├── pve8-a   PVE 8.4.x, standalone                  (instance "lab8")
 │   ├── pve9-a   PVE 9.x, cluster "ono9", node 1        (instance "lab9")
 │   ├── pve9-b   PVE 9.x, cluster "ono9", node 2
 │   └── ono-test Ono test host (or the hypervisor itself) running ono + the package
 └── optional NAT uplink for package and template downloads during setup only
```

- **PVE 8:** standalone (F-G10 "standalone on each major").
- **PVE 9:** standalone is covered by testing `pve9-a` **before** it joins the cluster (snapshot `pve9-a@standalone`), then clustered with `pve9-b` (F-G10 "clustered on one"). This saves a fourth VM; the run order is fixed in §8.
- Two-node quorum: both nodes stay online during tests; no QDevice needed for v0.1. v0.2 migration tests use the same two nodes (S-G08).
- The Ono test host reaches TCP 8006 of all three PVE nodes and nothing else is required. PVE nodes need no route to the Ono host.

## 2. Resources

| Component | vCPU | RAM | Disk | Notes |
|---|---|---|---|---|
| pve8-a | 2 | 4 GiB | 40 GiB thin | nested virtualization enabled for its guests |
| pve9-a | 2 | 4 GiB | 40 GiB thin | same |
| pve9-b | 2 | 4 GiB | 40 GiB thin | same |
| ono-test | 2 | 2 GiB | 20 GiB | may be the hypervisor host itself |
| **Total** | **6–8** | **12–14 GiB** | **≈140 GiB** | hypervisor overhead extra |

Hypervisor requirements: x86_64 CPU with VT-x/AMD-V and **nested virtualization enabled** (`kvm_intel nested=Y` or `kvm_amd nested=1`), CPU type `host` passed to the PVE VMs. Nested guests are tiny (below) so the PVE VMs stay small. If nested virtualization is unavailable, QEMU guests can still exist **stopped** (configuration only), which covers v0.1 inventory but not running-VM fields; record the limitation.

## 3. Network and TLS

- One isolated bridge/VLAN `ono-lab`, static addresses, DNS names resolvable from `ono-test` (e.g. `/etc/hosts` on ono-test): `pve8-a.ono-lab.test`, `pve9-a.ono-lab.test`, `pve9-b.ono-lab.test` (`.test` is reserved, RFC 6761).
- TLS uses each installation's own cluster CA (`/etc/pve/pve-root-ca.pem`, distinct per PVE 8 install and per PVE 9 cluster). Copy each CA to `ono-test` as the instance CA file. Node certificates must carry the DNS name used by Ono (regenerate with `pvecm updatecerts --force` after setting the hostname, or install a lab-CA certificate via the GUI).
- Negative TLS cases need no extra infrastructure: wrong CA (use the PVE 8 CA for a PVE 9 instance), hostname mismatch (an extra `/etc/hosts` alias such as `wrong-name.ono-lab.test` pointing at pve9-a), plaintext (port 8006 speaks only TLS; the plaintext case stays a fixture test).

## 4. Accounts, tokens and permissions

Executed by the lab operator on each PVE installation (commands to be checked against `pveum help` of the installed version and recorded):

```sh
pveum role add OnoReadOnly --privs "Sys.Audit,VM.Audit,Datastore.Audit"
pveum user add ono-ro@pve --comment "Ono read-only test user"
pveum acl modify / --users ono-ro@pve --roles OnoReadOnly
pveum user token add ono-ro@pve full --privsep 1      # token "full": audit on /
pveum acl modify / --tokens 'ono-ro@pve!full' --roles OnoReadOnly
pveum user token add ono-ro@pve partial --privsep 1   # token "partial": audit on a subset
pveum acl modify /vms/9100 --tokens 'ono-ro@pve!partial' --roles OnoReadOnly
pveum acl modify /nodes/<node> --tokens 'ono-ro@pve!partial' --roles OnoReadOnly
pveum user token add ono-ro@pve none --privsep 1      # token "none": no ACL at all
```

Minimum permissions for v0.1 routes (source-verified, P-04/P-06/P-07/P-10): `Sys.Audit` on `/` for `/cluster/status`; `VM.Audit` on `/vms/{vmid}`, `Sys.Audit` on `/nodes/{node}`, `Datastore.Audit` on `/storage/{id}` for the corresponding `/cluster/resources` rows and `/nodes` entries; `/version` needs any valid token. The admin account used for setup is never given to Ono; token secrets go into files on `ono-test` only (mode 0600), never into the repository or evidence.

## 5. Representative objects (deterministic)

Created by the operator with fixed identifiers so expected results are stable. Guests use tiny images (e.g. an Alpine or CirrOS disk ≤ 256 MiB, 128 MiB RAM; an Alpine LXC template).

| Object | pve8-a (`lab8`) | pve9 cluster (`lab9`) | Purpose |
|---|---|---|---|
| VM running | 9100 `ono-vm-run` | 9100 `ono-vm-run` on pve9-a | **same VMID and name in both instances** (F-G02) |
| VM stopped | 9101 `ono-vm-stop` | 9101 on pve9-b | stopped state, placement |
| VM template | 9102 `ono-tmpl` | 9102 on pve9-a | template flag |
| CT running | 9200 `ono-ct-run` | 9200 on pve9-b | LXC distinct from QEMU |
| CT stopped | 9201 `ono-ct-stop` | — | stopped LXC |
| Storage | `local`, `local-lvm` (default) | `local`, `local-lvm` per node + `labshared` (directory storage marked shared, or NFS from the hypervisor) | node-scoped views, same storage ID on two nodes, `shared` flag |
| Bridge | `vmbr0` | `vmbr0` on both nodes | v0.2 same bridge name on different nodes |
| Hostile text | VM 9100 notes/description with an instruction-like string and an ANSI escape; a tag with unusual characters | same | F-G14 |

## 6. Visibility scenarios

| Scenario | How | Expected v0.1 result |
|---|---|---|
| Full audit | token `full` | all objects above; `coverage: visible-to-credential` (never `complete`) |
| Partially visible | token `partial` | only VM 9100 and the granted node; other rows absent; `/cluster/status` → `provider.authorization_denied`, cluster properties unknown; **no** absence claims |
| Unauthorized (no ACL) | token `none` | `/cluster/resources` 200 with no rows → successful empty visible result with `coverage: visible-to-credential`; `/cluster/status` 403 |
| Revoked | delete token `full` after a successful read | next call `provider.authentication_failed`, no retry |
| Empty instance | fresh standalone with no guests (pve9-a before guests are created, or after `snapshot` revert) | empty guest lists, nodes/storage present |
| Unreachable | stop pveproxy or the VM of an enrolled instance | `provider.unavailable`; other instance unaffected |
| Wrong CA / hostname | §3 | TLS refusal, no request reaches the API (check `/var/log/pveproxy/access.log`) |

## 7. Fixtures and expected results

- Deterministic fixtures for tiers 1–3 are recorded API answers **synthesized** from the documented schema plus the lab's object table (no copy of a real installation's secrets or addresses). Each fixture has an expected-records file checked by tests.
- After provisioning, the operator captures sanitized real answers (`pvesh get … --output-format json` on the node, or the API with token `full`) **only** to compare shapes with the fixtures; any difference becomes a fixture update reviewed in a commit. Real answers are not committed if they contain addresses, fingerprints or user data beyond the lab table.
- Expected results per gate are listed in the v0.1 ACCEPTANCE witnesses and §6.

## 8. Run order and isolation

1. Fixture tiers (no lab).
2. pve8-a standalone: F-G03/F-G04 real-host parts, F-G06, F-G07, F-G10 (PVE 8 standalone).
3. pve9-a standalone (snapshot `pve9-a@standalone`): F-G10 (PVE 9 standalone).
4. Form cluster `ono9` with pve9-b; create cluster objects; F-G10 (clustered), F-G02 (two instances `lab8` and `lab9` with colliding VMID 9100).
5. Visibility scenarios (§6) on both majors.

Isolation: the lab network has no route to production; tokens are lab-only and revoked at teardown; the Ono test host uses a dedicated `HOME` per run (as the spikes do); no lab credential leaves `ono-test`.

Cleanup: revoke tokens (`pveum user token remove`), delete `ono-ro@pve` and `OnoReadOnly`, revert or destroy the nested VMs; delete token and CA files on `ono-test`; keep only sanitized evidence.

## 9. Version record (to be filled at provisioning)

| Item | pve8-a | pve9-a / pve9-b |
|---|---|---|
| `pveversion -v` (pve-manager, qemu-server, pve-container, pve-access-control) | — | — |
| ISO / image and sha256 | — | — |
| Kernel | — | — |
| Date provisioned / by | — | — |

These values become the "PVE 8 patch / PVE 9 patch / image digest" rows of COMPATIBILITY.
