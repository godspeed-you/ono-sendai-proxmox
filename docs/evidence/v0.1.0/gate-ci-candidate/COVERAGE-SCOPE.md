# Scope of this gate run

A PASS of every stage means: all **independently executable** checks passed — unit, fixture,
real-host (local fixture servers, the verified Ono release binary), contract (core's test host),
supply chain, reproducibility, signing with ephemeral keys, and the C-17 probe.

It does **not** mean acceptance. Not covered here, and never counted as PASS by this gate:
- live tier — every check against a Proxmox VE 8.x/9.x lab (F-G10 and the live parts of
  F-G02–F-G06, F-G09, F-G14): BLOCKED until the owner provisions the lab;
- owner and review gates — F-G00 review, F-G12 release review, F-G15 public release (D-04
  publisher signing, D-10 private vulnerability reporting, authorization);
- open core dependencies that keep gates FAIL/BLOCKED regardless of this run: C-12 (F-G02),
  C-15 (F-G08), C-17 (minimum core version, public release).
The acceptance matrix is docs/COVERAGE.md and docs/evidence/v0.1.0/README.md.
