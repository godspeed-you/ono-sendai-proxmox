#!/usr/bin/python3
# DISPOSABLE SPIKE — deterministic local HTTPS endpoint that imitates the shape of the PVE REST
# API for four GET paths. NOT Proxmox. Synthetic data and synthetic credentials only.
# Logs one JSON line per request: method, path, whether an Authorization header was present and
# whether it matched the expected synthetic token — never the header value itself.
import argparse, json, os, socket, ssl, sys, time, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ap = argparse.ArgumentParser()
ap.add_argument("--port", type=int, required=True)
ap.add_argument("--mode", default="normal", choices=["normal", "unauthorized", "redirect", "big", "hang", "plain"])
ap.add_argument("--cert"); ap.add_argument("--key")
ap.add_argument("--fixtures", required=True); ap.add_argument("--log", required=True)
ap.add_argument("--expect-token", required=True)
a = ap.parse_args()
FILES = {"/api2/json/cluster/resources": "cluster-resources.json", "/api2/json/cluster/status": "cluster-status.json",
         "/api2/json/nodes": "nodes.json", "/api2/json/storage": "storage.json"}

def log(entry):
    with open(a.log, "a") as f:
        f.write(json.dumps(entry) + "\n")

class H(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *args): pass
    def handle_any(self):
        auth = self.headers.get("Authorization")
        log({"port": a.port, "mode": a.mode, "method": self.command, "path": self.path,
             "auth_present": auth is not None, "auth_matches": auth == "PVEAPIToken=" + a.expect_token})
        if a.mode == "unauthorized":
            return self.reply(401, b'{"data":null}')
        if a.mode == "redirect":
            self.send_response(302); self.send_header("Location", "https://elsewhere.invalid/api2/json/nodes")
            self.send_header("Content-Length", "0"); self.end_headers(); return
        if self.command != "GET":
            return self.reply(501, b'{"data":null}')
        if a.mode == "big":
            return self.reply(200, b'{"data":[' + b'{"node":"x"},' * 200000 + b'{"node":"y"}]}')
        name = FILES.get(self.path)
        if name is None:
            return self.reply(404, b'{"data":null}')
        data = json.load(open(os.path.join(a.fixtures, name)))
        self.reply(200, json.dumps({"data": data}).encode())
    def reply(self, code, body):
        self.send_response(code); self.send_header("Content-Type", "application/json;charset=UTF-8")
        self.send_header("Content-Length", str(len(body))); self.end_headers(); self.wfile.write(body)
    do_GET = do_POST = do_PUT = do_DELETE = handle_any

if a.mode == "hang":
    s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind(("127.0.0.1", a.port)); s.listen(8)
    print("ready", flush=True)
    while True:
        c, _ = s.accept(); log({"port": a.port, "mode": "hang", "accepted": True})
        threading.Thread(target=lambda c=c: (time.sleep(60), c.close()), daemon=True).start()
srv = ThreadingHTTPServer(("127.0.0.1", a.port), H)
if a.mode != "plain":
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); ctx.load_cert_chain(a.cert, a.key)
    srv.socket = ctx.wrap_socket(srv.socket, server_side=True)
print("ready", flush=True)
srv.serve_forever()
