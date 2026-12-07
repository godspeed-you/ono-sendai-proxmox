# ADR-0002: Identity and visibility

Date: 2026-12-07
Status: Proposed
Refined by: ADR-0011 (observation identity tier, stale-reference refusal, core deviation C-08) and ADR-0012 (assurance and coverage as typed fields).

Context: VMIDs and infrastructure names can be reused; ACLs filter inventory. Decision: scoped locator + explicit assurance/continuity, no unproved incarnation or silent rebind; visible inventory is not global coverage. Alternatives: VMID alone, generated UUID from mutable fields, HTTP 200 as complete, rejected. Consequence: some refresh/navigation requires reselection; generic host support may block spatial release. Verify deletion/recreate, migration, denied/gap and scope collisions. IDs F05,F07,S04,S05.
