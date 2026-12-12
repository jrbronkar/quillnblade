"""Small TCP relay for the existing client-simulated valley."""
import argparse
import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import mimetypes
import math
import os
from pathlib import Path
import re
import signal
import shutil
import socketserver
from collections import deque
from contextlib import ExitStack
from datetime import datetime, timezone
import threading
import time
from urllib.parse import unquote, urlsplit
import urllib.request

VERSION = 1
MAX_FRAME = 8192


def replace_json(path, value):
    tmp = path.with_suffix(".tmp")
    with tmp.open("w") as stream:
        json.dump(value, stream, allow_nan=False)
        stream.flush()
        os.fsync(stream.fileno())
    tmp.replace(path)


class Relay(socketserver.ThreadingTCPServer):
    allow_reuse_address = True

    def __init__(self, address, state, config, commit, deployment=None):
        self.state = state
        self.config = config
        self.build = self.commit = commit
        self.deployment = deployment
        self.capacity = threading.BoundedSemaphore(32)
        self.next_feedback = 0
        self.lock = threading.Lock()
        self.errors = deque(maxlen=5)
        self.players = {}
        self.last_seen = {}
        self.last_feedback = {}
        self.player_walls = {}
        self.player_sigils = {}
        self.fire_bursts = deque(maxlen=64)
        self.cooldown = 30
        if state.exists():
            saved = json.loads(state.read_text())
            if saved["version"] != VERSION:
                raise ValueError("unsupported saved state version")
            self.players = saved["players"]
        super().__init__(address, Handler)

    def process_request(self, request, client_address):
        if not self.capacity.acquire(blocking=False):
            self.shutdown_request(request)
            return
        try:
            super().process_request(request, client_address)
        except BaseException:
            self.capacity.release()
            raise

    def process_request_thread(self, request, client_address):
        try:
            super().process_request_thread(request, client_address)
        finally:
            self.capacity.release()

    def service_actions(self):
        if self.deployment and self.deployment.exists():
            try:
                self.commit = json.loads(self.deployment.read_text())["current"]
            except (ValueError, KeyError, OSError):
                pass
        try:
            settings = json.loads(self.config.read_text())
            cooldown = settings["feedback_cooldown_seconds"]
            if type(cooldown) is not int or not 1 <= cooldown <= 3600:
                raise ValueError("invalid cooldown")
            self.cooldown = cooldown
            self.config_error = None
        except FileNotFoundError:
            pass
        except (ValueError, KeyError, TypeError, OSError):
            if not getattr(self, "config_error", None):
                with self.lock:
                    self.errors.append("Invalid live config; retained previous settings")
                self.config_error = True

    def request_player(self, message):
        token, name = message["session"], message["name"]
        if not re.fullmatch(r"[0-9a-f]{32}", token) or not re.fullmatch(r"[\w .-]{1,40}", name):
            raise ValueError("invalid player identity")
        return token, name

    def exchange(self, message):
        if not isinstance(message, dict) or message.get("version") != VERSION:
            raise ValueError("incompatible game protocol")
        if message["kind"] == "health":
            return {"build": self.build, "commit": self.commit}
        token, name = self.request_player(message)
        now = time.monotonic()
        with self.lock:
            player = self.players.get(token)
            if message["kind"] == "join":
                return {"player": player, "commit": self.commit}
            if message["kind"] == "update":
                pos, yaw, scope = message["position"], message["yaw"], message["active_scope"]
                if (not isinstance(pos, list) or len(pos) != 3
                        or any(type(v) not in (float, int) or not math.isfinite(v)
                               or abs(v) > 100000 for v in [*pos, yaw])
                        or scope not in ("Quill", "Blade")):
                    raise ValueError("invalid player state")
                if player is None and len(self.players) >= 256:
                    raise ValueError("player storage is full")
                player = {"id": player["id"] if player else len(self.players) + 1,
                          "position": pos, "yaw": yaw, "active_scope": scope, "name": name}
                self.players[token] = player
                self.last_seen[token] = now
                if "walls" in message:
                    self.player_walls[token] = sanitize_walls(message["walls"])
                if "sigils" in message:
                    self.player_sigils[token] = sanitize_sigils(message["sigils"])
                if "bursts" in message:
                    seen_ids = {b["id"] for _, _, b in self.fire_bursts}
                    for burst in sanitize_bursts(message["bursts"]):
                        if burst["id"] not in seen_ids:
                            self.fire_bursts.append((now, token, burst))
                            seen_ids.add(burst["id"])
                while self.fire_bursts and now - self.fire_bursts[0][0] > 2.0:
                    self.fire_bursts.popleft()
                active_keys = [key for key in self.players
                               if key != token and now - self.last_seen.get(key, -float("inf")) < 3]
                peers = [self.players[key] for key in active_keys]
                peer_walls = [w for key in active_keys for w in self.player_walls.get(key, ())]
                peer_sigils = [s for key in active_keys for s in self.player_sigils.get(key, ())]
                peer_bursts = [b for _, owner, b in self.fire_bursts if owner != token]
                return {
                    "peers": peers,
                    "walls": peer_walls,
                    "sigils": peer_sigils,
                    "bursts": peer_bursts,
                    "commit": self.commit,
                }
            if message["kind"] != "feedback" or player is None:
                raise ValueError("join the game before submitting feedback")
            body = message["text"]
            if not isinstance(body, str) or not 1 <= len(body.strip()) <= 3000:
                raise ValueError("enter 1–3000 characters")
            if now - self.last_feedback.get(token, -float("inf")) < self.cooldown:
                raise ValueError("please wait before submitting again")
            if now < self.next_feedback:
                raise ValueError("another report was just submitted; try again shortly")
            self.next_feedback = now + 2
            self.last_feedback[token] = now
            client_commit = message.get("client_commit", "")
            if not isinstance(client_commit, str) or not re.fullmatch(r"[0-9a-f]{40}|local", client_commit):
                client_commit = "unknown"
            context = {"player": player, "server_commit": self.commit,
                       "client_commit": client_commit,
                       "timestamp": datetime.now(timezone.utc).isoformat(),
                       "world": "default valley", "recent_server_errors": list(self.errors)}
        try:
            return {"issue": create_issue(body.strip(), context)}
        except (ValueError, OSError, KeyError):
            with self.lock:
                self.errors.append("GitHub issue submission failed")
            raise ValueError("GitHub issue submission failed") from None


