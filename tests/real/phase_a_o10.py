"""Phase A check O-10 (SPEC Appendix C, ADR-0022, DEPENDENCIES C-12): can exact network grants
for two instance endpoints coexist, so that both instances are usable in one session?"""
import json, sys
sys.path.insert(0, str(__import__("pathlib").Path(__file__).resolve().parents[1] / "support"))
from harness import Lab, PLUGIN

ono = sys.argv[1]
lab = Lab(ono, names=("localhost", "127.0.0.1"))
scenario = {"routes": {"/api2/json/version": {"file": "version-pve9.json"}, "/api2/json/cluster/resources": {"file": "cluster-resources-pve9.json"}}}
out = {}
try:
    p8 = lab.serve(scenario, cert="localhost")
    p9 = lab.serve(scenario, cert="127.0.0.1")
    lab.write_config('format = "ono-proxmox-instances/1"\n' + lab.instance("lab8", "localhost", p8) + lab.instance("lab9", "127.0.0.1", p9))
    lab.install()
    both = "get pve-vm --instance lab8 | count | to json; get pve-vm --instance lab9 | count | to json"

    # (a) two explicit `grant capability` decisions, one per endpoint
    lab.grant_network("localhost", p8)
    lab.grant_network("127.0.0.1", p9)
    code, o, e = lab.ono(both)
    out["a_two_grant_capability"] = {"exit": code, "stdout": o.split(), "stderr": e.strip().splitlines()[:2],
                                     "grants": lab.ono(f'get capability --plugin {PLUGIN} | where capability == "network.connect" | select scope | to json')[1].strip()[:400]}

    # (b) `set permission` for the JIT permission, with both values in one decision
    code, o, e = lab.ono(f"set permission proxmox pve-api --decision allow --scope hosts=localhost --scope hosts=127.0.0.1 --scope ports={p8} --scope ports={p9} | to json")
    out["b_set_permission"] = {"exit": code, "stdout": o.strip()[:300], "stderr": e.strip().splitlines()[:2]}
    code, o, e = lab.ono(both)
    out["b_after"] = {"exit": code, "stdout": o.split(), "stderr": e.strip().splitlines()[:2]}
    print(json.dumps(out, indent=1))
finally:
    lab.close()
