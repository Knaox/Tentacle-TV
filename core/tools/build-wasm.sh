#!/bin/sh
# Construit le cœur en WebAssembly et sa colle JavaScript, dans
# `packages/core/dist/wasm/` (jamais commité). Le même module sert la page
# (dans un Worker) et Node.
#
#   core/tools/build-wasm.sh
set -eu
cd "$(dirname "$0")/../.."
. core/tools/env.sh

cargo build --locked -p tentacle-core-wasm --target wasm32-unknown-unknown --release
out="packages/core/dist/wasm"
rm -rf "$out"
mkdir -p "$out"
# `--target web` : un module ES qu'on initialise soi-même — par une adresse
# dans la page, par les octets du fichier dans Node.
wasm-bindgen --target web --remove-name-section --remove-producers-section \
  --out-dir "$out" --out-name tentacle_core \
  "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/tentacle_core_wasm.wasm"

wasm="$out/tentacle_core_bg.wasm"
printf 'module wasm : %s octets ; gzip %s ; brotli %s\n' \
  "$(wc -c < "$wasm" | tr -d ' ')" \
  "$(gzip -9 -c "$wasm" | wc -c | tr -d ' ')" \
  "$(brotli -q 11 -c "$wasm" 2>/dev/null | wc -c | tr -d ' ')"
