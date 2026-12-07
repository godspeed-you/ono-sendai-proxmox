#!/usr/bin/python3
"""Deterministic local stand-in for the PVE REST API (TESTING tier 2/4). NOT Proxmox.

Serves synthetic fixtures over TLS (or plaintext / a silent socket for negative cases) as
described by a scenario file, and logs one JSON line per request: method, path, whether an
Authorization header was present and whether it equals the expected synthetic token. The
header value itself is never logged.

Scenario JSON: {"routes": {"/api2/json/version": RESPONSE, ...}, "default": RESPONSE}
RESPONSE: {"status": 200, "file": "version-pve9.json"} | {"status": 302, "location": "..."}
        | {"status": 429, "retry_after": 1} | {"sequence": [RESPONSE, ...]} | {"body": "..."}
        | {"status": 200, "big": 20000000} | {"status": 200, "chunked": true, "file": ...}
"""
import argparse, json, os, socket, ssl, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ap = argparse.ArgumentParser()
ap.add_argument("--port", type=int, required=True)
ap.add_argument("--bind", default="127.0.0.1")
ap.add_argument("--mode", default="tls", choices=["tls", "plain", "silent"])
ap.add_argument("--cert"); ap.add_argument("--key")
ap.add_argument("--fixtures", required=True)
ap.add_argument("--scenario", required=True)
ap.add_argument("--log", required=True)
ap.add_argument("--expect-token", required=True)
a = ap.parse_args()
scenario = json.load(open(a.scenario))
counters = {}
lock = threading.Lock()

def log(entry):
    with lock, open(a.log, "a") as f:
        f.write(json.dumps(entry) + "\n")

def pick(path):
    response = scenario.get("routes", {}).get(path, scenario.get("default", {"status": 404}))
    if "sequence" in response:
        with lock:
            n = counters.get(path, 0); counters[path] = n + 1
        seq = response["sequence"]
        response = seq[min(n, len(seq) - 1)]
    return response

class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *args): pass
    def handle_any(self):
        auth = self.headers.get("Authorization")
        log({"port": a.port, "method": self.command, "path": self.path, "auth_present": auth is not None,
             "auth_matches": auth == "PVEAPIToken=" + a.expect_token, "t": round(time.time(), 3)})
        r = pick(self.path)
        status = r.get("status", 200)
        if "big" in r:
            body = b'{"data":[' + b'{"type":"pool","pool":"x"},' * (r["big"] // 27) + b'{"type":"pool","pool":"y"}]}'
        elif "file" in r:
            body = open(os.path.join(a.fixtures, r["file"]), "rb").read()
        else:
            body = r.get("body", '{"data":null}').encode()
        self.send_response(status)
        if "location" in r: self.send_header("Location", r["location"])
        if "retry_after" in r: self.send_header("Retry-After", str(r["retry_after"]))
        self.send_header("Content-Type", "application/json;charset=UTF-8")
        self.send_header("Connection", "close")
        if r.get("chunked"):
            self.send_header("Transfer-Encoding", "chunked"); self.end_headers()
            for i in range(0, len(body), 7):
                part = body[i:i + 7]
                self.wfile.write(b"%x\r\n%s\r\n" % (len(part), part))
            self.wfile.write(b"0\r\n\r\n")
        else:
            self.send_header("Content-Length", str(len(body))); self.end_headers(); self.wfile.write(body)
        self.close_connection = True
    do_GET = do_POST = do_PUT = do_DELETE = do_HEAD = handle_any

if a.mode == "silent":
    s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind((a.bind, a.port)); s.listen(16); print("ready", flush=True)
    held = []
    while True:
        c, _ = s.accept(); held.append(c); log({"port": a.port, "accepted_silently": True})
srv = ThreadingHTTPServer((a.bind, a.port), Handler)
if a.mode == "tls":
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); ctx.load_cert_chain(a.cert, a.key)
    srv.socket = ctx.wrap_socket(srv.socket, server_side=True)
print("ready", flush=True)
srv.serve_forever()