def _valid_num(v, bound=100000):
    return type(v) in (float, int) and math.isfinite(v) and abs(v) <= bound


def _valid_pair(pair):
    return isinstance(pair, list) and len(pair) == 2 and all(_valid_num(v) for v in pair)


def sanitize_walls(raw):
    if not isinstance(raw, list):
        return []
    out = []
    for item in raw[:4]:
        if not isinstance(item, dict):
            continue
        wid = item.get("id")
        if (type(wid) is int and wid >= 0
                and _valid_pair(item.get("start"))
                and _valid_pair(item.get("end"))
                and _valid_pair(item.get("center"))
                and _valid_num(item.get("length"), 30)
                and _valid_num(item.get("yaw"), 100)):
            out.append({
                "id": wid,
                "start": item["start"],
                "end": item["end"],
                "center": item["center"],
                "length": item["length"],
                "yaw": item["yaw"],
            })
    return out


def sanitize_sigils(raw):
    if not isinstance(raw, list):
        return []
    out = []
    for item in raw[:4]:
        if not isinstance(item, dict):
            continue
        sid = item.get("id")
        if (type(sid) is int and sid >= 0
                and _valid_pair(item.get("center"))
                and _valid_num(item.get("radius"), 20)):
            out.append({"id": sid, "center": item["center"], "radius": item["radius"]})
    return out


def sanitize_bursts(raw):
    if not isinstance(raw, list):
        return []
    out = []
    for item in raw[:8]:
        if not isinstance(item, dict):
            continue
        bid = item.get("id")
        if (type(bid) is int and bid >= 0
                and _valid_pair(item.get("pos"))
                and _valid_num(item.get("radius"), 20)
                and isinstance(item.get("detonation"), bool)):
            out.append({
                "id": bid,
                "pos": item["pos"],
                "radius": item["radius"],
                "detonation": item["detonation"],
            })
    return out


