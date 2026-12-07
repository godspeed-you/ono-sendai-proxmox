# Environment for the 2026-12-07 feasibility spikes

Recorded 2026-12-07T17:20:41Z. Disposable spikes, not release evidence.

```text
kernel:        Linux 7.0.0-44-generic x86_64
os:            Ubuntu 24.04.5 LTS
cpu:           4 logical CPUs (Intel(R) Core(TM) i7-6600U CPU @ 2.60GHz)
memory:        19 GiB total
disk free:     653G on /tmp
build jobs:    3 (AGENTS.md limit 4; 4 CPUs on this host)
rustc:         rustc 1.95.0 (59807616e 2026-04-14)
cargo:         cargo 1.95.0 (f2d3ce0bd 2026-03-21)
wasm target:   wasm32-wasip2 (rustup, toolchain 1.95)
C toolchain:   wasi-sdk-34.0 x86_64-linux, user-space download into /tmp (no system change)
               tarball sha256 b761e3a0721dbae9c09a0059e5fdb2bf917d1b4a8a7b430fb3b5aafb0984b2c4 (release publishes no digest; observed value)
ono:           0.8.0 from release asset ono_0.8.0_amd64.deb, extracted, not installed
               deb sha256 97ccda722e78777edf5186c4d1273b0a6d3e9f3eac295f69bb553fe268d5ccab, matches SHA256SUMS of release v0.8.0
               SHA256SUMS.sigstore.json NOT verified (no cosign/sigstore client on this host)
               system /usr/bin/ono is 0.6.2 and was not used or modified
python3:       3.12.3 (mock pvesh and local TLS test server)
openssl:       OpenSSL 3.0.13 (ephemeral test PKI)
core pin:      ono-kuang-sdk / ono-kuang-protocol / ono-value at f31bd7a95e224b3670977c7b2374c21736ff68e9 (tag v0.8.0)
crypto:        rustls 0.23 with ring 0.17.14, rustls 0.23.48
component:     cc63c1e6faefad141830051c9b43c9e0253843d42bde2fc9033de1032bef57a1  2045825 bytes (release build)
pvesh:         not present on this host; every local-pvesh result is a MOCK result
Proxmox VE:    no PVE system was contacted; every https-api result is against a local test server
```
