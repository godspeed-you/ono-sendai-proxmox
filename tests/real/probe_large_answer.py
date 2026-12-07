"""F-G08 measurement: answers near and above the 16 MiB ceiling on the real host (tier `real`).
Usage: probe_large_answer.py <ono> > evidence"""
import json, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "support"))
from harness import Lab, PLUGIN  # noqa: E402

for rows_n in (96000, 110000):
    lab = Lab(sys.argv[1])
    try:
        rows = [{"type": "qemu", "vmid": 100000 + i, "node": "n1", "name": "guest-%06d" % i, "status": "running", "maxmem": 1048576, "mem": 1024, "cpu": 0.01, "maxcpu": 1, "tags": "a;b;c"} for i in range(rows_n)]
        body = json.dumps({"data": rows})
        port = lab.serve({"routes": {"/api2/json/version": {"file": "version-pve9.json"}, "/api2/json/cluster/resources": {"body": body}}})
        lab.write_config('format = "ono-proxmox-instances/1"\n' + lab.instance("lab9", "localhost", port))
        lab.install(); lab.grant_network("localhost", port)
        t = time.monotonic()
        code, out, err = lab.ono(f'load plugin {PLUGIN}; try {{ get pve-vm --instance lab9 | count | to json }} catch e {{ $e | select name message | to json }}; get process | take 1 | count | to json; get plugin | where id == "{PLUGIN}" | select state memory restart_count | to json', timeout=300)
        print(json.dumps({"rows": rows_n, "body_mib": round(len(body) / 1048576, 2), "seconds_incl_ono_startup": round(time.monotonic() - t, 2), "exit": code,
                          "stdout": [l for l in out.splitlines() if l.startswith("[")], "stderr_first_line": err.strip().splitlines()[:1]}))
    finally:
        lab.close()
