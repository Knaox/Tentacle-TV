#!/bin/bash
# Le banc X11 du bureau GPUI : l'app dans une session X11 À SOI, jamais sur l'écran de l'utilisateur
# (ni `wayland-0`, ni `:0`, ni `:1`), muette, sur un profil jetable. Deux environnements :
#
#   kwin  — le Xwayland d'un KWin VIRTUEL (`kwin_wayland --virtual --xwayland`) : vraie carte (NVIDIA
#           ou AMD), KWin gestionnaire de fenêtres ET compositeur. Exige KDE Plasma sur l'hôte.
#   xvfb  — un Xvfb dans un conteneur podman (image `Containerfile`, la Fedora de l'hôte), Vulkan
#           LOGICIEL (llvmpipe), avec un gestionnaire X11 au choix : `openbox` (sans compositeur), `xfwm4`
#           (compositeur intégré), `xfwm4-nocomp`, `none` (aucun gestionnaire). Le binaire construit
#           sur l'hôte est monté tel quel (même glibc).
#
#   x11.sh up kwin <port> [LxH] [échelle]          ouvre la session (1920x1080, échelle 1)
#   x11.sh up xvfb <port> <gestionnaire> [LxH] [dpi]  (1920x1080, 96 dpi : `Xft.dpi` posé par xrdb)
#   x11.sh app <port> [VAR=valeur …]               lance l'app (canal de banc <port>, menu DEBUG)
#   x11.sh ask <port> '<json>' …                   le canal de banc (`../ask.py`)
#   x11.sh x <port> <commande …>                   une commande X11 dans la session (xdotool, xprop…)
#   x11.sh shot <port> <fichier.png>               capture de l'écran entier de la session
#   x11.sh stop-app <port>                         arrête l'app (canal `quit`, puis son pid)
#   x11.sh down <port>                             arrête tout (app, session, conteneur)
#
# Le binaire : $TENTACLE_GPUI_BIN, sinon $CARGO_TARGET_DIR/fast/tentacle-gpui — construit AVEC
# `--features bench` pour le canal. Le dossier de travail : $X11_WORK, sinon
# $X11_WORK_ROOT/<port> (~/.cache/tentacle-test/x11-bench/<port>) : profil `profil/`, journal `app.log`,
# `env` de la session. Le parcours entier : `parcours.py` ; tous les environnements : `matrice.sh`.
# Le profil : $X11_PROFILE, sinon `<travail>/profil` — jamais un profil de l'utilisateur (refusé).
set -u
here="$(cd "$(dirname "$0")" && pwd)"
cmd="${1:-}"; shift || true
image="localhost/tentacle-x11-bench"

die() { echo "x11.sh : $*" >&2; exit 2; }
work_of() { echo "${X11_WORK:-${X11_WORK_ROOT:-${XDG_CACHE_HOME:-$HOME/.cache}/tentacle-test/x11-bench}/$1}"; }
load_env() {
  work="$(work_of "$1")"
  [ -f "$work/env" ] || die "aucune session ouverte sur le port $1 (x11.sh up …)"
  # shellcheck disable=SC1091
  . "$work/env"
}
# Une commande DANS la session : sur l'hôte (kwin) ou dans le conteneur (xvfb).
in_session() {
  case "$kind" in
    kwin)
      if command -v "$1" >/dev/null; then
        env -u WAYLAND_DISPLAY DISPLAY="$display" XAUTHORITY="$xauth" "$@"
      else
        # Un outil absent de l'hôte (xclip…) : celui de l'image du banc, sur la SEULE socket de ce Xwayland.
        local n="${display#:}" auth=()
        [ -n "$xauth" ] && auth=(-v "$xauth:/xauth:ro" -e XAUTHORITY=/xauth)
        podman run --rm -i --timeout 60 --network none --security-opt label=disable \
          -v "/tmp/.X11-unix/X$n:/tmp/.X11-unix/X$n" "${auth[@]}" -e DISPLAY="$display" "$image" "$@"
      fi ;;
    xvfb) podman exec -i -e DISPLAY="$display" "$container" "$@" ;;
  esac
}

