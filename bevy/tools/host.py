"""Poll protected master, activate tested releases, and supervise the live relay."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time

from live_server import replace_json

WORKFLOW = "live-build.yml"
BRANCH = "master"


def command(*argv):
    return subprocess.check_output(argv, text=True, timeout=120).strip()


def github(repo, endpoint, *options):
    return json.loads(command("gh", "api", f"repos/{repo}/{endpoint}", *options))


def reviewed(repo, commit):
    for pr in github(repo, f"commits/{commit}/pulls"):
        if pr["base"]["ref"] != BRANCH or pr["merge_commit_sha"] != commit:
            continue
        detail = github(repo, f"pulls/{pr['number']}")
        if not detail["merged_at"] or detail["merge_commit_sha"] != commit:
            continue
        author = detail["user"]["login"]
        latest = {}
        for page in github(repo, f"pulls/{pr['number']}/reviews?per_page=100",
                           "--paginate", "--slurp"):
            for review in page:
                if review["state"] in ("APPROVED", "CHANGES_REQUESTED", "DISMISSED"):
                    latest[review["user"]["login"]] = review
        return any(r["state"] == "APPROVED"
                   and r["commit_id"] == detail["head"]["sha"] and user != author
                   and r["author_association"] in ("OWNER", "MEMBER", "COLLABORATOR")
                   for user, r in latest.items())
    return False


def install(repo, root, commit):
    runs = json.loads(command(
        "gh", "run", "list", "--repo", repo, "--workflow", WORKFLOW,
        "--branch", BRANCH, "--commit", commit, "--event", "push",
        "--limit", "10", "--json", "databaseId,conclusion,headSha"))
    if not runs or runs[0]["conclusion"] != "success" or runs[0]["headSha"] != commit:
        return None
    releases = root / "releases"
    release = releases / commit
    if release.exists():
        return release
    with tempfile.TemporaryDirectory(dir=releases) as staging:
        bundle = Path(staging) / "bundle"
        command("gh", "run", "download", str(runs[0]["databaseId"]), "--repo", repo,
                "--name", "quillnblade-macos-arm64", "--dir", staging)
        subprocess.run(["tar", "-xf", str(Path(staging) / "release.tar"), "-C", staging],
                       check=True, timeout=30)
        if (bundle / "commit").read_text().strip() != commit:
            raise ValueError("artifact commit mismatch")
        for name in ("live_server.py", "config.json", "quillnblade-client",
                     "assets/shaders/painterly_post.wgsl", "web/index.html",
                     "web/quillnblade.js", "web/quillnblade_bg.wasm", "web/quillnblade_bg.wasm.gz"):
            if not (bundle / name).is_file():
                raise ValueError(f"artifact missing {name}")
        bundle.rename(release)
    return release


def atomic_copy(source, destination):
    destination.parent.mkdir(parents=True, exist_ok=True)
    temp = destination.with_name(destination.name + ".incoming")
    shutil.copyfile(source, temp)
    temp.replace(destination)


def sync_assets(bundle, root):
    source = bundle / "assets"
    destination = root / "assets"
    wanted = set()
    for path in source.rglob("*"):
        if path.is_file():
            target = destination / path.relative_to(source)
            wanted.add(target)
            if not target.exists() or path.read_bytes() != target.read_bytes():
                atomic_copy(path, target)
    for path in destination.rglob("*"):
        if path.is_file() and path not in wanted:
            path.unlink()
    config = root / "config.json"
    if not config.exists() or (bundle / "config.json").read_bytes() != config.read_bytes():
        atomic_copy(bundle / "config.json", config)


class Host:
    def __init__(self, args):
        self.args = args
        self.root = args.root
        self.status = self.root / "deployment.json"
        self.current = self.previous = None
        self.paused = False
        self.server = None
        if self.status.exists():
            saved = json.loads(self.status.read_text())
            self.current, self.previous, self.paused = (
                saved["current"], saved["previous"], saved["paused"])

    def record(self, commit):
        replace_json(self.status, {"current": commit, "previous": self.previous,
                                   "paused": self.paused})

    def bundle(self, commit):
        if not re.fullmatch("[0-9a-f]{40}", commit):
            raise ValueError("invalid release SHA")
        return self.root / "releases" / commit

    def start(self, bundle):
        args = self.args
        env = {key: os.environ[key] for key in ("QNB_GITHUB_REPO", "QNB_ISSUE_TOKEN_FILE")
               if key in os.environ}
        argv = [sys.executable, "-I", str(bundle / "live_server.py"), "--bind", args.bind,
                "--port", str(args.port), "--state", str(self.root / "players.json"),
                "--config", str(self.root / "config.json"), "--deployment", str(self.status),
                "--commit", bundle.name]
        if args.web_port is not None:
            argv.extend(["--web-port", str(args.web_port), "--web", str(bundle / "web"),
                         "--assets", str(self.root / "assets")])
        self.server = subprocess.Popen(argv, cwd=self.root, env=env)
        deadline = time.monotonic() + 4
        while time.monotonic() < deadline:
            if self.server.poll() is not None:
                break
            try:
                with socket.create_connection((args.bind, args.port), timeout=0.3) as sock:
                    sock.settimeout(0.3)
                    request = b'{"kind":"health","version":1}\n'
                    sock.sendall(request)
                    result = json.loads(sock.makefile("rb").readline())
                    if result["build"] == bundle.name and self.server.poll() is None:
                        return
            except (OSError, ValueError, KeyError):
                pass
            time.sleep(0.05)
        self.stop()
        raise RuntimeError(f"relay failed health check for {bundle.name}")

    def stop(self):
        if self.server and self.server.poll() is None:
            self.server.terminate()
            if self.server.wait(timeout=15) != 0:
                raise RuntimeError("relay could not save state")
        self.server = None

    def activate(self, commit):
        old = self.bundle(self.current) if self.current else None
        new = self.bundle(commit)
        restart = (not self.server or self.server.poll() is not None or old is None
                   or (old / "live_server.py").read_bytes() != (new / "live_server.py").read_bytes())
        previous = self.previous
        try:
            if restart:
                self.stop()
                self.start(new)
            sync_assets(new, self.root)
            self.previous = self.current
            self.record(commit)
            self.current = commit
            print(f"Activated {commit} (relay {'restarted' if restart else 'kept running'})",
                  flush=True)
        except Exception:
            self.previous = previous
            if restart:
                self.stop()
            if old:
                sync_assets(old, self.root)
                if restart:
                    self.start(old)
            raise

    def update(self):
        repo = self.args.repo
        tip = github(repo, f"branches/{BRANCH}")["commit"]["sha"]
        if self.current == tip:
            return
        if self.current:
            # Protected master uses squash merges. Check each intervening commit, including
            # commits that arrived between polls. GitHub compare limits are rejected.
            comparison = github(repo, f"compare/{self.current}...{tip}")
            commits = comparison["commits"]
            if (comparison["status"] != "ahead" or not commits
                    or len(commits) != comparison["total_commits"]):
                raise ValueError(f"{BRANCH} must advance from the deployed commit")
            candidates = [item["sha"] for item in commits]
        else:
            if self.args.bootstrap != tip:
                raise ValueError(f"first deployment requires --bootstrap with the current {BRANCH} SHA")
            candidates = []
        if any(not reviewed(repo, commit) for commit in candidates):
            raise ValueError(f"{BRANCH} includes a commit without a matching approved squash PR")
        if install(repo, self.root, tip):
            self.activate(tip)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=Path.home() / ".quillnblade-live")
    sub = parser.add_subparsers(dest="action", required=True)
    run = sub.add_parser("run")
    run.add_argument("--repo", default=os.environ.get("QNB_GITHUB_REPO"), required=not os.environ.get("QNB_GITHUB_REPO"))
    run.add_argument("--bind", default="127.0.0.1")
    run.add_argument("--port", type=int, default=4777)
    run.add_argument("--web-port", type=int, default=8080)
    run.add_argument("--bootstrap")
    sub.add_parser("rollback")
    sub.add_parser("resume")
    args = parser.parse_args()
    args.root = args.root.expanduser().resolve()
    if args.action != "run":
        replace_json(args.root / "request.json", args.action)
        return
    import fcntl
    os.umask(0o077)
    args.root.mkdir(parents=True, exist_ok=True)
    (args.root / "releases").mkdir(exist_ok=True)
    os.environ["QNB_GITHUB_REPO"] = args.repo
    with (args.root / "host.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        host = Host(args)
        signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
        try:
            if host.current:
                host.start(host.bundle(host.current))
            while True:
                try:
                    request = args.root / "request.json"
                    if request.exists():
                        action = json.loads(request.read_text())
                        request.unlink()
                        if action == "rollback" and host.previous:
                            host.paused = True
                            host.record(host.current)
                            host.activate(host.previous)
                        elif action == "resume":
                            host.paused = False
                            if host.current:
                                host.record(host.current)
                    if host.current and (host.server is None or host.server.poll() is not None):
                        host.start(host.bundle(host.current))
                    if not host.paused:
                        host.update()
                except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
                    print(f"Deployment skipped: {error}", file=sys.stderr, flush=True)
                time.sleep(10)
        finally:
            host.stop()


if __name__ == "__main__":
    main()
