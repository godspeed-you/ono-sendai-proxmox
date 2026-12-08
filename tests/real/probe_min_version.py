"""C-17 probe: can this package keep itself off an older, affected Ono release?

Usage: probe_min_version.py <ono-new> <ono-old> > evidence

Uses only documented surfaces (manifest `compatibility`, `install plugin`, `get pve-*`) and
records what each host does with them. Never contacts Proxmox; local fixture server only.
"""
import json, shutil, subprocess, sys, tempfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "support"))
from harness import Lab, PACKAGE_DIR, PLUGIN  # noqa: E402

NEW, OLD = sys.argv[1], sys.argv[2]
SCENARIO = {"routes": {"/api2/json/version": {"file": "version-pve9.json"},
                       "/api2/json/cluster/resources": {"file": "cluster-resources-pve9.json"}}}
COMPAT_LINE = '  kuang_api: ">=11.3 <12"\n'


def variant(edit):
    """A copy of the built package whose manifest `edit` rewrote (unsigned path install)."""
    root = Path(tempfile.mkdtemp(prefix="ono-proxmox-variant."))
    shutil.copytree(PACKAGE_DIR, root / "proxmox")
    manifest = root / "proxmox" / "manifest.yaml"
    text = manifest.read_text()
    assert COMPAT_LINE in text
    manifest.write_text(edit(text))
    return root


def last(text):
    lines = [l for l in text.strip().splitlines() if l.strip()]
    return lines[-1][:300] if lines else ""


def first(text):
    lines = [l for l in text.strip().splitlines() if l.strip()]
    return lines[0][:300] if lines else ""


def run(lab, script):
    code, out, err = lab.ono(script, timeout=180)
    return {"exit": code, "stdout": lab.sanitize(last(out)), "stderr": lab.sanitize(first(err))}


def read_case(lab, ono):
    lab.ono_bin = ono
    return run(lab, f"load plugin {PLUGIN}; get pve-vm --instance lab9 | count | to json")


def lab_with_server(ono):
    lab = Lab(ono)
    port = lab.serve(SCENARIO)
    lab.write_config('format = "ono-proxmox-instances/1"\n' + lab.instance("lab9", "localhost", port))
    return lab, port


results = {"hosts": {label: subprocess.run([ono, "--version"], capture_output=True, text=True).stdout.strip()
                     for label, ono in (("new", NEW), ("old", OLD))}}

# 1. The released package on the old host: installs and answers?
lab, port = lab_with_server(OLD)
try:
    results["old_host_install"] = run(lab, f"install plugin path:{PACKAGE_DIR} --confirm | select status | to json")
    lab.grant_network("localhost", port)
    results["old_host_read"] = read_case(lab, OLD)
finally:
    lab.close()

# 2. Downgrade: installed and granted on the new host, then the old binary on the same state.
lab, port = lab_with_server(NEW)
try:
    results["downgrade_install_on_new"] = run(lab, f"install plugin path:{PACKAGE_DIR} --confirm | select status | to json")
    lab.grant_network("localhost", port)
    results["downgrade_read_on_new"] = read_case(lab, NEW)
    results["downgrade_read_on_old"] = read_case(lab, OLD)
    results["downgrade_plugin_on_old"] = run(lab, f"get plugin | where id == \"{PLUGIN}\" | select state version | to json")
    # The documented remedy an operator of the old host would run.
    results["downgrade_reinstall_on_old"] = run(lab, f"install plugin path:{PACKAGE_DIR} --confirm | select status | to json")
    results["downgrade_read_on_old_after_reinstall"] = read_case(lab, OLD)
finally:
    lab.close()

# 3. Manifest variants: what the documented `compatibility` fields can and cannot express.
variants = {
    # A field no contract defines: closed section, so every host refuses (not a mechanism).
    "unknown_field": lambda t: t.replace(COMPAT_LINE, COMPAT_LINE + '  minimum_host_release: "0.9.1"\n'),
    # `ono_language` is documented as checked at install (lifecycle `compatibility` check).
    "ono_language_99": lambda t: t.replace('  ono_language: ">=0.2"\n', '  ono_language: ">=99"\n'),
    # A host API minor neither host serves: what a core minor bump would make possible.
    "kuang_api_11_4": lambda t: t.replace(COMPAT_LINE, '  kuang_api: ">=11.4 <12"\n'),
}
for name, edit in variants.items():
    root = variant(edit)
    try:
        for label, ono in (("new", NEW), ("old", OLD)):
            lab = Lab(ono)
            try:
                result = run(lab, f"install plugin path:{root / 'proxmox'} --confirm | select status | to json")
                result["stderr"] = result["stderr"].replace(str(root), "$VARIANT")
                results[f"variant_{name}_{label}"] = result
            finally:
                lab.close()
    finally:
        shutil.rmtree(root, ignore_errors=True)

# The behaviour recorded for C-17 on 2026-12-08 (docs/evidence/v0.1.0/min-version/). The probe
# exits non-zero when a host behaves differently, so a core change is noticed and C-17 re-assessed.
expected = {
    "old_host_install": lambda r: r["exit"] == 0,                       # gap: older host installs
    "old_host_read": lambda r: r["stdout"] == "[4]",                    # gap: and answers
    "downgrade_read_on_old": lambda r: r["stdout"] == "[4]",            # gap: downgrade keeps working
    "variant_unknown_field_new": lambda r: r["exit"] != 0,              # closed section: refused
    "variant_unknown_field_old": lambda r: r["exit"] != 0,
    "variant_ono_language_99_new": lambda r: r["exit"] == 0,            # not checked (contract says it is)
    "variant_ono_language_99_old": lambda r: r["exit"] == 0,
    "variant_kuang_api_11_4_new": lambda r: "package.incompatible" in r["stderr"],
    "variant_kuang_api_11_4_old": lambda r: "package.incompatible" in r["stderr"],
}
changed = [key for key, holds in expected.items() if not holds(results[key])]
results["c17_minimum_version_enforceable"] = False if not changed else None
results["changed_since_recorded"] = changed
print(json.dumps(results, indent=1))
sys.exit(1 if changed else 0)
