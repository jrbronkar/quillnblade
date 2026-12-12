#!/bin/sh
# Build into ROOT (default target/web). Run from bevy/.
set -eu
out="${1:-target/web}"
target_dir="${CARGO_TARGET_DIR:-target}"
version="$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/"/, ""); print $3; exit}' Cargo.lock)"
bindgen="${WASM_BINDGEN:-wasm-bindgen}"
if [ "$("$bindgen" --version)" != "wasm-bindgen $version" ]; then
    echo "Install wasm-bindgen-cli $version from the official wasm-bindgen release." >&2
    exit 1
fi
export CARGO_PROFILE_DEV_DEBUG=0
"${CARGO:-cargo}" build --locked -p quillnblade-client --target wasm32-unknown-unknown --target-dir "$target_dir"
mkdir -p "$out"
"$bindgen" --target web --no-typescript --out-name quillnblade --out-dir "$out" \
    "$target_dir/wasm32-unknown-unknown/debug/quillnblade-client.wasm"
cp web/index.html "$out/"
test -s assets/characters/traveler.glb
test -s assets/characters/traveler.png
mkdir -p "$out/assets"
cp -R assets/. "$out/assets/"
gzip -n -c "$out/quillnblade_bg.wasm" > "$out/quillnblade_bg.wasm.gz"
