# shellcheck shell=bash
# Les OUTILS du banc des mises à jour sous Linux (sourcé par `linux.sh`) : le KWin VIRTUEL (rien ne
# paraît sur la session de l'utilisateur), le serveur du flux en boucle locale, l'app lancée dans
# un profil JETABLE, la lecture de ce que le pilote écrit (`<profil>/update/view.json`) et le dépôt
# d'un geste (`act.json`) — le banc par fichiers de `tentacle-gpui-shell` `update/bench_files.rs`,
# actif seulement face à un flux en boucle locale.
#
# Ce banc n'EFFACE rien : chaque parcours naît dans un dossier neuf (`mktemp`), les copies sont des
# clones (`cp --reflink=auto`). Le ménage de `<banc>/run/` reste un geste de l'utilisateur.

kwin_start() {
  local kwin="$bench/kwin" i
  mkdir -p "$kwin"/{config,cache,data,state}
  # Sans méthode de saisie : plasma-keyboard réveillerait des portails branchés sur la VRAIE session.
  printf '[Wayland]\nInputMethod[$e]=\nVirtualKeyboardEnabled=false\n[Compositing]\nAnimationSpeed=0\n' >"$kwin/config/kwinrc"
  : >"$kwin/dbus-addr"
  ( unset DISPLAY WAYLAND_SOCKET
    export WAYLAND_DISPLAY="$sock" XDG_CONFIG_HOME="$kwin/config" XDG_CACHE_HOME="$kwin/cache" \
      XDG_DATA_HOME="$kwin/data" XDG_STATE_HOME="$kwin/state"
    setsid dbus-run-session -- bash -c "echo \$DBUS_SESSION_BUS_ADDRESS > '$kwin/dbus-addr'; unset WAYLAND_DISPLAY; exec kwin_wayland --virtual --socket $sock --width 1920 --height 1200 --no-lockscreen --no-global-shortcuts --no-kactivities" \
      >"$kwin/kwin.log" 2>&1 </dev/null &
    echo $! >"$kwin/kwin.pid" )
  for i in $(seq 1 100); do
    [[ -S "$XDG_RUNTIME_DIR/$sock" && -s "$kwin/dbus-addr" ]] && return 0
    sleep 0.1
  done
  echo "le KWin virtuel n'a pas démarré ($kwin/kwin.log)" >&2
  return 1
}

kwin_stop() {
  local pid
  pid="$(cat "$bench/kwin/kwin.pid" 2>/dev/null || true)"
  [[ -n "$pid" ]] && kill -- -"$pid" 2>/dev/null || true
  sleep 0.3
  # Un KWin resté là (groupe déjà parti) : reconnu par SA ligne de commande, lue dans /proc — jamais
  # `pkill -f`, qui tuerait aussi le shell dont la commande cite ce motif.
  for pid in $(pgrep -x kwin_wayland || true); do
    if tr '\0' ' ' <"/proc/$pid/cmdline" 2>/dev/null | grep -q -- "--socket $sock "; then kill "$pid" 2>/dev/null || true; fi
  done
}

# L'environnement d'un programme du banc : le KWin virtuel et son bus, aucun X11, aucun son.
bench_env() {
  env -u DISPLAY -u WAYLAND_SOCKET WAYLAND_DISPLAY="$sock" XDG_SESSION_TYPE=wayland \
    DBUS_SESSION_BUS_ADDRESS="$(cat "$bench/kwin/dbus-addr")" \
    PULSE_SERVER=unix:/nonexistent TENTACLE_MUTE=1 TENTACLE_VAULT="${bench_vault:-memory}" "$@"
}

serve_start() { # <dossier>
  local i
  ( cd "$1" && exec python3 -m http.server "$port" --bind 127.0.0.1 ) >"$logs/http.log" 2>&1 &
  echo $! >"$bench/http.pid"
  for i in $(seq 1 50); do
    python3 -c "import socket; socket.create_connection(('127.0.0.1', $port), 0.2)" 2>/dev/null && return 0
    sleep 0.1
  done
  echo "le serveur du flux n'écoute pas sur 127.0.0.1:$port" >&2
  return 1
}

