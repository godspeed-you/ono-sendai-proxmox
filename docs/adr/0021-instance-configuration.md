# ADR-0021: Instance configuration file and credential layout (O-04)

Date: 2026-12-07
Status: Accepted
Refines: ADR-0007

## Context

Core v0.8.0 offers packages no configuration API (no manifest config schema, no `config.*` call; `set plugin` has only `--enabled`/`--background`; `lifecycle.init` carries only the contract). The supported pattern is a brokered `filesystem.read` of a `~`-relative path scope; the host resolves `~` to the operator's home (core ADR-0593). A component has no file access of its own.

## Decision

- **Location (fixed):** `~/.config/ono-proxmox/`
  - `instances.toml` — instance list
  - `credentials/<instance-id>.token` — one token file per instance (ADR-0007), mode 0600
  - `ca/<instance-id>.pem` — CA bundle per instance (ADR-0008)
- **Grant:** `filesystem.read` with paths `~/.config/ono-proxmox/instances.toml`, `~/.config/ono-proxmox/credentials/*`, `~/.config/ono-proxmox/ca/*` — nothing else. The configuration names no file paths; the plugin derives token and CA paths from the instance id, so configuration cannot point the plugin at other files.
- **Format:** TOML (maintained parser, no YAML dependency), versioned:

```toml
format = "ono-proxmox-instances/1"

[[instance]]
id = "lab9"                                   # ^[a-z][a-z0-9-]{0,31}$, unique, stable
alias = "Lab PVE 9"                           # display only, unique
backend = "https-api"                         # required; the only value v0.1.0 supports
endpoint = "https://pve9-a.ono-lab.test:8006" # https only; host [+ port]; no userinfo, path, query, fragment
```

- **Validation (before any network I/O):** unknown `format`, unknown keys, duplicate `id` or `alias`, missing or unsupported `backend`, invalid endpoint, missing token or CA file for a used instance, and any secret-looking key are errors naming the instance and key, never echoing values. Port defaults to 8006 when absent.
- **Lifecycle:** read on every invocation (fresh); no persistent state; the package stores nothing; removing the package leaves the directory to the operator (documented). Rotation = replace the token file. Changing `endpoint` or `backend` of an existing `id` is a re-enrollment: documentation tells operators to use a new `id` when the target system changes.
- **Instance selection:** `--instance <id>` selects; with exactly one configured instance it is used implicitly and named in every record; with more than one and no `--instance`, the command fails with an ambiguity error listing the ids, before any I/O.

## Verification

F-G02 (validation, ambiguity, selection), F-G04 (file scope, refusal outside it). IDs F02, F04.
