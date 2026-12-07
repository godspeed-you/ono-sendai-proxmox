#!/usr/bin/python3
# DISPOSABLE SPIKE — deterministic stand-in for /usr/bin/pvesh. NOT a real Proxmox system.
# Mode and fixture directory are baked in by scripts/make-mocks.sh. It records what it was
# started with (argv, uid, NoNewPrivs) in its working directory, which the host makes the
# package's private directory.
import json, os, sys, time
MODE = "@MODE@"
FIXTURES = "@FIXTURES@"
status = open("/proc/self/status").read()
nnp = [l.split()[1] for l in status.splitlines() if l.startswith("NoNewPrivs:")]
with open("mock-pvesh.log", "a") as log:
    log.write(json.dumps({"mode": MODE, "argv": sys.argv[1:], "uid": os.getuid(), "euid": os.geteuid(),
                          "no_new_privs": nnp[0] if nnp else None, "env_keys": sorted(os.environ),
                          "cwd": os.getcwd(), "pid": os.getpid()}) + "\n")
if MODE == "hang":
    time.sleep(120)
    sys.exit(0)
if MODE == "flood":
    line = "x" * 1023
    for _ in range(100000):
        print(line)
    sys.exit(0)
if MODE == "fail":
    print("pvesh: please run as root (mock)", file=sys.stderr)
    sys.exit(255)
if MODE == "sudo-probe":
    import subprocess
    r = subprocess.run(["/usr/bin/sudo", "-n", "/usr/bin/true"], capture_output=True, text=True)
    with open("mock-pvesh.log", "a") as log:
        log.write(json.dumps({"sudo_exit": r.returncode, "sudo_stderr": r.stderr.strip()}) + "\n")
    sys.exit(r.returncode or 3)
# normal: emulate `pvesh get <path> --output-format json`
if len(sys.argv) != 5 or sys.argv[1] != "get" or sys.argv[3:] != ["--output-format", "json"]:
    print("unexpected argv", file=sys.stderr); sys.exit(2)
files = {"/cluster/resources": "cluster-resources.json", "/cluster/status": "cluster-status.json",
         "/nodes": "nodes.json", "/storage": "storage.json"}
if sys.argv[2] not in files:
    print("no such path (mock)", file=sys.stderr); sys.exit(2)
sys.stdout.write(json.dumps(json.load(open(os.path.join(FIXTURES, files[sys.argv[2]])))) + "\n")
