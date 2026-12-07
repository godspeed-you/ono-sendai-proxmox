# Development contract

## Authority and scope

Read `docs/STATE.md`, `docs/ARCHITECTURE.md`, the active release SPEC and ACCEPTANCE, `docs/RESOURCE_MODEL.md`, `SECURITY.md`, `docs/TESTING.md`, and upstream contracts before editing. Normative MUST/SHOULD/MAY apply as usual; a SHOULD deviation needs rationale and evidence. Core is authoritative for language/runtime/policy; the active release spec is authoritative for plugin scope. Master design sets cross-release invariants; roadmap after v0.2.0 is non-normative. An inconsistency is a blocker, not permission to choose the convenient rule. Never silently change frozen specifications or acceptance criteria.

## Before implementation

- Inspect git status, branches, remote, current issues/milestones and existing files. Preserve unrelated work. Record exact upstream core revision, SDK/package/runtime versions, relevant guidelines and reference-plugin revision in `docs/COMPATIBILITY.md` and `docs/STATE.md`.
- Read upstream AGENTS, external provider contract, cloud-native vision, the KUANG/11 plugin guidelines (`docs/plugins/` in core at the commit pinned in `docs/COMPATIBILITY.md`), the KUANG/11 contracts (`docs/contracts/kuang/`), SDK, actual host dispatch and reference plugin packaging/tests. Record applicable requirements and gaps in coverage. Verify manifest, flags, schema naming, relation/place ABI, credentials and broker behavior against code. No invented ABI.
- Work on `implementation-v010` or `implementation-v020` for the appropriate release unless maintainer directs otherwise. Do not work on both at once. Freeze spec and acceptance checksums in an evidence commit before code. Amend only with owner approval, record ADR and new digest.
- Track work against requirement IDs. Deduplicate GitHub issues; create/update issues when authorized, link commits and evidence, close only verified resolved issues. Report lack of tracker access rather than inventing actions. Do not merge main, tag or publish without authorization.

## Implementation discipline

Rust; pin toolchain and dependencies based on upstream compatibility. The repository is Apache-2.0 (ADR-0005): every crate declares `license = "Apache-2.0"` and dependencies must be license-compatible. Keep pure domain mapping separate from host adapter and HTTP transport. Prefer existing SDK types and policy facilities. Do not import provider logic into core or introduce a second shell, independent daemon, CLI subprocess, hidden telemetry, or raw arbitrary API command. No production endpoints, credentials, or live writes. Never commit secrets, real API recordings, private keys or build artifacts. Do not bypass an absent broker capability; report a minimal generic core issue with reproduction ([DEPENDENCIES](docs/DEPENDENCIES.md)). Transport backends sit behind the shared domain (ADR-0006): implement only the backends the owner selected (STATE D-11), never a fallback between them, never an exposed backend language. `spikes/` holds disposable prototypes: production code never depends on or is built from it. Label every security claim with the layer that enforces it (ADR-0010); a mock is never evidence of real or privileged execution.

## Execution and resource constraints

Record disk, RAM, CPU and test environment at start and before heavy jobs. Respect explicit owner limits; if absent keep a conservative 20 GiB free disk floor and use at most half available RAM and at most 4 parallel build jobs, reducing when pressured. These are local safety defaults, not inherited Ono release budgets. Do not delete unrelated files. No provisioning outside designated lab; do not run nested PVE without explicit lab assignment. Offline fixtures always run; mandatory live gates stay blocked if lab unavailable. Use bounded processes/timeouts; terminate owned children on exit.

## Completion

Run format, lint (warnings denied for owned code), tests, contract host, real host, dependency audit/license checks, package verification and live acceptance per release. Collect actual commands, exit codes, revision, versions, timestamps, measured limits and sanitized logs in evidence. Never turn SKIP/BLOCKED into PASS. Update STATE, COVERAGE, ADRs, release notes, user reference and issue status; commit logical units. Final report distinguishes candidate commit, evidence commit, unresolved defects and owner decisions. Do not claim release readiness without all mandatory gates.
