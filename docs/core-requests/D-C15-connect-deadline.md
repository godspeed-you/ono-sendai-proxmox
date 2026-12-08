# D-C15: `network.connect` takes a caller deadline, held to the call deadline

Ledger: C-15. Class for this package: public-release blocker (owner decision D-12, 2026-12-08: the frozen F10 "TCP connect ≤ 5 s" stays; F-G08 is FAIL until core offers an enforceable deadline).

## Contract

- `protocol.v1.yaml:836-846`: `network.connect` params are `host`, `port`, `protocol` only; its errors (`:845`) do not include `runtime.timeout` (compare `network.request`, `:856`).
- `protocol.v1.yaml:1329` quota `call_deadline`: "Cancellation deadline for one host call. Exceeding it is `runtime.timeout`." Default `call_deadline_ms: 5000` (`crates/ono-kuang-supervisor/src/negotiate.rs:46`) — not applied to `network.connect`.
- Precedent for a caller-supplied deadline: `streams.next.deadline` (`protocol.v1.yaml:251`, ADR-1412, #327).

## Observed limitation (source, v0.9.1)

- Resolution: fixed 10 s (`crates/ono-kuang-supervisor/src/host.rs:134-142`, new in v0.9.1).
- Connection: fixed 10 s per address (`crates/ono-cli/src/kuang_services.rs:1002-1010`), addresses tried one after another (`crates/ono-kuang-supervisor/src/supervisor.rs:5826-5910`); the host call is awaited inline (`supervisor.rs:3022`).
- Core ADR-1485:91 states the bound outside the contract: "A connection may take the resolver's time (bounded at 10 s) plus up to 10 s per address tried." The worst case therefore grew from 10 s (v0.8.0) to 10 s + 10 s × addresses (v0.9.1).
- The component is blocked for that time; it cannot enforce a shorter budget itself.

## Consequence for a provider package

A provider with a specified connect budget (here: 5 s, SPEC F10) cannot meet it against a black-holed or slow-resolving endpoint; only the outer invocation deadline bounds the call.

## Proposed capability (generic)

An optional `deadline: duration` on `network.connect` covering resolution and every address attempt; held to `call_deadline_ms` (as ADR-1412 holds `streams.next`); a documented default when absent (in the contract or `limits.yaml`); expiry answers `runtime.timeout` with metadata `phase` (`resolve` | `connect`) and the address tried. Because older hosts read params leniently (`supervisor.rs:5776-5790`) and would ignore an unknown `deadline`, the change needs a host API minor version, so a package can require it through `kuang_api`.

## Acceptance criteria (measurable)

1. A test-host resolver returning one never-completing address: with `deadline` 2 s the call fails with `runtime.timeout` in ≤ 2.25 s, 10 of 10 runs.
2. A resolver that never answers: with `deadline` 1 s, failure in ≤ 1.25 s with `phase: resolve`.
3. Three black-holed addresses with `deadline` 3 s: failure in ≤ 3.25 s in total, not per address.
4. A `deadline` above `call_deadline_ms` is held to it; the effective value is in the error metadata.
5. Malformed deadlines (negative, non-duration, `1e300`) are clamped or refused without a panic.
6. Cancelling the invocation aborts a pending connect within 1 s.
7. The behaviour without `deadline` is stated normatively.
8. The audit record of a timed-out connect carries the host, the attempted address and `runtime.timeout`.
9. The core conformance suite covers the native and the component tier.
10. `HOST_API` minor is raised and the SDK exposes the parameter.

## Related

#327 (closed; ADR-1412, deadline of `streams.next`) — the shape to follow, not a duplicate.
