# ADR-0009: T2 WASM component, no automatic T1 fallback (Q-03)

Date: 2026-12-07
Status: Accepted

## Context

PSG-004 makes T2 `wasm-component` the default for third-party code and asks for a rationale for T1. The bootstrap ADR-0001 assumed a native package. A component holds no descriptors, files, network or environment of its own and reaches the host only through the broker (`wasm.rs`), so broker scopes are the component's only paths. Both spikes ran as T2 on ono 0.8.0 (A01).

## Decision

- The package is a single `wasm-component` (T2). Both feasible transports (`network.connect` + plugin TLS; `process.exec`) were validated independently at T2.
- **No automatic fallback to T1**: no second native artifact, no runtime switch. Moving to T1 would need a new ADR with a measured reason (e.g. a crypto or performance requirement WASM cannot meet) and the PSG-042 operator disclosure.
- Children started through `process.exec` are **not** inside the WASM sandbox: they run native-confined with the user's authority (DEPENDENCIES C-10). The T2 claim covers the component only.

## Consequences

Memory is bounded by the runtime (`memory_max`); CPU is preempted but not capped (confinement table: `not_provided`). The platform matrix is the host's (`linux-amd64`, `linux-arm64`), but each platform is claimed only when tested. Crypto runs in WASM (ADR-0008).

## Verification

F-G01 checks `execution_tier: wasm`; F-G11 checks no native artifact is shipped. IDs F01, F13.