up_kwin() {
  local port="$1" screen="${2:-1920x1080}" scale="${3:-1}" sock="wl-x11-bench-$1"
  command -v kwin_wayland >/dev/null || die "kwin_wayland introuvable (KDE Plasma requis) ; prendre « up xvfb »."
  mkdir -p "$work"/{config,cache,data,state}
  # Sans méthode de saisie : le clavier virtuel de Plasma réveillerait des portails de la VRAIE session.
  # XTEST (xdotool) sans la demande « Contrôle à distance » : ce KWin est jetable et n'a que le banc.
  printf '[Wayland]\nInputMethod[$e]=\nVirtualKeyboardEnabled=false\n[Compositing]\nAnimationSpeed=0\n[Xwayland]\nXwaylandEisNoPrompt=true\n' > "$work/config/kwinrc"
  rm -f "$work/dbus-addr" "$work/xenv"
  # Le premier « programme » de KWin note le DISPLAY et le XAUTHORITY de SON Xwayland, puis reste.
  printf '#!/bin/sh\nprintf "%%s\\n%%s\\n" "$DISPLAY" "$XAUTHORITY" > "%s/xenv"\nexec sleep infinity\n' "$work" > "$work/witness.sh"
  chmod +x "$work/witness.sh"
  ( unset DISPLAY WAYLAND_SOCKET XAUTHORITY
    export WAYLAND_DISPLAY="$sock" XDG_CONFIG_HOME="$work/config" XDG_CACHE_HOME="$work/cache" \
      XDG_DATA_HOME="$work/data" XDG_STATE_HOME="$work/state" KWIN_WAYLAND_NO_PERMISSION_CHECKS=1
    setsid dbus-run-session -- bash -c "echo \$DBUS_SESSION_BUS_ADDRESS > '$work/dbus-addr'; unset WAYLAND_DISPLAY; exec kwin_wayland --virtual --xwayland --socket $sock --width ${screen%x*} --height ${screen#*x} --no-lockscreen --no-global-shortcuts --no-kactivities '$work/witness.sh'" > "$work/kwin.log" 2>&1 < /dev/null &
    echo $! > "$work/kwin.pid" )
  for _ in $(seq 1 150); do [ -s "$work/xenv" ] && [ -s "$work/dbus-addr" ] && break; sleep 0.1; done
  [ -s "$work/xenv" ] || die "le Xwayland du KWin virtuel n'a pas démarré ($work/kwin.log)."
  local display xauth bus
  display="$(sed -n 1p "$work/xenv")"; xauth="$(sed -n 2p "$work/xenv")"; bus="$(cat "$work/dbus-addr")"
  case "$display" in :0 | :1 | "") die "DISPLAY « $display » refusé (l'écran de l'utilisateur)." ;; esac
  [ "$scale" != 1 ] && ( unset DISPLAY; WAYLAND_DISPLAY="$sock" DBUS_SESSION_BUS_ADDRESS="$bus" kscreen-doctor "output.1.scale.$scale" >/dev/null 2>&1 )
  cat > "$work/env" <<ENV
kind=kwin
display='$display'
xauth='$xauth'
bus='$bus'
sock='$sock'
ENV
  echo "kwin : DISPLAY=$display (Xwayland de $sock), écran $screen à l'échelle $scale"
}