def create_issue(body, context):
    repo = os.environ.get("QNB_GITHUB_REPO", "")
    token_path = os.environ.get("QNB_ISSUE_TOKEN_FILE")
    if not re.fullmatch(r"[\w.-]+/[\w.-]+", repo) or not token_path:
        raise ValueError("feedback is disabled")
    token = Path(token_path).read_text().strip()
    # Markdown indentation keeps feedback literal, including mentions and HTML.
    report = "\n".join("    " + line for line in body.splitlines())
    diagnostics = json.dumps(context, indent=2)
    payload = {"title": "In-game feedback", "body":
               f"## Player report (untrusted)\n\n{report}\n\n"
               f"## Server context\n\n```json\n{diagnostics}\n```"}
    request = urllib.request.Request(
        f"https://api.github.com/repos/{repo}/issues", json.dumps(payload).encode(),
        {"Authorization": f"Bearer {token}", "Accept": "application/vnd.github+json",
         "Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=5) as response:
        return json.load(response)["number"]


class Handler(socketserver.StreamRequestHandler):
    def handle(self):
        self.connection.settimeout(2)
        try:
            frame = self.rfile.readline(MAX_FRAME + 1)
            if not frame.endswith(b"\n") or len(frame) > MAX_FRAME:
                return
            response = self.server.exchange(json.loads(frame))
        except (ValueError, TypeError, KeyError, OverflowError) as error:
            response = {"error": str(error) if type(error) is ValueError else "invalid request"}
        except OSError:
            return
        try:
            self.wfile.write(json.dumps(response, allow_nan=False).encode() + b"\n")
        except OSError:
            pass


class BrowserServer(ThreadingHTTPServer):
    # Drain bounded requests before the relay snapshots shared player state.
    daemon_threads = False

    def __init__(self, port, relay, web, assets):
        self.relay = relay
        self.web = web
        self.assets = assets
        super().__init__(("127.0.0.1", port), BrowserHandler)


class BrowserHandler(BaseHTTPRequestHandler):
    def handle(self):
        try:
            super().handle()
        except ConnectionError:
            # Browsers can cancel a download when leaving the page.
            pass

    def setup(self):
        super().setup()
        self.connection.settimeout(3)

    def log_message(self, *_):
        pass

    def headers_for(self, status, content_type, size, compressed=False):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(size))
        if content_type == "application/wasm":
            self.send_header("Vary", "Accept-Encoding")
        if compressed:
            self.send_header("Content-Encoding", "gzip")
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers()

    def respond(self, status, content_type, body):
        self.headers_for(status, content_type, len(body))
        self.wfile.write(body)

    def do_POST(self):
        if self.path != "/game":
            self.send_error(404)
            return
        if (self.headers.get("Sec-Fetch-Site", "same-origin") != "same-origin"
                or self.headers.get_content_type() != "application/json"):
            self.send_error(403)
            return
        try:
            length = int(self.headers.get("Content-Length", "0"))
            if not 0 < length <= MAX_FRAME:
                self.send_error(413)
                return
            reply = self.server.relay.exchange(json.loads(self.rfile.read(length)))
        except (ValueError, TypeError, KeyError, OverflowError) as error:
            reply = {"error": str(error) if type(error) is ValueError else "invalid request"}
        except OSError:
            return
        self.respond(200, "application/json", json.dumps(reply, allow_nan=False).encode())

    def do_GET(self):
        path = unquote(urlsplit(self.path).path)
        root = self.server.web
        deployment = self.server.relay.deployment
        commit = None
        if deployment and path == "/":
            commit = self.server.relay.commit
            if re.fullmatch(r"[0-9a-f]{40}", commit):
                root = deployment.parent / "releases" / commit / "web"
        elif deployment and path.startswith("/build/"):
            match = re.fullmatch(r"/build/([0-9a-f]{40})/(.+)", path)
            if not match:
                self.send_error(404)
                return
            root = deployment.parent / "releases" / match[1] / "web"
            path = match[2]
        if path.startswith("/assets/"):
            root = self.server.assets or (root / "assets" if root else None)
            path = path.removeprefix("/assets/")
        if not root:
            self.send_error(404)
            return
        root = root.resolve()
        file = (root / (path.lstrip("/") or "index.html")).resolve()
        if root not in file.parents or not file.is_file():
            self.send_error(404)
            return
        if commit and path == "/":
            html = file.read_bytes().replace(
                b"./quillnblade.js", f"/build/{commit}/quillnblade.js".encode())
            self.respond(200, "text/html; charset=utf-8", html)
            return
        kind = "application/wasm" if file.suffix == ".wasm" else mimetypes.guess_type(file)[0]
        gzip_file = file.with_suffix(file.suffix + ".gz")
        encodings = [item.strip() for item in self.headers.get("Accept-Encoding", "").split(",")]
        compressed = file.suffix == ".wasm" and "gzip" in encodings and gzip_file.is_file()
        if compressed:
            file = gzip_file
        with file.open("rb") as content:
            self.headers_for(200, kind or "application/octet-stream", file.stat().st_size,
                             compressed)
            shutil.copyfileobj(content, self.wfile)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bind", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=4777)
    parser.add_argument("--state", type=Path, required=True)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--deployment", type=Path)
    parser.add_argument("--web-port", type=int)
    parser.add_argument("--web", type=Path)
    parser.add_argument("--assets", type=Path)
    args = parser.parse_args()
    stop = threading.Event()
    with Relay((args.bind, args.port), args.state, args.config, args.commit, args.deployment) as relay:
        def shutdown(_signum, _frame):
            stop.set()

        signal.signal(signal.SIGTERM, shutdown)
        signal.signal(signal.SIGINT, shutdown)
        relay.timeout = 0.1
        relay.service_actions()
        with ExitStack() as cleanup:
            if args.web_port is not None:
                browser = cleanup.enter_context(BrowserServer(args.web_port, relay, args.web, args.assets))
                worker = threading.Thread(target=browser.serve_forever, kwargs={"poll_interval": 0.05})
                worker.start()
                cleanup.callback(worker.join)
                cleanup.callback(browser.shutdown)
                print(f"Browser listening on {browser.server_address}", flush=True)
            print(f"Listening on {relay.server_address}; commit {args.commit}", flush=True)
            next_refresh = time.monotonic() + 1
            while not stop.is_set():
                relay.handle_request()
                if time.monotonic() >= next_refresh:
                    relay.service_actions()
                    next_refresh = time.monotonic() + 1
        # Drain requests before snapshotting to prevent writes after the snapshot.
        relay.server_close()
        replace_json(args.state, {"version": VERSION, "players": relay.players})


if __name__ == "__main__":
    main()
