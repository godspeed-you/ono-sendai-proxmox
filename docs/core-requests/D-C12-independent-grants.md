# D-C12: Several independent, exactly scoped grants of one capability for one package

Ledger: C-12. Class for this package: integration and public-release blocker (owner decision D-13, 2026-12-08: the multi-instance requirement stays; sequential re-authorization is a documented limitation, not a replacement).

## Contract

- `capabilities.v1.yaml:872` (`always`): "Persistent, and only for the exact scope granted … A later request for a broader scope is a new grant, not a match."
- `capabilities.v1.yaml:931` (precedence 3): "An existing grant or lease whose scope covers the request exactly."; `:937`: "A scoped grant covers a request only if the request's scope is a subset of the grant's."; `:942`: every grant is revocable.
- `permissions.v1.yaml:246-247`: a JIT `session` answer is "a session grant scoped to the exact value in use, **added** to the live policy"; `always` is "the same grant with duration `always`, written to `policy.yaml`".
- Core ADR-1483:92-94 (v0.9.1) records the current behaviour as a consequence: "Each new answer for a capability replaces the earlier answer's grant of the same permission and capability (the one-grant-per-capability store …): a package reaching two cluster endpoints asks again when it alternates between them." ADR-0857 §1: `--scope` replaces values; "There is no additive form".

## Observed limitation

Reproduced on v0.8.0 and v0.9.1 (`docs/evidence/v0.1.0/phase-a/` and `phase-a-release-baseline/`, files `o10-explicit-grants.txt`, `o10-jit-consent.txt`; script `tests/real/phase_a_o10.py`, `phase_a_o10_jit.py <ono> run a`):

1. Two `grant capability network.connect --plugin P --scope hosts=<h> --scope ports=<p> --duration always` for two endpoints: only the last grant remains; the first endpoint is refused with `capability.scope_violation`.
2. Two interactive `always` answers for two endpoints in one session: after the session only the last grant is stored; non-interactively the first endpoint is `permission.required`.

Root cause (source, v0.9.1): `crates/ono-cli/src/kuang_permissions.rs:960-969` revokes every standing grant of the same permission and capability before minting the new one; the stored policy holds one decision per (package, capability) — `crates/ono-cli/src/kuang_host.rs:252-255` (`BTreeMap<capability-id, StoredDecision>`) and `:503-519` (`insert(capability.id(), …)`). The evaluator itself would accept several grants (`crates/ono-kuang-supervisor/src/policy.rs:375-405` tries each). The comma form `--scope hosts=a,b --scope ports=p,q` exists, but scope keys are checked independently (`policy.rs:424-469`), so it grants the cross product (a:q, b:p), not two endpoints.

## Consequence for a provider package

A package that reads several configured endpoints (here: several Proxmox VE clusters) cannot hold an exact grant for each. Every alternation re-prompts, and unattended runs fail for all but the last endpoint. The only workarounds widen the grant (cross product, or unscoped), which the package's least-privilege model forbids.

## Proposed capability (generic)

- The stored policy holds a list of grants per (package, capability), each with its own id; `get capability` lists them.
- A JIT answer or explicit decision for a `runtime-derived` permission **adds** a grant for the exact value instead of replacing the previous one (ADR-0857's replacement can stay for declared, non-runtime-derived scopes).
- `revoke capability` addresses one grant by id; revoking the permission revokes all of them.
- Optionally a tuple scope (e.g. `endpoints: [host:port]`) so one grant can name pairs without a cross product.
- A bounded number of grants per (package, capability), refused with a named error when exceeded.

## Acceptance criteria (measurable)

1. After `grant capability network.connect --plugin P --scope hosts=A --scope ports=1 --duration always` and the same for `B`/`2`, a new process shows two standing grants with distinct ids; connections to A:1 and B:2 both succeed non-interactively; A:2 and B:1 are refused with `capability.scope_violation`.
2. In a terminal session, `always` answers for A:1 then B:2 leave both grants in `policy.yaml` and both decision records; a non-interactive script then reaches both without a prompt.
3. Two `session` answers coexist for the rest of the session and are absent in the next.
4. Revoking one grant id leaves the other usable in the same and the next session; the audit trail shows one `capability.revoke` naming that id.
5. Granting an identical scope twice is idempotent (still one grant), and audited.
6. A `policy.yaml` written by v0.9.1 is read unchanged; a user deny still outranks every grant; an expired lease does not hide a standing grant.
7. Every `network.connect` audit record names the id of the grant that allowed it.
8. Exceeding the per-family bound is refused with a named error and no partial write.

## Related

#128 (closed; ADR-0857 replacement of declared scope values), #323 (closed; ADR-1411 exact consent values). Neither covers several independent grants.