up_xvfb() {
  local port="$1" wm="${2:?gestionnaire : openbox | xfwm4 | xfwm4-nocomp | none}" screen="${3:-1920x1080}" dpi="${4:-96}"
  local container="tentacle-x11-$port" display=":$((port % 100 + 20))"
  # L'image du banc, à la Fedora de l'hôte (la glibc du binaire) : construite une fois.
  podman image exists "$image" || podman build --build-arg FEDORA="$(rpm -E %fedora 2>/dev/null || echo 45)" \
    -t "$image" -f "$here/Containerfile" "$here" >&2 || die "image $image impossible"
  mkdir -p "$work"
  local bin; bin="$(app_bin)"
  local chain="$HOME/.cache/tentacle-desktop/deps/linux-$(uname -m)/prefix/lib" chain_mount=()
  [ -d "$chain" ] && chain_mount=(-v "$chain:/opt/chain:ro")
  podman rm -f "$container" >/dev/null 2>&1
  # Réseau de l'hôte : le canal de banc (127.0.0.1:<port>) se joint d'ici. Xvfb sans socket abstraite
  # ni TCP (`-nolisten local -nolisten tcp`) : seule la socket de SON /tmp, privée au conteneur.
  podman run -d --name "$container" --network host --security-opt label=disable \
    -v "$(dirname "$bin"):/opt/app:ro" "${chain_mount[@]}" -v "$work:/work" -v "$here/..:/bench:ro" \
    -e LANG=fr_FR.UTF-8 -e LC_ALL=C.UTF-8 "$image" sleep infinity >/dev/null || die "conteneur impossible"
  podman exec -d "$container" Xvfb "$display" -screen 0 "${screen}x24" -dpi "$dpi" -nolisten tcp -nolisten local +extension GLX +extension RANDR
  for _ in $(seq 1 50); do podman exec -e DISPLAY="$display" "$container" xdpyinfo >/dev/null 2>&1 && break; sleep 0.1; done
  podman exec "$container" sh -c 'dbus-daemon --session --fork --address=unix:path=/tmp/bus --print-address >/dev/null'
  case "$wm" in
    openbox) podman exec -d -e DISPLAY="$display" "$container" openbox ;;
    xfwm4) podman exec -d -e DISPLAY="$display" -e DBUS_SESSION_BUS_ADDRESS=unix:path=/tmp/bus "$container" xfwm4 --compositor=on ;;
    xfwm4-nocomp) podman exec -d -e DISPLAY="$display" -e DBUS_SESSION_BUS_ADDRESS=unix:path=/tmp/bus "$container" xfwm4 --compositor=off ;;
    none) ;;
    *) die "gestionnaire inconnu : $wm" ;;
  esac
  sleep 1
  # L'échelle que GPUI lit sous X11 (`Xft.dpi` / 96), posée APRÈS le gestionnaire (posée avant, elle
  # manquait à l'arrivée : relevé du 06/12) et relue.
  for _ in 1 2 3 4 5; do
    printf 'Xft.dpi: %s\n' "$dpi" | podman exec -i -e DISPLAY="$display" "$container" xrdb -nocpp -merge
    podman exec -e DISPLAY="$display" "$container" xrdb -query | grep -q "Xft.dpi:[[:space:]]*$dpi" && break
    sleep 0.5
  done
  cat > "$work/env" <<ENV
kind=xvfb
display='$display'
container='$container'
wm='$wm'
bin='/opt/app/$(basename "$bin")'
ENV
  echo "xvfb : $container, DISPLAY=$display (privé au conteneur), $wm, écran $screen à $dpi dpi"
}

app_bin() {
  local bin="${TENTACLE_GPUI_BIN:-${CARGO_TARGET_DIR:?CARGO_TARGET_DIR ou TENTACLE_GPUI_BIN}/fast/tentacle-gpui}"
  [ -x "$bin" ] || die "binaire introuvable : $bin"
  echo "$bin"
}

