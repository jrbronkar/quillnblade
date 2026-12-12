"""Loopback integration coverage for deploy, feedback and two active sessions."""
import gzip
import json
from pathlib import Path
import shutil
import socket
import tempfile
import threading
import time
from types import SimpleNamespace
import unittest
from urllib.error import HTTPError
from urllib.request import Request, urlopen
from unittest.mock import patch

import host
from live_server import BrowserServer, Relay

HERE = Path(__file__).resolve().parent
FIRST, SECOND, THIRD, FAILED = (digit * 40 for digit in "abcd")


def request(port, kind, index=1, **fields):
    with socket.create_connection(("127.0.0.1", port), timeout=0.5) as sock:
        sock.settimeout(0.5)
        data = {"kind": kind, "version": 1, "session": str(index) * 32,
                "name": f"Player {index}", **fields}
        sock.sendall(json.dumps(data).encode() + b"\n")
        with sock.makefile("rb") as response:
            return json.loads(response.readline())


def update(port, index):
    return request(port, "update", index, position=[index * 10, 2, 3], yaw=1.2,
                   active_scope="Blade" if index == 1 else "Quill")


class LiveTest(unittest.TestCase):
    def test_feedback(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            token = root / "token"
            token.write_text("local-test-token")
            response = unittest.mock.MagicMock()
            response.__enter__.return_value.read.return_value = b'{"number": 17}'
            with Relay(("127.0.0.1", 0), root / "players", root / "config", FIRST) as relay:
                worker = threading.Thread(target=relay.serve_forever)
                worker.start()
                try:
                    port = relay.server_address[1]
                    update(port, 1)
                    update(port, 2)
                    with patch.dict("os.environ", {"QNB_GITHUB_REPO": "test/game",
                                                    "QNB_ISSUE_TOKEN_FILE": str(token)}):
                        with patch("urllib.request.urlopen", return_value=response) as send:
                            result = request(port, "feedback", text="First line\n@mention <tag>",
                                             client_commit=SECOND)
                            self.assertEqual(result, {"issue": 17})
                            payload = json.loads(send.call_args.args[0].data)["body"]
                            for expected in ("    @mention <tag>", "Player 1", "10",
                                             FIRST, SECOND, "recent_server_errors", "timestamp"):
                                self.assertIn(expected, payload)
                            self.assertIn("error", request(port, "feedback", text="Repeat"))
                            self.assertEqual(send.call_count, 1)
                finally:
                    relay.shutdown()
                    worker.join()

    def test_browser_shares_the_native_session(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "index.html").write_text("browser lobby")
            (root / "client.wasm").write_bytes(b"wasm")
            (root / "client.wasm.gz").write_bytes(gzip.compress(b"wasm"))
            with Relay(("127.0.0.1", 0), root / "players", root / "config", FIRST) as relay:
                with BrowserServer(0, relay, root, root) as browser:
                    native = threading.Thread(target=relay.serve_forever)
                    http = threading.Thread(target=browser.serve_forever)
                    native.start()
                    http.start()
                    url = f"http://127.0.0.1:{browser.server_port}"
                    try:
                        port = relay.server_address[1]
                        update(port, 1)
                        with urlopen(url, timeout=1) as response:
                            self.assertEqual(response.read(), b"browser lobby")
                        with urlopen(url + "/client.wasm", timeout=1) as response:
                            self.assertEqual(response.headers["Content-Type"], "application/wasm")
                        bundle_request = Request(url + "/client.wasm", headers={"Accept-Encoding": "gzip"})
                        with urlopen(bundle_request, timeout=1) as response:
                            self.assertEqual(response.headers["Content-Encoding"], "gzip")
                            self.assertEqual(gzip.decompress(response.read()), b"wasm")
                        with self.assertRaises(HTTPError) as error:
                            urlopen(url + "/../../etc/passwd", timeout=1)
                        self.assertEqual(error.exception.code, 404)
                        payload = json.dumps({"kind": "update", "version": 1, "session": "2" * 32,
                                              "name": "Web player", "position": [20, 2, 3],
                                              "yaw": 1.2, "active_scope": "Quill"}).encode()
                        browser_request = Request(url + "/game", payload,
                                                  {"Content-Type": "application/json"})
                        with urlopen(browser_request, timeout=1) as response:
                            self.assertEqual(json.load(response)["peers"][0]["name"], "Player 1")
                        self.assertEqual(update(port, 1)["peers"][0]["name"], "Web player")
                        browser_request.add_header("Sec-Fetch-Site", "cross-site")
                        with self.assertRaises(HTTPError) as error:
                            urlopen(browser_request, timeout=1)
                        self.assertEqual(error.exception.code, 403)
                    finally:
                        browser.shutdown()
                        relay.shutdown()
                        http.join()
                        native.join()

    def test_browser_files_stay_versioned_during_a_deploy(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            deployment = root / "deployment.json"
            for commit in (FIRST, SECOND):
                web = root / "releases" / commit / "web"
                web.mkdir(parents=True)
                (web / "index.html").write_text('<script>import("./quillnblade.js")</script>')
                (web / "quillnblade.js").write_text(commit)
                assets = web / "assets" / "characters"
                assets.mkdir(parents=True)
                (assets / "traveler.glb").write_text(commit)
            deployment.write_text(json.dumps({"current": FIRST}))
            with Relay(("127.0.0.1", 0), root / "players", root / "config", FIRST,
                       deployment) as relay:
                with BrowserServer(0, relay, None, None) as browser:
                    worker = threading.Thread(target=browser.serve_forever)
                    worker.start()
                    url = f"http://127.0.0.1:{browser.server_port}"
                    try:
                        with urlopen(url, timeout=1) as response:
                            self.assertIn(f"/build/{FIRST}/quillnblade.js".encode(), response.read())
                        deployment.write_text(json.dumps({"current": SECOND}))
                        relay.service_actions()
                        with urlopen(url, timeout=1) as response:
                            self.assertIn(f"/build/{SECOND}/quillnblade.js".encode(), response.read())
                        with urlopen(f"{url}/build/{FIRST}/quillnblade.js", timeout=1) as response:
                            self.assertEqual(response.read(), FIRST.encode())
                        for commit in (FIRST, SECOND, FIRST):
                            with urlopen(f"{url}/build/{commit}/assets/characters/traveler.glb",
                                         timeout=1) as response:
                                self.assertEqual(response.read(), commit.encode())
                    finally:
                        browser.shutdown()
                        worker.join()

    def test_unreviewed_commit_never_reaches_install(self):
        with tempfile.TemporaryDirectory() as directory:
            instance = host.Host(SimpleNamespace(root=Path(directory), repo="test/game"))
            instance.current = FIRST
            comparison = {"status": "ahead", "total_commits": 2,
                          "commits": [{"sha": SECOND}, {"sha": THIRD}]}
            with patch("host.github", side_effect=[{"commit": {"sha": THIRD}}, comparison]) as gh:
                with patch("host.reviewed", side_effect=[True, False]), patch("host.install") as install:
                    with self.assertRaisesRegex(ValueError, "approved squash PR"):
                        instance.update()
                    install.assert_not_called()
                self.assertEqual(gh.call_args_list[0].args, ("test/game", "branches/master"))

    def test_host_tracks_master_branch(self):
        with patch("host.github", return_value=[{"number": 7, "base": {"ref": "main"},
                                                 "merge_commit_sha": SECOND}]):
            self.assertFalse(host.reviewed("test/game", SECOND))
        with patch("host.github", side_effect=[
            [{"number": 8, "base": {"ref": "master"}, "merge_commit_sha": SECOND}],
            {"merged_at": "2026-01-01T00:00:00Z", "merge_commit_sha": SECOND,
             "user": {"login": "alice"}, "head": {"sha": FIRST}},
            [[{"state": "APPROVED", "commit_id": FIRST, "author_association": "OWNER",
               "user": {"login": "bob"}}]],
        ]):
            self.assertTrue(host.reviewed("test/game", SECOND))
        with tempfile.TemporaryDirectory() as directory:
            with patch("host.command", return_value="[]") as run:
                self.assertIsNone(host.install("test/game", Path(directory), SECOND))
            argv = run.call_args.args
            self.assertEqual(argv[argv.index("--branch") + 1], "master")

    def test_updates_restart_rollback_and_failed_build(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with socket.socket() as reserve:
                reserve.bind(("127.0.0.1", 0))
                port = reserve.getsockname()[1]
            instance = host.Host(SimpleNamespace(root=root, port=port, bind="127.0.0.1",
                                                 repo="test/game", web_port=None))
            for commit in (FIRST, SECOND, THIRD):
                bundle = instance.bundle(commit)
                (bundle / "assets").mkdir(parents=True)
                (bundle / "assets" / "example.txt").write_text(commit)
                (bundle / "config.json").write_text('{"feedback_cooldown_seconds": 1}')
                shutil.copyfile(HERE / "live_server.py", bundle / "live_server.py")
            with (instance.bundle(THIRD) / "live_server.py").open("a") as changed:
                changed.write("\n# Force server code restart.\n")
            stop, ready = threading.Event(), threading.Event()
            traffic = []

            def poll():
                while not stop.is_set():
                    try:
                        update(port, 1)
                        reply = update(port, 2)
                        if reply["peers"][0]["position"] == [10, 2, 3]:
                            traffic.append(time.monotonic())
                            ready.set()
                    except (OSError, KeyError, IndexError, ValueError):
                        pass
                    stop.wait(0.01)

            worker = threading.Thread(target=poll)
            try:
                instance.activate(FIRST)
                update(port, 1)
                update(port, 2)
                before = request(port, "join")["player"]
                other = request(port, "join", 2)["player"]
                worker.start()
                self.assertTrue(ready.wait(2))
                pid = instance.server.pid
                instance.activate(SECOND)
                self.assertEqual(instance.server.pid, pid)
                self.assertEqual((root / "assets/example.txt").read_text(), SECOND)
                with patch("host.github", side_effect=[{"commit": {"sha": FAILED}},
                           {"status": "ahead", "total_commits": 1, "commits": [{"sha": FAILED}]}]):
                    with patch("host.reviewed", return_value=True), patch(
                        "host.command", return_value=json.dumps(
                            [{"headSha": FAILED, "conclusion": "failure"}])
                    ):
                        instance.update()
                self.assertEqual(instance.server.pid, pid)
                self.assertEqual(instance.current, SECOND)
                ready.clear()
                mark = time.monotonic()
                instance.activate(THIRD)
                self.assertNotEqual(instance.server.pid, pid)
                # Check the saved snapshot independently of any post-restart player updates.
                saved = json.loads((root / "players.json").read_text())["players"]
                self.assertEqual(saved["1" * 32], before)
                self.assertEqual(saved["2" * 32], other)
                self.assertTrue(ready.wait(2))
                # Samples immediately around the deploy approximate multiplayer interruption.
                last = max(sample for sample in traffic if sample < mark)
                first = min(sample for sample in traffic if sample >= mark)
                print(f"Loopback peer update gap at restart (10 ms probes): {(first-last)*1000:.0f} ms")
                instance.activate(instance.previous)
                self.assertEqual(instance.current, SECOND)
                self.assertEqual(request(port, "join")["player"], before)
            finally:
                stop.set()
                if worker.ident:
                    worker.join()
                instance.stop()

    def test_walls_sigils_and_fire_bursts_sync_between_peers(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            config = root / "config.json"
            config.write_text('{"feedback_cooldown_seconds": 1}')
            relay = Relay(("127.0.0.1", 0), root / "players.json", config, "local")
            port = relay.server_address[1]
            thread = threading.Thread(target=relay.serve_forever, daemon=True)
            thread.start()
            try:
                wall = {
                    "id": 101,
                    "start": [0.0, -180.0],
                    "end": [4.0, -180.0],
                    "center": [2.0, -180.0],
                    "length": 4.0,
                    "yaw": 0.0,
                }
                sigil = {"id": 102, "center": [1.0, -182.0], "radius": 2.4}
                burst = {"id": 103, "pos": [1.0, -182.0], "radius": 2.4, "detonation": True}

                request(port, "update", 1, position=[0, 72, -175], yaw=0.0, active_scope="Quill",
                        walls=[wall], sigils=[sigil], bursts=[burst])
                # Peer 2 omits optional combat fields (verifies mixed-client v1 compatibility)
                reply = update(port, 2)
                self.assertEqual(reply["walls"], [wall])
                self.assertEqual(reply["sigils"], [sigil])
                self.assertEqual(reply["bursts"], [burst])

                # Peer 1 does not receive its own walls/sigils/bursts echoed back
                reply1 = update(port, 1)
                self.assertEqual(reply1["walls"], [])
                self.assertEqual(reply1["sigils"], [])
                self.assertEqual(reply1["bursts"], [])
            finally:
                relay.shutdown()
                relay.server_close()


if __name__ == "__main__":
    unittest.main()
