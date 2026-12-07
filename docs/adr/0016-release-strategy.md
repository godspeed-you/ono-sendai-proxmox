# ADR-0016: Release strategy — https-api first (recommendation)

Date: 2026-12-07
Status: **Accepted** by the owner on 2026-12-07 (D-11): strategy B. v0.1.0 ships exclusively the `https-api` backend; T2 WASM is mandatory; no native T1 fallback; `local-pvesh` and `remote-pvesh` remain in the architecture, deferred until their core capabilities exist; no implicit backend fallback ever.

## Options

A. local-pvesh first · B. https-api first · C. both in v0.1.0 · D. defer until mandatory core capabilities exist.

## Evidence

- **local-pvesh is infeasible on core v0.8.0 without breaking the owner's constraints:** `pvesh` requires EUID 0 (P-01); Ono must not run as root; `process.exec` children carry `NoNewPrivs` so sudo/setuid cannot elevate (A11); no core privilege mediation (C-02). Even if privileged, it is root@pam with no RBAC (P-02), argv is unscoped by the broker (C-01), a cancelled `pvesh` keeps running (A09b), and foreign-node paths open root SSH (P-03).
- **https-api is feasible on core v0.8.0 at T2** (Spike B): TLS with CA and hostname verification, GET-only and route allowlist, scoped token file, deadlines, size ceilings, no secret leakage (B02–B19). Its upstream boundary is Proxmox RBAC with a dedicated audit token. Remaining limits are DEGRADED, not BLOCKING (C-04 token in memory, C-05/C-06 plugin-side TLS and method enforcement, C-07 explicit ports needed).
- **remote-pvesh** has no plugin-reachable remote execution context (C-03).
- The local use case is covered by `https-api` pointed at `https://localhost:8006` on a PVE node, without root.

## Recommendation

**B — https-api first** for v0.1.0 and v0.2.0. `local-pvesh` and `remote-pvesh` remain designed (shared domain, conditional requirements) and are re-evaluated when C-01/C-02 (local) or C-03 (remote) are delivered. C is rejected: it would ship a backend whose mandatory gates cannot pass. D is not necessary: https-api's gaps have documented safe behaviour.

This is not chosen because https-api is easier: local-pvesh is simpler to code (no TLS) and was rejected for its privilege and enforcement properties.

## Decision (owner, 2026-12-07)

Strategy B accepted. The v0.1.0 specification drops the conditional local-pvesh requirements from the release scope and keeps them as deferred requirements (DR-L01…DR-L04 in the v0.1.0 SPEC appendix) with their rationale. The backend abstraction stays (ADR-0006), but no unused backend is implemented.

## Verification

F-G13 (backend selection) with `https-api` as the only supported value; an instance naming `local-pvesh` or `remote-pvesh` is refused at validation.
