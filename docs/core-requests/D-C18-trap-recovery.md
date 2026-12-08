# D-C18: Recovery and visibility after a stateless component traps

Ledger: C-18 (new, 2026-12-08). Class for this package: debt (the session survives and an explicit `load plugin` recovers; F-G01 is met).

## Contract

`lifecycle.v1.yaml:413` (`trap`, `restart: automatic-if-stateless`), `:417` (`resource-limit`, same), `:424` ("The supervisor MAY restart stateless plugins automatically"), `:425` ("Restart counts are visible … a package that keeps restarting is a package the operator should be able to see restarting").

## Observed (v0.9.1; real tier R15, contract tier c08)

A stateless package (this one declares no state) whose component exceeds its memory ceiling traps (`runtime.trap`, "…of its 16777216 byte ceiling"). Then, in the same shell session:

- unrelated commands keep working (good);
- the next read of the same package is refused at once with the recorded trap (no automatic restart);
- `get plugin` reports `state: enabled`, `restart_count: 0` — nothing shows that the instance is stopped;
- `load plugin <id>` (or a new session) starts a fresh instance, which answers.

## Consequence

An operator sees a healthy-looking package that refuses every read until reloaded; scripts must know to reload. Not a security issue (fail-closed).

## Proposed

Either restart a stateless instance automatically after `trap`/`resource-limit` (bounded, counted in `restart_count`), or report the stopped instance in `get plugin` (state and last failure) with the reload remedy in the refusal.

## Acceptance criteria (measurable)

1. After a `runtime.trap` of a stateless component, either the next invocation in the same session runs on a new instance and `restart_count` is 1, or `get plugin` shows a stopped/failed state with the failure code and the refusal names `load plugin <id>` as remedy.
2. A component that traps on every start is not restarted more than a documented number of times and ends in a visible state.
3. Stateful packages are never restarted automatically (unchanged).

## Related

None found.
