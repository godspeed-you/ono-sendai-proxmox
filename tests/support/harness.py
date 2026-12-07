"""Real-host test harness (TESTING tier 4): the real `ono` binary, the built package, isolated
HOME per lab, synthetic credentials and local fixture servers. Never contacts Proxmox.

Every lab runs `ono` under a cleared environment with all XDG directories inside a fresh
temporary directory, so the operator's own Ono state, keys and environment are never read or
written. Transcripts replace the work directory with `$WORK` and redact the host name.
"""
import json, os, secrets, shutil, socket, subprocess, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKAGE_DIR = ROOT / "dist" / "proxmox"
FIXTURES = ROOT / "fixtures" / "api"
SUPPORT = ROOT / "tests" / "support"
PLUGIN = "io.github.godspeed-you.proxmox"


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Lab:
    def __init__(self, ono, names=("localhost",)):
        self.ono_bin = ono
        self.work = Path(tempfile.mkdtemp(prefix="ono-proxmox-real."))
        self.home = self.work / "home"
        self.cfg = self.home / ".config" / "ono-proxmox"
        (self.cfg / "credentials").mkdir(parents=True)
        (self.cfg / "ca").mkdir(parents=True)
        self.pki = self.work / "pki"
        subprocess.run([str(SUPPORT / "gen_test_pki.sh"), str(self.pki), *names], check=True)
        self.canary = "CANARY-" + secrets.token_hex(8)
        self.token = f"ono-ro@pve!test={self.canary}"
        self.servers = []
        self.log = self.work / "server.log"
        self.transcript = []
        self.hostname = socket.gethostname()

    # --- files -----------------------------------------------------------------------------
    def write_config(self, text):
        (self.cfg / "instances.toml").write_text(text)

    def instance(self, iid, host, port, alias=None, token=None, ca="ca.pem"):
        (self.cfg / "credentials" / f"{iid}.token").write_text((token if token is not None else self.token) + "\n")
        os.chmod(self.cfg / "credentials" / f"{iid}.token", 0o600)
        shutil.copy(self.pki / ca, self.cfg / "ca" / f"{iid}.pem")
        return f'[[instance]]\nid = "{iid}"\nalias = "{alias or iid}"\nbackend = "https-api"\nendpoint = "https://{host}:{port}"\n'

    # --- servers ---------------------------------------------------------------------------
    def serve(self, scenario, mode="tls", cert="localhost", bind="127.0.0.1"):
        port = free_port()
        path = self.work / f"scenario-{port}.json"
        path.write_text(json.dumps(scenario))
        args = ["python3", str(SUPPORT / "pve_fixture_server.py"), "--port", str(port), "--bind", bind, "--mode", mode,
                "--fixtures", str(FIXTURES), "--scenario", str(path), "--log", str(self.log), "--expect-token", self.token]
        if mode == "tls":
            args += ["--cert", str(self.pki / f"{cert}.pem"), "--key", str(self.pki / f"{cert}.key")]
        proc = subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        proc.stdout.readline()
        self.servers.append(proc)
        return port

    def requests(self, port=None):
        if not self.log.exists():
            return []
        rows = [json.loads(line) for line in self.log.read_text().splitlines()]
        return [r for r in rows if port is None or r.get("port") == port]

    # --- ono -------------------------------------------------------------------------------
    def env(self):
        return {"HOME": str(self.home), "XDG_CONFIG_HOME": str(self.home / ".config"), "XDG_STATE_HOME": str(self.home / "state"),
                "XDG_CACHE_HOME": str(self.home / "cache"), "XDG_DATA_HOME": str(self.home / "data"),
                "ONO_PLUGIN_PATH": str(self.home / "plugins"), "ONO_KUANG_SYSTEM_TRUST": str(self.work / "no-system-trust.yaml"), "PATH": f"{Path(self.ono_bin).parent}:/usr/bin:/bin", "LANG": "C.UTF-8"}

    def ono(self, script, timeout=120, label=None):
        started = time.monotonic()
        p = subprocess.run([self.ono_bin, "-c", script], env=self.env(), capture_output=True, text=True, timeout=timeout)
        elapsed = time.monotonic() - started
        self.transcript.append({"label": label, "script": self.sanitize(script), "exit": p.returncode,
                                "stdout": self.sanitize(p.stdout), "stderr": self.sanitize(p.stderr), "seconds": round(elapsed, 3)})
        return p.returncode, p.stdout, p.stderr

    def json_out(self, script, label=None):
        code, out, err = self.ono(script + " | to json", label=label)
        lines = [l for l in out.splitlines() if l.startswith("[") or l.startswith("{")]
        return code, (json.loads(lines[-1]) if lines else None), err

    def install(self):
        return self.ono(f"install plugin path:{PACKAGE_DIR} --confirm | select status | to json", label="install")

    def grant_network(self, host, port):
        return self.ono(f"grant capability network.connect --plugin {PLUGIN} --scope hosts={host} --scope ports={port} --duration always | select capability scope | to json", label=f"grant {host}:{port}")

    def sanitize(self, text):
        text = text.replace(str(self.work), "$WORK")
        if self.hostname:
            text = text.replace(self.hostname, "<host>")
        return text

    def leaked(self):
        """Files under the lab HOME (state, audit, history, cache) or transcripts containing the canary."""
        hits = []
        for path in self.home.rglob("*"):
            if path.is_file() and "credentials" not in path.parts:
                try:
                    if self.canary in path.read_text(errors="ignore"):
                        hits.append(self.sanitize(str(path)))
                except OSError:
                    pass
        if any(self.canary in json.dumps(t) for t in self.transcript):
            hits.append("transcript")
        if self.log.exists() and self.canary in self.log.read_text():
            hits.append("server log")
        return hits

    def close(self):
        for proc in self.servers:
            proc.kill()
            proc.wait()
        shutil.rmtree(self.work, ignore_errors=True)