serve_stop() {
  local pid
  pid="$(cat "$bench/http.pid" 2>/dev/null || true)"
  [[ -n "$pid" ]] && kill "$pid" 2>/dev/null || true
  : >"$bench/http.pid"
}

# L'app INSTALLÉE du parcours, dans son profil jetable ; en arrière-plan (elle ne prend jamais le focus).
app_start() {
  ( cd "$run" && bench_env TENTACLE_BENCH_PORT="$bench_port" \
      "$install/$appimage_name" --background "--user-data=$profile" >>"$logs/app.log" 2>&1 </dev/null & )
}

app_pids() { pgrep -f -- "--user-data=$profile" || true; }
app_gone() { [[ -z "$(app_pids)" ]]; }

app_stop() {
  local pids
  pids="$(app_pids)"
  # shellcheck disable=SC2086
  [[ -z "$pids" ]] || kill -TERM $pids 2>/dev/null || true
  if ! wait_until 10 "plus aucune app du parcours" app_gone >/dev/null; then
    pids="$(app_pids)"
    # shellcheck disable=SC2086
    [[ -z "$pids" ]] || kill -KILL $pids 2>/dev/null || true
  fi
  pkill -f -- "$profile/update/tentacle-update" 2>/dev/null || true
}

# Un champ de la vue du moteur (`view.json`), ou vide.
view() { # <champ>
  python3 -c '
import json, sys
value = json.load(open(sys.argv[1])).get(sys.argv[2], "")
print(json.dumps(value) if isinstance(value, (dict, list, bool)) else value)
' "$profile/update/view.json" "$1" 2>/dev/null || true
}

# Dépose un geste, joué par le pilote comme un clic (`AppUpdateAction`).
act() { # <json>
  printf '%s' "$1" >"$profile/update/act.json.tmp" && mv "$profile/update/act.json.tmp" "$profile/update/act.json"
}

wait_until() { # <secondes> <ce qu'on attend> <commande…>
  local limit="$1" what="$2" i
  shift 2
  for i in $(seq 1 $((limit * 5))); do
    if "$@" 2>/dev/null; then return 0; fi
    sleep 0.2
  done
  echo "    (attendu en vain, ${limit} s : $what)"
  return 1
}

view_is() { [[ "$(view "$1")" == "$2" ]]; }
# <secondes> <champ> <valeur>
wait_view() { wait_until "$1" "vue : $2 = $3" view_is "$2" "$3" || { echo "    (lu : $2 = $(view "$2"))"; return 1; }; }

# L'adresse où l'app se trouve (canal de banc).
bench_route() {
  python3 "$root/apps/desktop/bench/ask.py" "$bench_port" '{"op":"state"}' 2>/dev/null \
    | python3 -c 'import json, sys; print(json.load(sys.stdin).get("route", ""))' 2>/dev/null || true
}

# Le VRAI clic sur « Mettre à jour » (canal de banc) : le bouton est ancré en bas à droite de la fenêtre.
click_update() {
  python3 -c '
import json, socket, sys
with socket.create_connection(("127.0.0.1", int(sys.argv[1])), timeout=30) as channel:
    stream = channel.makefile("rw")
    def ask(**request):
        stream.write(json.dumps(request) + "\n"); stream.flush()
        return json.loads(stream.readline())
    window = ask(op="state")["window"]
    x, y = window["width"] - 91, window["height"] - 88
    print(window, x, y, ask(op="pointer", x=x, y=y), ask(op="click", x=x, y=y))
' "$bench_port" >"$logs/clic.txt" 2>&1 || true
}

sha_of() { sha256sum "$1" | cut -d' ' -f1; }

# Une capture de l'écran du KWin VIRTUEL (jamais celui de l'utilisateur).
shot() { # <nom>
  bench_env spectacle -b -n -f -o "$logs/$1.png" >/dev/null 2>&1 || echo "    (capture impossible : $1)"
}

ok=0 failed=0
check() { # <libellé> <commande…>
  local label="$1"
  shift
  if "$@"; then
    ok=$((ok + 1)); echo "  ok     $label" | tee -a "$results"
  else
    failed=$((failed + 1)); echo "  ÉCHEC  $label" | tee -a "$results"
  fi
}
