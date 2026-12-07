# Transport feasibility spike (disposable)

**Not production code.** This directory exists only to produce the evidence in `docs/evidence/feasibility/2026-12-07/` for the architecture reconciliation of 2026-12-07. Production crates must not depend on it, copy from it without review, or be built from it. It may be deleted once the backend decision is implemented.

## What it is

One KUANG/11 `wasm-component` (T2) package, `io.github.godspeed-you.pvespike`, with two commands:

- `pvespike:pvesh-get --path <p>` — the `local-pvesh` backend: host `process.exec` of a program with a fixed argv `get <p> --output-format json`, line-bounded output, plugin-side deadline and output ceiling.
- `pvespike:https-get --host --port --path --ca_file --token_file` — the `https-api` backend: host `network.connect` (raw TCP), TLS 1.2/1.3 and HTTP/1.1 **inside the component** (rustls + ring), CA trust only from the configured file, token read through scoped `filesystem.read`.

A target provider (`pvespike-observation`, fixed route and mock path) exists for Spike C, which checks what identity guarantee the host attaches to contributed targets (feature `no-identity` builds the schema without identity fields).

Both commands share `common/`: the path allowlist (`/cluster/resources`, `/cluster/status`, `/nodes`, `/storage`), the GET-only rule, token parsing, response bounding, and one normalizer for both framings. `--program` and `--method` exist only to demonstrate refusals.

## What it is not

No real `pvesh` (a deterministic mock in `tools/mock-pvesh.py` stands in for it), no Proxmox system (a local TLS server in `tools/pve-test-server.py` imitates the response shape), no instance model, no product schemas, no spatial contributions, no signing (path install, trust `local`).

## Running it

Prerequisites: Rust 1.95 with `wasm32-wasip2`; wasi-sdk (any recent release) for `ring`'s C parts; Python 3; OpenSSL; an **ono 0.8.0** binary (the spikes used the extracted release `.deb`, never a system install).

```sh
SDK=/path/to/wasi-sdk
export CC_wasm32_wasip2=$SDK/bin/clang AR_wasm32_wasip2=$SDK/bin/llvm-ar CFLAGS_wasm32_wasip2="--sysroot=$SDK/share/wasi-sysroot"
cargo test -p spike-common
cargo build --release --target wasm32-wasip2 -p spike-plugin
ONO=/path/to/ono-0.8.0 scripts/spike-a-local-pvesh.sh
ONO=/path/to/ono-0.8.0 scripts/spike-b-https.sh
# Spike C (identity): two component variants, then the script
cargo build --release --target wasm32-wasip2 -p spike-plugin && cp target/wasm32-wasip2/release/pvespike.wasm target/pvespike-identity.wasm
cargo build --release --target wasm32-wasip2 -p spike-plugin --features no-identity && cp target/wasm32-wasip2/release/pvespike.wasm target/pvespike-no-identity.wasm
ONO=/path/to/ono-0.8.0 scripts/spike-c-identity.sh
```

Each script creates a fresh `/tmp/pvespike.*` work directory, runs `ono` under `env -i` with every XDG directory inside it, generates an ephemeral test PKI and a random canary token, and prints a transcript with the work directory replaced by `$WORK`. Nothing of the operator's own Ono state, keys or environment is read or written.
