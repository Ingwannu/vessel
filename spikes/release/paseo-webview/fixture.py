"""Disposable IPv4 loopback browser fixture for the writer-owned desktop gate."""

import json
from collections import Counter
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Lock, Thread
from urllib.parse import urlsplit


PAGE_A = """<!doctype html>
<meta charset="utf-8"><title>Fixture A</title><h1>Fixture A</h1>
<style>body { font: 20px sans-serif; padding: 16px } p { margin: 12px 0 }</style>
<p><button id="increment">Increment counter</button> <output id="counter">Counter 0</output></p>
<p><button id="cookie">Set fixture cookie</button> <output id="cookie-status"></output></p>
<p><a href="/b">Open Fixture B</a> <a href="/redirect">Try cross-origin redirect</a></p>
<p><button id="asset">Try cross-origin image</button> <output id="asset-status"></output></p>
<p><button id="permission">Request geolocation</button> <output id="permission-status"></output></p>
<p><label>Local file chooser <input id="upload" type="file"></label></p>
<p><button id="popup">Try new window</button></p>
<script>
const byId = id => document.getElementById(id);
let clicks = 0;
byId('increment').onclick = () => byId('counter').textContent = 'Counter ' + (++clicks);
const showCookie = () => {
    const present = document.cookie.split('; ').includes('vessel_fixture=present');
    byId('cookie-status').textContent = present ? 'Fixture cookie present' : 'Fixture cookie absent';
};
showCookie();
byId('cookie').onclick = async () => {
    await fetch('/cookie', {method:'POST'});
    showCookie();
};
byId('asset').onclick = () => {
    const image = new Image();
    image.onload = () => byId('asset-status').textContent = 'Cross-origin image loaded';
    image.onerror = () => byId('asset-status').textContent = 'Cross-origin image blocked';
    image.src = '__SECOND_ORIGIN__/asset.svg';
};
byId('permission').onclick = () => {
    if (!navigator.geolocation) {
        byId('permission-status').textContent = 'Geolocation unavailable';
        return;
    }
    navigator.geolocation.getCurrentPosition(
        () => byId('permission-status').textContent = 'Geolocation granted',
        () => byId('permission-status').textContent = 'Geolocation denied',
        {timeout:5000}
    );
};
byId('popup').onclick = () => window.open('/b');
</script>
"""
PAGE_B = """<!doctype html><meta charset="utf-8"><title>Fixture B</title>
<h1>Fixture B</h1><a href="/">Return to Fixture A</a>
"""
CROSS_ORIGIN_ASSET = """<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16">
<rect width="16" height="16" fill="blue"/></svg>
"""


class Fixture:
    def __init__(self):
        self.counts = Counter()
        self.lock = Lock()
        self.primary = ThreadingHTTPServer(("127.0.0.1", 0), self.handler(False))
        self.secondary = ThreadingHTTPServer(("127.0.0.1", 0), self.handler(True))

    def address(self, secondary):
        server = self.secondary if secondary else self.primary
        return f"http://127.0.0.1:{server.server_port}"

    def handler(self, secondary):
        fixture = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def send_body(self, code, body=b"", content_type="text/html; charset=utf-8", **headers):
                self.send_response(code)
                self.send_header("Content-Type", content_type)
                self.send_header("Cache-Control", "no-store")
                self.send_header("Content-Length", str(len(body)))
                for name, value in headers.items():
                    self.send_header(name, value)
                self.end_headers()
                self.wfile.write(body)

            def do_POST(self):
                if secondary or urlsplit(self.path).path != "/cookie":
                    self.send_body(404)
                    return
                with fixture.lock:
                    fixture.counts["cookie_sets"] += 1
                self.send_body(200, **{"Set-Cookie": "vessel_fixture=present; Path=/; SameSite=Strict"})

            def do_GET(self):
                path = urlsplit(self.path).path
                if secondary:
                    if path == "/asset.svg":
                        with fixture.lock:
                            fixture.counts["other_assets"] += 1
                        self.send_body(200, CROSS_ORIGIN_ASSET.encode(), "image/svg+xml")
                    elif path == "/redirect-target":
                        with fixture.lock:
                            fixture.counts["other_redirects"] += 1
                        self.send_body(200, b"<h1>Unexpected cross-origin navigation</h1>")
                    else:
                        self.send_body(404)
                elif path == "/counts":
                    with fixture.lock:
                        body = json.dumps(dict(fixture.counts), sort_keys=True).encode()
                    self.send_body(200, body, "application/json")
                elif path == "/":
                    with fixture.lock:
                        fixture.counts["page_a"] += 1
                    page = PAGE_A.replace("__SECOND_ORIGIN__", fixture.address(True))
                    self.send_body(200, page.encode())
                elif path == "/b":
                    with fixture.lock:
                        fixture.counts["page_b"] += 1
                    self.send_body(200, PAGE_B.encode())
                elif path == "/redirect":
                    with fixture.lock:
                        fixture.counts["redirect_attempts"] += 1
                    self.send_body(302, Location=fixture.address(True) + "/redirect-target")
                else:
                    self.send_body(404)

        return Handler

    def run(self):
        worker = Thread(target=self.secondary.serve_forever, daemon=True)
        worker.start()
        print(json.dumps({"origin": self.address(False), "secondary": self.address(True)}), flush=True)
        try:
            self.primary.serve_forever()
        finally:
            self.primary.server_close()
            self.secondary.shutdown()
            self.secondary.server_close()


if __name__ == "__main__":
    Fixture().run()
