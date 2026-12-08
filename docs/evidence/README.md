# Evidence

No release evidence runs yet. `feasibility/2026-12-07/` holds disposable spike evidence for the architecture reconciliation; it is not acceptance evidence for any gate. Use a release subdirectory, index with candidate SHA and immutable upstream pins, gate ID, command, timestamp, environment, exit code, result and sanitized artifact reference. Preserve failure history. Never include API tokens, raw config, private keys or production inventory. Link candidate and separate evidence commit. NOT RUN is not PASS.

## Sanitization record

Committed evidence must not contain personal paths, local user names, host names or credentials. A scan of every file on `main` and `implementation-v010` on 2026-12-08 found one such item, which was sanitized:

| File | Change | First committed |
|---|---|---|
| `feasibility/2026-12-07/cargo-audit.txt` line 2 | local home directory path → `~` | `944be0e` |

The sanitization is a normal forward commit; Git history was **not** rewritten and nothing was force-pushed. **The original text remains accessible in the Git history** (commit `944be0e` and every later commit before the sanitization), in any clone or fork made before it, and on GitHub. No credential, token, key or host name was ever affected. Gate runs sanitize their own evidence and fail when a home path or host name remains (`scripts/gate.sh`, stage `evidence-sanitized`, on `implementation-v010`).