launch_app() {
  local port="$1"; shift
  local profile="${X11_PROFILE:-$work/profil}"
  local data="${XDG_DATA_HOME:-$HOME/.local/share}"
  case "$(realpath -m "$profile")" in
    "$(realpath -m "$data")"/com.tentacle.media*) die "refusé : $profile est un profil de l'utilisateur." ;;
  esac
  mkdir -p "$profile"
  # Muette, menu DEBUG, canal de banc, coffre en FICHIER (la session tient d'un lancement à l'autre).
  # WAYLAND_DISPLAY VIDE : GPUI prend X11. Sous xvfb, le rendu logiciel (llvmpipe) sur deux fils, en
  # priorité basse : le poste sert à autre chose pendant le banc.
  local vars=(WAYLAND_DISPLAY= XDG_SESSION_TYPE=x11 TENTACLE_MUTE=1 TENTACLE_DEBUG_MENU=1
    TENTACLE_VAULT="${TENTACLE_VAULT:-file}" TENTACLE_BENCH_PORT="$port" RUST_LOG="${RUST_LOG:-info}"
    PULSE_SERVER=unix:/nonexistent PIPEWIRE_REMOTE=/nonexistent "$@")
  case "$kind" in
    kwin)
      local chain="$HOME/.cache/tentacle-desktop/deps/linux-$(uname -m)/prefix/lib" ld=""
      [ -f "$chain/libmpv.so.2" ] && ld="$chain"
      ( for v in "${vars[@]}"; do export "${v?}"; done
        export DISPLAY="$display" XAUTHORITY="$xauth" DBUS_SESSION_BUS_ADDRESS="$bus" ${ld:+LD_LIBRARY_PATH="$ld"}
        setsid "$(app_bin)" "--user-data=$profile" > "$work/app.log" 2>&1 < /dev/null &
        echo $! > "$work/app.pid" ) ;;
    xvfb)
      local rel; rel="$(realpath -m --relative-to="$work" "$profile")"
      case "$rel" in ../*) die "sous xvfb, le profil vit dans $work" ;; esac
      local envs=(); for v in "${vars[@]}"; do envs+=(-e "$v"); done
      podman exec -d "${envs[@]}" -e DISPLAY="$display" -e DBUS_SESSION_BUS_ADDRESS=unix:path=/tmp/bus \
        -e LD_LIBRARY_PATH=/opt/chain -e LP_NUM_THREADS=2 "$container" \
        sh -c "echo \$\$ > /work/app.pid; exec nice -n 15 $bin --user-data=/work/$rel > /work/app.log 2>&1" ;;
  esac
  for _ in $(seq 1 150); do (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null && break; sleep 0.2; done
  (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null || { tail -20 "$work/app.log" >&2; die "le canal $port ne répond pas"; }
  echo "app : pid $(cat "$work/app.pid") ($kind), profil $profile, journal $work/app.log"
}

stop_app() {
  python3 "$here/../ask.py" "$1" '{"op":"quit"}' >/dev/null 2>&1
  sleep 1.5
  local pid; pid="$(cat "$work/app.pid" 2>/dev/null)" || return 0
  case "$kind" in
    kwin) kill "$pid" 2>/dev/null ;;
    xvfb) podman exec "$container" kill "$pid" 2>/dev/null ;;
  esac
  rm -f "$work/app.pid"
}

case "$cmd" in
  up)
    kind="${1:?kwin | xvfb}"; port="${2:?port}"; shift 2
    work="$(work_of "$port")"
    case "$kind" in kwin) up_kwin "$port" "$@" ;; xvfb) up_xvfb "$port" "$@" ;; *) die "environnement inconnu : $kind" ;; esac ;;
  app) port="${1:?port}"; shift; load_env "$port"; launch_app "$port" "$@" ;;
  ask) port="${1:?port}"; shift; python3 "$here/../ask.py" "$port" "$@" ;;
  x) port="${1:?port}"; shift; load_env "$port"; in_session "$@" ;;
  shot)
    port="${1:?port}"; out="${2:?fichier.png}"; load_env "$port"
    case "$kind" in
      # spectacle DANS la session imbriquée : l'écran du KWin virtuel (fenêtres X11 comprises).
      kwin) ( unset DISPLAY; WAYLAND_DISPLAY="$sock" DBUS_SESSION_BUS_ADDRESS="$bus" spectacle -b -n -f -o "$out" >/dev/null 2>&1 ) ;;
      xvfb) podman exec -e DISPLAY="$display" "$container" import -window root /work/shot.png && mv "$work/shot.png" "$out" ;;
    esac
    [ -s "$out" ] && echo "$out" ;;
  stop-app) port="${1:?port}"; load_env "$port"; stop_app "$port" ;;
  down)
    port="${1:?port}"; load_env "$port"; stop_app "$port"
    case "$kind" in
      kwin) kwin="$(cat "$work/kwin.pid" 2>/dev/null)" && kill -- -"$kwin" 2>/dev/null
            rm -f "$XDG_RUNTIME_DIR/$sock" "$XDG_RUNTIME_DIR/$sock.lock" ;;
      xvfb) podman rm -f "$container" >/dev/null 2>&1 ;;
    esac
    rm -f "$work/env"; echo "session $port fermée" ;;
  *) sed -n '2,27p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
