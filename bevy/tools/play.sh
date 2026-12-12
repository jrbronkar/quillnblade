#!/bin/sh
# Usage: sh tools/play.sh IP:4777 "Display Name" [client binary]
set -eu
test "$#" -ge 2
umask 077
profiles="${QNB_PROFILE_DIR:-${XDG_STATE_HOME:-$HOME/.local/state}/quillnblade}"
mkdir -p "$profiles"
profile="$(printf '%s\n%s\n' "$1" "$2" | shasum -a 256 | cut -d ' ' -f 1)"
if [ ! -s "$profiles/$profile" ]; then
    (set -C; openssl rand -hex 16 > "$profiles/$profile") || test -s "$profiles/$profile"
fi
export QNB_SERVER="$1" QNB_PLAYER="$2"
QNB_SESSION="$(cat "$profiles/$profile")"
export QNB_SESSION
if [ "$#" -ge 3 ]; then
    QNB_ASSETS="${QNB_ASSETS:-$(cd "$(dirname "$3")" && pwd)/assets}"
    export QNB_ASSETS
    exec "$3"
fi
QNB_BUILD_COMMIT="$(git rev-parse --verify HEAD 2>/dev/null || printf local)"
export QNB_BUILD_COMMIT
exec cargo run --locked -p quillnblade-client
