#!/bin/sh
# Lance le bureau GPUI pour un BANC : paquet AGENT (ni Dock, ni activation — il ne passe jamais
# devant), fenêtre en arrière-plan, profil JETABLE, coffre en mémoire, canal de banc ouvert.
#
#   apps/desktop/bench/launch.sh <port> [session.json] [variables=valeur …]
#
# - <port> : le canal de banc (127.0.0.1) — une plage par session (brief § 2).
# - session.json : `{ "server", "token", "user": { "Id", "Name" } }` (la session de banc, hors dépôt).
# - Le binaire : $TENTACLE_GPUI_BIN, sinon $CARGO_TARGET_DIR/fast/tentacle-gpui
#   (`cargo build --profile fast -p tentacle-gpui --features bench`).
# Dit sur la sortie : le pid, le profil. Arrêt : `apps/desktop/bench/ask.py <port> '{"op":"quit"}'`.
set -eu
port="$1"; shift
session="${1:-}"; [ $# -gt 0 ] && shift
bin="${TENTACLE_GPUI_BIN:-${CARGO_TARGET_DIR:?CARGO_TARGET_DIR ou TENTACLE_GPUI_BIN}/fast/tentacle-gpui}"
[ -x "$bin" ] || { echo "binaire introuvable : $bin" >&2; exit 2; }
# Jamais pendant une mesure au calme d'une autre session.
# Sauf si la mesure, c'est NOUS : le propriétaire du verrou est un ancêtre de ce lancement
# (`core/tools/calm.sh node apps/desktop/recette/gpui/instant.mjs`).
calm_ours() {
  owner="$(cut -d' ' -f1 "$HOME/.cache/tentacle-coeur/calm.lock/owner" 2>/dev/null || true)"
  [ -n "$owner" ] || return 1
  p=$$
  while [ -n "$p" ] && [ "$p" -gt 1 ]; do
    [ "$p" = "$owner" ] && return 0
    p="$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')"
  done
  return 1
}
[ -d "$HOME/.cache/tentacle-coeur/calm.lock" ] && ! calm_ours && { echo "mesure au calme en cours : attends" >&2; exit 3; }

work="$(mktemp -d "${TMPDIR:-/tmp}/tentacle-gpui-banc.XXXXXX")"
app="$work/Tentacle GPUI banc.app"
mkdir -p "$app/Contents/MacOS" "$work/profil"
cp -c "$bin" "$app/Contents/MacOS/tentacle-gpui" 2>/dev/null || cp "$bin" "$app/Contents/MacOS/tentacle-gpui"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>tentacle-gpui</string>
<key>CFBundleIdentifier</key><string>app.tentacletv.gpui.banc.$port</string>
<key>CFBundleName</key><string>Tentacle GPUI banc</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
for pair in "$@"; do export "$pair"; done
[ -n "$session" ] && export TENTACLE_BENCH_SESSION="$session"
export TENTACLE_BACKGROUND=1 TENTACLE_VAULT=memory TENTACLE_MUTE=1 TENTACLE_BENCH_PORT="$port" TENTACLE_DATA_DIR="$work/profil"
"$app/Contents/MacOS/tentacle-gpui" > "$work/journal.txt" 2>&1 &
echo "pid=$! profil=$work journal=$work/journal.txt"
