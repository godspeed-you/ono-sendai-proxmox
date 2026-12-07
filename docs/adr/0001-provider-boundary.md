# ADR-0001: External provider boundary

Date: 2026-12-07
Status: Proposed

Context: PVE already exposes structured REST data. Decision: independent native KUANG/11 package, pure domain layer and actual SDK adapter, no PVE code in core, no CLI wrapper. Alternatives: subprocess wrapper or core integration, rejected because they duplicate semantics and couple releases. Consequence: generic missing ABI must be handled upstream. Verify with real host and no qm/pct/pvesh installed. IDs F01,F02,F13.
