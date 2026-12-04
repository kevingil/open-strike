#!/usr/bin/env python3
"""Serve web/dist and the repo assets directory, and log bytes sent."""

import mimetypes
import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlparse

REPO = Path(__file__).resolve().parents[1]
DIST = REPO / "web" / "dist"
ASSETS = REPO / "assets"
LOG = Path(os.environ.get("OPEN_STRIKE_WEB_LOG", "/tmp/open-strike-web-bytes.log"))

mimetypes.add_type("application/wasm", ".wasm")
mimetypes.add_type("application/javascript", ".js")
mimetypes.add_type("model/gltf-binary", ".glb")
mimetypes.add_type("text/plain", ".ron")


def file_for(url_path: str) -> Path | None:
    rel = unquote(urlparse(url_path).path).lstrip("/")
    if rel == "" or rel.endswith("/"):
        rel = f"{rel}index.html"
    parts = Path(rel).parts
    if ".." in parts:
        return None
    if rel == "assets" or rel.startswith("assets/"):
        return ASSETS / rel.removeprefix("assets/").lstrip("/")
    return DIST / rel


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_GET(self):
        path = file_for(self.path)
        if path is None or not path.is_file():
            body = b"not found"
            self.send_response(404)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Content-Type", "text/plain")
            self.end_headers()
            self.wfile.write(body)
            self._record(0)
            return
        data = path.read_bytes()
        kind = mimetypes.guess_type(path.name)[0] or "application/octet-stream"
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Content-Type", kind)
        self.send_header("Cache-Control", "no-cache")
        self.end_headers()
        self.wfile.write(data)
        self._record(len(data))

    def _record(self, size: int):
        with LOG.open("a") as log:
            log.write(f"{size}\t{self.path.split('?', 1)[0]}\n")

    def log_message(self, fmt, *args):
        return


def main():
    if LOG.exists():
        LOG.unlink()
    port = int(os.environ.get("PORT", "8080"))
    server = ThreadingHTTPServer(("0.0.0.0", port), Handler)
    print(f"serving {DIST} and {ASSETS} on 0.0.0.0:{port}", flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
