"""Phase A check O-12 (SPEC Appendix C): identity-less schemas with on-disk contributions are
answerable through `get <target>`, and their records are values, not places."""
import json, sys
sys.path.insert(0, str(__import__("pathlib").Path(__file__).resolve().parents[1] / "support"))
from harness import Lab, PLUGIN

ono = sys.argv[1]
lab = Lab(ono)
try:
    port = lab.serve({"routes": {"/api2/json/version": {"file": "version-pve9.json"}, "/api2/json/cluster/resources": {"file": "cluster-resources-pve9.json"}}})
    lab.write_config('format = "ono-proxmox-instances/1"\n' + lab.instance("lab9", "localhost", port))
    results = {}
    results["install"] = lab.install()[1].strip()
    results["plugin"] = lab.ono(f'load plugin {PLUGIN}; get plugin | where id == "{PLUGIN}" | select execution_tier state | to json')[1].strip().splitlines()[-1]
    results["permission_after_install"] = lab.ono("get permission proxmox | select id state scope | to json")[1].strip()
    results["help_get_lists_targets"] = [t for t in ["pve-cluster", "pve-node", "pve-vm", "pve-container", "pve-storage"] if t in lab.ono("help get")[1]]
    results["get_without_grant"] = lab.ono("get pve-vm --instance lab9 | to json")[2].strip().splitlines()[:1]
    lab.grant_network("localhost", port)
    code, out, err = lab.ono("get pve-vm --instance lab9 | select vmid name locator identity_assurance | to json")
    results["get_pve_vm"] = {"exit": code, "stdout": out.strip()[:400], "stderr": err.strip()[:300]}
    code, out, err = lab.ono("get pve-vm --instance lab9 | take 1 | enter")
    results["enter"] = {"exit": code, "stderr": err.strip()[:300]}
    print(json.dumps(results, indent=1))
finally:
    lab.close()
