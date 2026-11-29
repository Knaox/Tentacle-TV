#!/bin/sh
# La commande d'essai de Damien (`apps/desktop/run.sh`) éprouvée SANS passer devant lui (session `recette`) :
# le MÊME binaire, les MÊMES arguments que la ligne `exec` de run.sh (`--user-data=<profil> [--fresh]`),
# mais dans un paquet AGENT, en arrière-plan, muet, avec le canal de banc de `--debug`, et sur un profil
# d'essai JETABLE (jamais celui de Damien : il doit trouver le sien vide). Le coffre est celui du profil
# (fichier), PAS le coffre en mémoire du banc : une connexion faite doit rester faite.
#
#   essai.sh <port> <dossier du profil> [--fresh]      → dit le pid et le journal ; arrêt : ask.py <port> '{"op":"quit"}'
set -eu
port="$1"; profile="$2"; shift 2
bin="${TENTACLE_GPUI_BIN:-${CARGO_TARGET_DIR:?}/fast/tentacle-gpui}"
[ -d "$HOME/.cache/tentacle-coeur/calm.lock" ] && { echo "mesure au calme en cours : attends" >&2; exit 3; }
work="$(mktemp -d "${TMPDIR:-/tmp}/tentacle-gpui-essai.XXXXXX")"
app="$work/Tentacle GPUI essai.app"
mkdir -p "$app/Contents/MacOS" "$profile"
cp -c "$bin" "$app/Contents/MacOS/tentacle-gpui" 2>/dev/null || cp "$bin" "$app/Contents/MacOS/tentacle-gpui"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>tentacle-gpui</string>
<key>CFBundleIdentifier</key><string>app.tentacletv.gpui.recette.$port</string>
<key>CFBundleName</key><string>Tentacle GPUI essai</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
TENTACLE_BACKGROUND=1 TENTACLE_MUTE=1 TENTACLE_BENCH_PORT="$port" RUST_LOG="${RUST_LOG:-info}" \
  "$app/Contents/MacOS/tentacle-gpui" "--user-data=$profile" "$@" > "$work/journal.txt" 2>&1 &
echo "pid=$! journal=$work/journal.txt"
