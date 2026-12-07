#!/usr/bin/python3
"""F-G11 real-host signing checks (ADR-0018) with EPHEMERAL test keys only.

Usage: run_signing.py <ono-binary> <kuang-sign-binary> <evidence-dir>
Keys are generated per run inside a temporary directory and deleted with it; no key is ever
written to the repository. A test signature is not a publication signature.
"""
import json, shutil, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "support"))
from harness import Lab, PLUGIN, PACKAGE_DIR  # noqa: E402

ONO, SIGN, EVIDENCE = sys.argv[1], sys.argv[2], Path(sys.argv[3])
EVIDENCE.mkdir(parents=True, exist_ok=True)
lab = Lab(ONO)
results = []


def sign(*args):
    p = subprocess.run([SIGN, *map(str, args)], capture_output=True, text=True)
    return p.returncode, lab.sanitize(p.stdout + p.stderr)


def package(name, key):
    d = lab.work / name / "proxmox"
    shutil.copytree(PACKAGE_DIR, d)
    code, out = sign("sign", d, "--key", key)
    return d, code, out


def trust(entries):
    path = lab.home / ".config" / "ono" / "kuang" / "trust.yaml"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("format: kuang-trust/1\nkeys:\n" + "".join(f"  - publisher: io.github.godspeed-you\n    key: {k}\n    trust: {t}\n" for k, t in entries))


def verify(d):
    code, out, err = lab.ono(f"verify plugin path:{d} | to json")
    rows = [json.loads(l) for l in out.splitlines() if l.startswith("[") or l.startswith("{")]
    v = rows[-1][0] if rows and isinstance(rows[-1], list) and rows[-1] else (rows[-1] if rows else {})
    return v, err


def record(cid, title, checks):
    results.append({"case": cid, "gates": ["F-G11"], "tier": "real", "title": title,
                    "status": "PASS" if checks and all(ok for ok, _ in checks) else "FAIL",
                    "checks": [{"ok": ok, "check": what} for ok, what in checks]})


try:
    keys = {}
    for name in ("a", "b"):
        path = lab.work / f"key-{name}"
        code, out = sign("keygen", "--out", path)
        keys[name] = (path, next((w for w in out.split() if w.startswith("ed25519:")), None))
    good, code, out = package("good", keys["a"][0])
    c = [(code == 0, "kuang-sign sign succeeds"), (sign("verify", good)[0] == 0, "kuang-sign verify accepts the package"),
         (keys["a"][1] is not None, "keygen printed an ed25519 public key")]
    digest = sign("digest", good)
    c.append((digest[0] == 0 and len(digest[1].split()[0]) >= 64, "kuang-sign digest gives the catalog digest"))
    v, _ = verify(good)
    c.append((v.get("signature") == "valid" and v.get("trust") == "unknown", f"unenrolled key: signature valid, trust unknown (got {v.get('signature')}/{v.get('trust')})"))
    record("S01", "signed with an ephemeral key; unenrolled publisher is `unknown`, not trusted", c)

    trust([(keys["a"][1], "trusted")])
    v, _ = verify(good)
    # core vocabulary: an operator-enrolled key is `user-trusted`; a path package has no recorded
    # catalog digest, so `integrity` is `unknown` (catalog-digest integrity is exercised only with an
    # https catalog artifact, not in this suite).
    c = [(v.get("signature") == "valid" and v.get("trust") in ("user-trusted", "system-trusted"), f"enrolled key: signature valid, trust user-trusted (got {v.get('signature')}/{v.get('trust')}/{v.get('integrity')})"),
         (not v.get("blocking_failures"), "no blocking failures")]
    code, out, err = lab.ono(f"install plugin path:{good} --confirm | select status | to json")
    c.append((code == 0 and "success" in out, "trusted package installs"))
    rec = lab.ono(f'get plugin | where id == "{PLUGIN}" | select trust integrity | to json')[1]
    c.append(('"trust":"verified"' in rec and '"integrity":"sha256:' in rec, f"installed record: trust verified, content digest recorded ({rec.strip()[:120]})"))
    record("S02", "enrolled key: verified, trusted, installed", c)

    tampered, _, _ = package("tampered", keys["a"][0])
    (tampered / "contributions" / "targets.yaml").write_text((tampered / "contributions" / "targets.yaml").read_text() + "# tampered\n")
    v, _ = verify(tampered)
    lab.ono(f"remove plugin {PLUGIN}")
    code, out, err = lab.ono(f"install plugin path:{tampered} --confirm | select status | to json")
    record("S03", "a file changed after signing is detected and refused", [
        (v.get("integrity") == "invalid" or v.get("signature") == "invalid", f"verify reports integrity/signature invalid (got {v.get('integrity')}/{v.get('signature')})"),
        (bool(v.get("blocking_failures")), "verify lists blocking failures"),
        (code != 0 and "success" not in out, "install refused")])

    other, _, _ = package("other", keys["b"][0])
    v, _ = verify(other)
    record("S04", "signed with a key that is not the enrolled one", [
        (v.get("signature") == "valid" and v.get("trust") != "trusted", f"not trusted (got {v.get('trust')})")])

    trust([(keys["a"][1], "revoked")])
    v, _ = verify(good)
    code, out, err = lab.ono(f"install plugin path:{good} --confirm | select status | to json")
    record("S05", "a revoked key is untrusted and blocks installation", [
        (v.get("trust") == "untrusted", f"trust untrusted (got {v.get('trust')})"),
        (code != 0 and "success" not in out, "install refused")])

    trust([(keys["a"][1], "trusted")])
    lab.ono(f"install plugin path:{good} --confirm")
    code, out, err = lab.ono(f"remove plugin {PLUGIN} | to json")
    after = lab.ono(f'get plugin | where id == "{PLUGIN}" | count | to json')[1]
    record("S06", "remove plugin removes the package", [(code == 0, "remove succeeds"), ("[0]" in after, "package no longer installed")])
finally:
    (EVIDENCE / "signing.json").write_text(json.dumps({"results": results, "transcript": lab.transcript}, indent=1))
    lab.close()
for r in results:
    print(f'{r["case"]:4} {r["status"]:4} {r["title"]}')
    for ok, what in [(c["ok"], c["check"]) for c in r["checks"]]:
        if not ok:
            print("      FAILED:", what)
sys.exit(0 if results and all(r["status"] == "PASS" for r in results) else 1)
