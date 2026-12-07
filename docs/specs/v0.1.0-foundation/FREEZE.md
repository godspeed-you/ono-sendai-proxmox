# v0.1.0 specification freeze record

| Item | Value |
|---|---|
| Authorized by | Owner, 2026-12-07 ("accepts the final specification readiness review and authorizes the v0.1.0 specification freeze and subsequent production implementation"; not public release, not production infrastructure, not core changes) |
| Reviewed and frozen revision | `4558756de95b20c1e8ac47f0fd75aeaafe4c94d3` (`main`) |
| Frozen documents | `docs/specs/v0.1.0-foundation/SPEC.md` (blob `52e7f82dce40b652fe77b83f389d1e8f53b52020`), `docs/specs/v0.1.0-foundation/ACCEPTANCE.md` (blob `2dfc33c2c4f7fda2fb99d3e8960d91c802f04ca0`) |
| SHA-256 | SPEC.md `dec102eb60cea9896658fc4769bf6d7fa7aa53c046c2d8ddf8fa4659410d956d`; ACCEPTANCE.md `3e85940f42cbedf0a8cb6c4e9073cc34154ac7294a204463105532917d4ca627` (machine-checkable: `sha256sum -c FREEZE.sha256` in this directory) |
| Readiness review accepted | `docs/reviews/2026-12-07-final-specification-readiness.md` (sha256 `6ff7a1392a2010bb8567526ab9146d05cbc0adf6b97f40add2338543ee70888d`) |
| Not frozen | v0.2.0 (blocked on core identity semantics, C-08) |

The frozen files are byte-identical to the reviewed revision. Their status lines still read "not frozen"; this record supersedes those lines — the files are deliberately not edited so that the frozen bytes equal the reviewed bytes. Any change to either file after this point is an amendment that requires explicit owner approval, an ADR, and a new freeze record with new digests. The gate F-G00 verifies `FREEZE.sha256`.
