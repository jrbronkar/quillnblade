# Collaborative play and development

## Run locally

From the repository root, start the relay in its own terminal and keep its state outside the checkout.

```sh
mkdir -p "$HOME/.quillnblade-dev"
python3 -B tools/live_server.py --commit local \
  --state "$HOME/.quillnblade-dev/players.json" --config live/config.json
```

In separate terminals launch two clients. Each name and endpoint pair has its own private session ID in the local profile directory.

```sh
sh tools/play.sh 127.0.0.1:4777 Alice
sh tools/play.sh 127.0.0.1:4777 Bob
```

The other player appears as a teal marker. Press F2, type a report, use Enter for newlines, and click Submit. F2 closes the overlay and returns keyboard control to the game. Issue creation requires the host's token. With a configured host, the result shows a GitHub issue number. The issue includes the host's UTC timestamp, player name and last reported pose and scope, the client and server commit, and recent sanitized relay errors when present. Reports are plain text and may be visible to everyone who can read the repository.

For solo development, run `cargo run --locked -p quillnblade-client`. The asset watcher picks up edits to loaded files such as `assets/shaders/painterly_post.wgsl`. The relay rereads the JSON cooldown configuration each second and retains the last valid value. Use a distinct loopback port, state directory and Cargo target directory when developing alongside a hosted session.

## Host on Tailscale

Install Tailscale and GitHub CLI on the host. Have friends join your tailnet or share the host with them. Restrict TCP port 4777 on the host to the intended players in your Tailscale access policy. Bind to the host's Tailscale IPv4 address from `tailscale ip -4`; the default bind is loopback. No internet port forwarding is needed.

Set up GitHub main with a required PR, at least one approving review, dismissal of stale approvals, the build status check, and no bypass or force pushes. Use squash merges. The host verifies the reviewed PR for each new commit and requires a successful main build for the candidate it activates. The first run takes an explicit bootstrap SHA for the existing main tip and requires its successful build. Keep the host supervisor on a trusted checkout that you update deliberately. GitHub-hosted build jobs compile and test without deployment credentials or access to the running game.

Use a dedicated host account. Authenticate `gh` there for repository and Actions read access. For feedback, store an Issues-write, single-repository token in an owner-only file outside all checkouts. Set the absolute path in `QNB_ISSUE_TOKEN_FILE`. Run in a terminal or under the host's existing service manager.

```sh
export QNB_GITHUB_REPO=OWNER/REPO
export QNB_ISSUE_TOKEN_FILE=/absolute/private/issue-token
python3 -B tools/host.py run --bind "$(tailscale ip -4)" --bootstrap REVIEWED_MAIN_SHA
```

Use `run` without the bootstrap flag after the first deployment. The supervisor polls every ten seconds between GitHub checks. The live process serves traffic during builds, downloads and review checks. `~/.quillnblade-live/deployment.json` records the active and previous commit. The client app and its assets are in `releases/<commit>/`. Friends on Apple Silicon can download that commit's `quillnblade-macos-arm64` artifact from the Actions run and extract `release.tar`. Friends can also build from the checkout. Use the following command with the host's Tailscale IP.

```sh
sh tools/play.sh 100.x.y.z:4777 Alice /path/to/bundle/quillnblade-client
```

Set `QNB_ASSETS` to a different absolute assets directory when needed. The host's own client can point it at `$HOME/.quillnblade-live/assets` to receive compatible deployed asset edits during play. Remote clients can update a locally watched asset directory while playing. Client Rust updates normally take effect on their next launch. CI packages Apple Silicon macOS only.

## Make a small change

Start from a play-session idea, create a short branch, run the tests, and open a PR with a brief description and test result. No issue is needed. Use F2 for feedback you want to save, track or hand to another contributor. For an existing issue, run this from a clean contributor checkout.

```sh
sh tools/issue.sh 42
cargo test --workspace --locked
python3 -B tools/test_live.py
```

The script fetches the issue, creates a branch from origin/main and hands the report and its context to Codex CLI. Use your own machine, a dedicated account or a VM with GitHub read access and agent credentials. Keep host credentials and live files outside this environment. Review the patch before pushing. Add `Fixes #42` when a PR resolves a tracked issue.

## Update and roll back

Approved asset and config edits can apply without restarting the relay. Changes to relay code restart it after the build and tests pass. The old process drains outstanding requests and atomically saves the player state. Clients keep simulating and automatically resume network updates. A cold client reconnects using its saved session ID and restores the previously synced position, yaw and scope. The valley is deterministic, and the in-process Bevy ECS stays intact across relay deploys. A client restart restores only the synchronized player state. A crash or forced kill can lose changes since the last graceful snapshot. Temporary peer stalls can occur while the server is down. A feedback request in progress can delay shutdown by several seconds. Feedback is never automatically retried.

To experiment with native ECS system hotpatching in a developer instance, use a Dioxus CLI version matching the Dioxus 0.7 version in Cargo.lock. Run from the client package directory with the repository assets path. Restrict the patch session to your development machine.

```sh
cd crates/quillnblade-client
QNB_ASSETS="$(cd ../../assets && pwd)" dx serve --hot-patch --features hotpatching
```

Change an existing system body for this workflow. Changes to system parameters, scheduling, ECS data layout or startup behavior may require restarting. The live Python relay has no Rust systems to patch. The host deployer keeps Subsecond out of the production client path because native patches depend on the target process and build.

```sh
python3 -B tools/host.py rollback
python3 -B tools/host.py resume
```

Rollback restores the previous bundle and pauses polling for new releases. Resume lets the host consider main again. A failed or pending CI build is skipped. For a real playtest, use two friends' clients, submit an F2 issue, make a reviewed PR and check the deployment file and peer motion through the update. Compare player poses and IDs before and after a relay restart. The loopback integration suite prints the measured peer update gap and checks two preserved sessions, feedback payloads, rejected unreviewed commits, failed builds, and rollback. It uses an HTTP stub for GitHub issue creation.
