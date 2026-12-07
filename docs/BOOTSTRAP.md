# Repository bootstrap checklist

- Import this archive at repository root; preserve pre-existing `.git`, owner README/license and any unrelated files. Review diffs before commit.
- Review proposed naming, platform/version targets, budgets and signing. The license is established: Apache-2.0 ([ADR-0005](adr/0005-apache-2-0-license.md)). Resolve owner decisions in STATE. Adopt ADRs or record alternatives.
- Commit design as a distinct change; create milestones v0.1.0 and v0.2.0 if desired, with issues mapped to F/S requirement IDs (not already created).
- Give agent `docs/prompts/IMPLEMENT-v0.1.0.md` and access to a pinned core checkout plus isolated PVE lab when available. No live credentials in prompt or repo. Agent performs Phase A and records exact contracts before freeze.
- Freeze each release separately. Do not use archive checksum as a replacement for spec freeze after reconciliation. Use `sha256sum` on SPEC and ACCEPTANCE and commit the reviewed digest manifest; gate verifies it.
- After v0.1 handover, authorize v0.2 separately. After v0.2, conduct roadmap and guidelines review.

## Status (2026-12-07)

Archive imported at repository root on `main`; `LICENSE` and history preserved; README and `.gitignore` reconciled. Review, upstream verification and open questions: [bootstrap reconciliation](reviews/2026-12-07-bootstrap-reconciliation.md). Milestones and issues were not created (no tracker authorization). Spec freeze, Phase A and implementation have not started.
