#!/bin/bash
# La mesure mémoire HORS LECTURE du bureau sous Linux, sans rien montrer à l'écran : un KWin
# VIRTUEL à soi (ni fenêtre ni son sur la session de l'utilisateur), l'app dedans, le parcours
# (`mem_linux_parcours.py`), puis tout s'arrête.
#
#   apps/desktop/bench/mem_linux.sh <port> <profil> <dossier> [étapes…]      (repos defile pages)
#   apps/desktop/bench/mem_linux.sh <port> <profil> <dossier> -- <commande…>  (la commande reçoit le pid)
#
# - <port>    : le canal de banc (127.0.0.1) ; il nomme aussi le KWin (`wl-tcs-mem-<port>`).
# - <profil>  : le dossier de données de l'app (`--user-data=`) — un profil JETABLE (écran de
#               connexion) ou une session de banc ; JAMAIS celui de l'app installée ni le profil
#               d'essai (refusés).
# - <dossier> : les relevés (`releve.tsv`, une ventilation par étape, `app.log`).
# Le binaire : $TENTACLE_GPUI_BIN, sinon $CARGO_TARGET_DIR/fast/tentacle-gpui — celui de
# `pnpm dev:desktop`, SANS la fonction `bench` (le canal y est, pas la capture).
# L'écran simulé : MEM_SCREEN (3840x2160) à l'échelle MEM_SCALE (2) — la taille de décodage des
# images suit l'échelle : mesurer à celle de l'écran visé. REPOS_S / CALME_S : voir le parcours.
# Les variables d'environnement de l'appelant passent à l'app (TENTACLE_WINDOW, MIMALLOC_*…).
set -u
port="$1"; profile="$2"; out="$3"; shift 3
here="$(cd "$(dirname "$0")" && pwd)"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
case "$(realpath -m "$profile")" in
  "$(realpath -m "$data")"/com.tentacle.media*) echo "refusé : $profile est un profil de l'utilisateur." >&2; exit 2 ;;
esac
bin="${TENTACLE_GPUI_BIN:-${CARGO_TARGET_DIR:?CARGO_TARGET_DIR ou TENTACLE_GPUI_BIN}/fast/tentacle-gpui}"
[ -x "$bin" ] || { echo "binaire introuvable : $bin" >&2; exit 2; }
command -v kwin_wayland >/dev/null 2>&1 || { echo "kwin_wayland introuvable : ce banc demande KDE Plasma (Wayland)." >&2; exit 3; }

sock="wl-tcs-mem-$port"
work="${XDG_CACHE_HOME:-$HOME/.cache}/tentacle-test/mem-linux-$port"
screen="${MEM_SCREEN:-3840x2160}"; scale="${MEM_SCALE:-2}"
mkdir -p "$work"/{config,cache,data,state} "$out" "$profile"
# Sans méthode de saisie : le clavier virtuel de Plasma réveillerait des portails de la VRAIE session.
printf '[Wayland]\nInputMethod[$e]=\nVirtualKeyboardEnabled=false\n[Compositing]\nAnimationSpeed=0\n' > "$work/config/kwinrc"
rm -f "$work/dbus-addr"
( unset DISPLAY WAYLAND_SOCKET
  export WAYLAND_DISPLAY="$sock" XDG_CONFIG_HOME="$work/config" XDG_CACHE_HOME="$work/cache" XDG_DATA_HOME="$work/data" XDG_STATE_HOME="$work/state"
  setsid dbus-run-session -- bash -c "echo \$DBUS_SESSION_BUS_ADDRESS > '$work/dbus-addr'; unset WAYLAND_DISPLAY; exec kwin_wayland --virtual --socket $sock --width ${screen%x*} --height ${screen#*x} --no-lockscreen --no-global-shortcuts --no-kactivities" > "$work/kwin.log" 2>&1 < /dev/null &
  echo $! > "$work/kwin.pid" )
pid=""
stop() {
  [ -n "$pid" ] && { python3 "$here/ask.py" "$port" '{"op":"quit"}' >/dev/null 2>&1; sleep 1; kill "$pid" 2>/dev/null; }
  kwin="$(cat "$work/kwin.pid" 2>/dev/null)" && kill -- -"$kwin" 2>/dev/null
  rm -f "$XDG_RUNTIME_DIR/$sock" "$XDG_RUNTIME_DIR/$sock.lock"
}
trap stop EXIT
for _ in $(seq 1 100); do [ -S "$XDG_RUNTIME_DIR/$sock" ] && [ -s "$work/dbus-addr" ] && break; sleep 0.1; done
[ -S "$XDG_RUNTIME_DIR/$sock" ] || { echo "le KWin virtuel n'a pas démarré ($work/kwin.log)." >&2; exit 4; }
sleep 0.5
bus="$(cat "$work/dbus-addr")"
# L'échelle de la sortie virtuelle (KWin la crée à 1).
( unset DISPLAY; WAYLAND_DISPLAY="$sock" DBUS_SESSION_BUS_ADDRESS="$bus" kscreen-doctor "output.1.scale.$scale" >/dev/null 2>&1 )

# La chaîne de lecture du fork, comme `run.sh` (sans elle l'app s'ouvre, sans vidéo : sans effet ici).
chain="$HOME/.cache/tentacle-desktop/deps/linux-$(uname -m)/prefix/lib"
[ -f "$chain/libmpv.so.2" ] && export LD_LIBRARY_PATH="$chain${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
unset DISPLAY
export WAYLAND_DISPLAY="$sock" DBUS_SESSION_BUS_ADDRESS="$bus" XDG_SESSION_TYPE=wayland
# Muette, en arrière-plan, le coffre en fichier (celui de `run.sh`), le canal de banc ouvert.
export PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent TENTACLE_MUTE=1 TENTACLE_BACKGROUND=1
export TENTACLE_VAULT="${TENTACLE_VAULT:-file}" TENTACLE_BENCH_PORT="$port" TENTACLE_DEBUG_MENU=1
setsid "$bin" "--user-data=$profile" > "$out/app.log" 2>&1 < /dev/null &
pid=$!
for _ in $(seq 1 150); do (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null && break; sleep 0.2; done
echo "pid=$pid écran=$screen@$scale binaire=$bin"
if [ "${1:-}" = "--" ]; then
  shift
  "$@" "$pid"
else
  ( cd "$here" && python3 mem_linux_parcours.py "$port" "$pid" "$out" "$@" )
fi
