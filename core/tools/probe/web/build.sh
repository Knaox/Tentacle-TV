#!/bin/sh
# Assemble la page de la sonde web dans ~/.cache/tentacle-coeur/web-probe :
# le module wasm, le Worker et la page (empaquetés par esbuild), et un faux
# Jellyfin servi par la même origine.
set -eu
cd "$(dirname "$0")/../../../.."
sh core/tools/build-wasm.sh
out="$HOME/.cache/tentacle-coeur/web-probe"
rm -rf "$out"
mkdir -p "$out/wasm" "$out/System/Info"
cp packages/core/dist/wasm/tentacle_core.js packages/core/dist/wasm/tentacle_core_bg.wasm "$out/wasm/"
cp core/tools/probe/web/index.html "$out/"
printf '{"Id":"faux-jellyfin","Version":"10.11.0","ServerName":"Sonde"}' > "$out/System/Info/Public"
esbuild="node_modules/.bin/esbuild"
"$esbuild" core/tools/probe/web/main.ts --bundle --format=esm --target=es2022 --outfile="$out/main.js" --log-level=warning
"$esbuild" packages/core/src/web/coreWorker.ts --bundle --format=esm --target=es2022 --outfile="$out/coreWorker.js" --log-level=warning
echo "page prête : $out"
