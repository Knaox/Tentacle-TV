#!/bin/sh
# Lance le bureau GPUI pour un BANC sous Windows (Git Bash) — le pendant de `launch.sh` (macOS) :
# fenêtre garée hors écran, jamais activée (`TENTACLE_BACKGROUND=1`, `background_windows.rs`),
# muette, canal de banc ouvert, sur un profil DONNÉ (une copie : `refonte/vague4d/profil.py`).
#
#   apps/desktop/bench/launch-win.sh <port> <dossier du profil> [variables=valeur …]
#
# - Le binaire : $TENTACLE_GPUI_BIN, sinon $CARGO_TARGET_DIR/fast/tentacle-gpui.exe
#   (`cargo build --profile fast -p tentacle-gpui --features bench`) ; `libmpv-2.dll` posée à côté.
# - Le coffre reste celui du profil (pas `TENTACLE_VAULT=memory` : la session est dans la copie).
# Dit sur la sortie : le pid Windows et le journal. Arrêt : `apps/desktop/bench/ask.py <port> '{"op":"quit"}'`.
set -eu
port="$1"; profile="$2"; shift 2
here="$(cd "$(dirname "$0")" && pwd)"
bin="${TENTACLE_GPUI_BIN:-${CARGO_TARGET_DIR:?CARGO_TARGET_DIR ou TENTACLE_GPUI_BIN}/fast/tentacle-gpui.exe}"
[ -f "$bin" ] || { echo "binaire introuvable : $bin" >&2; exit 2; }
[ -d "$profile" ] || { echo "profil introuvable : $profile" >&2; exit 2; }
[ -d "$HOME/.cache/tentacle-coeur/calm.lock" ] && [ -z "${TENTACLE_CALM_OURS:-}" ] && { echo "mesure au calme en cours : attends" >&2; exit 3; }
dll="$here/../packaging/windows/mpv/libmpv-2.dll"
dir="$(dirname "$bin")"
[ -f "$dll" ] && { cmp -s "$dll" "$dir/libmpv-2.dll" 2>/dev/null || cp "$dll" "$dir/libmpv-2.dll"; }
for pair in "$@"; do export "$pair"; done
export TENTACLE_BACKGROUND=1 TENTACLE_MUTE=1 TENTACLE_BENCH_PORT="$port" TENTACLE_DATA_DIR="$(cygpath -w "$profile")"
export RUST_LOG="${RUST_LOG:-info}"
log="$profile/logs/banc-$port.txt"
mkdir -p "$profile/logs"
"$bin" > "$log" 2>&1 &
pid=$!
# Le pid de Git Bash n'est pas celui de Windows : celui que `ram-app.ps1` attend, retrouvé par le
# chemin de l'exécutable (le plus récent).
exe="$(cygpath -w "$bin")"
for _ in 1 2 3 4 5; do
  sleep 1
  winpid="$(powershell -NoProfile -Command "(Get-CimInstance Win32_Process -Filter \"Name='tentacle-gpui.exe'\" | ? { \$_.ExecutablePath -eq '$exe' } | Sort-Object CreationDate | Select-Object -Last 1).ProcessId" | tr -d '\r ')"
  [ -n "$winpid" ] && break
done
echo "pid=$pid winpid=${winpid:-?} journal=$log"
