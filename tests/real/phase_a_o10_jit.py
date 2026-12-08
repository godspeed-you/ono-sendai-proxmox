"""O-10 continued: interactive JIT consent in a pseudo-terminal. Does consenting `always` for
the first endpoint and then for the second leave both endpoints usable?"""
import json, os, pty, select, sys, time
sys.path.insert(0, str(__import__("pathlib").Path(__file__).resolve().parents[1] / "support"))
from harness import Lab, PLUGIN

def session(lab, steps, wait=6.0):
    pid, fd = pty.fork()
    if pid == 0:
        os.chdir(lab.work)
        os.execve(lab.ono_bin, [lab.ono_bin], {**lab.env(), "TERM": "dumb", "COLUMNS": "200", "LINES": "50"})
    out = b""
    def pump(seconds):
        nonlocal out
        end = time.time() + seconds
        while time.time() < end:
            r, _, _ = select.select([fd], [], [], 0.2)
            if r:
                try:
                    out += os.read(fd, 65536)
                except OSError:
                    return
    pump(2.0)
    for text, seconds in steps:
        os.write(fd, text.encode())
        pump(seconds)
    os.write(fd, b"exit\r"); pump(1.0)
    try:
        os.kill(pid, 9)
    except ProcessLookupError:
        pass
    return lab.sanitize(out.decode(errors="replace"))

ono = sys.argv[1]
lab = Lab(ono, names=("localhost", "127.0.0.1"))
scenario = {"routes": {"/api2/json/version": {"file": "version-pve9.json"}, "/api2/json/cluster/resources": {"file": "cluster-resources-pve9.json"}}}
try:
    p8 = lab.serve(scenario, cert="localhost"); p9 = lab.serve(scenario, cert="127.0.0.1")
    lab.write_config('format = "ono-proxmox-instances/1"\n' + lab.instance("lab8", "localhost", p8) + lab.instance("lab9", "127.0.0.1", p9))
    lab.install()
    mode = sys.argv[2] if len(sys.argv) > 2 else "probe"
    if mode == "probe":
        print(session(lab, [("get pve-vm --instance lab8 | count\r", 5.0)])[-2500:])
    else:
        # v0.8.0 reads the consent answer as a key, v0.9.1 as a line: send the line end too
        # (on v0.8.0 the extra CR is an empty command line).
        answer = sys.argv[3] + "\r"
        transcript = session(lab, [("get pve-vm --instance lab8 | count\r", 4.0), (answer, 4.0), ("get pve-vm --instance lab9 | count\r", 4.0), (answer, 4.0)])
        print(transcript[-4000:])
        print("=== grants after the interactive session")
        print(lab.ono(f'get capability --plugin {PLUGIN} | where capability == "network.connect" | select scope duration | to json')[1])
        code, o, e = lab.ono("get pve-vm --instance lab8 | count | to json; get pve-vm --instance lab9 | count | to json")
        print("=== non-interactive afterwards:", code, o.split(), e.strip().splitlines()[:1])
finally:
    lab.close()
