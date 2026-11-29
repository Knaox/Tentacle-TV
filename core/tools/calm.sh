#!/bin/sh
# Lance une MESURE sous le verrou de calme du chantier : une seule mesure à la
# fois sur le Mac, et pendant elle aucune commande lourde ne démarre
# (`core/tools/heavy.sh` attend la fin de la mesure).
#
#   core/tools/calm.sh ui/bench/serie.sh
#   core/tools/calm.sh node ui/bench/desktop/breakdown.mjs
#
# Pourquoi : le banc juge par des médianes (démarrage, défilement, mémoire). Une
# compilation à côté change ces chiffres plus que le correctif qu'on mesure.
#
# Ce que fait le script, dans l'ordre :
#   0. écran VERROUILLÉ : il abandonne tout de suite (code 75) — le bureau ne
#      dessine rien écran verrouillé, une mesure de rendu y « réussit » avec des
#      zéros. `CALM_SCREEN=0` pour une mesure qui ne dessine rien ;
#   0 bis. l'ÉQUITÉ : si des commandes lourdes attendent une place et qu'une mesure
#      vient de finir (moins de CALM_GAP secondes, 600 par défaut), il les laisse
#      passer d'abord, SANS tenir le verrou — deux séries enchaînées n'affament
#      plus la file lourde (vécu le 14/11 : 18 secondes entre deux séries de 20 min) ;
#   1. il prend le verrou (`mkdir`, atomique) — une autre mesure en cours : il attend ;
#   2. il attend le CALME : plus aucune place lourde occupée, pas d'émulateur, et
#      une charge retombée sous CALM_LOAD (5 par défaut) ;
#   3. il lance la commande, puis rend le verrou, même en échec.
# Au-delà de CALM_WAIT_MAX secondes d'attente (1 200 par défaut) il ABANDONNE avec
# le code 75, sans rien mesurer : une mesure prise sous charge est fausse.
#
# Une construction native (`native-build.lock`) ne compte PLUS par son seul verrou
# (14/11, vécu deux fois) : son `cargo build` passe par `heavy.sh`, qui attend la
# fin de la mesure — la mesure attendait la construction, la construction
# attendait la mesure, et tout le monde s'arrêtait jusqu'à l'abandon. Ce qu'elle
# fait de lourd se voit par sa place lourde ; le reste, par la charge.
#
# Tout ce qui COMPILE se fait AVANT, par `heavy.sh` : ici on ne fait que mesurer.
# Une mesure tient le verrou vingt minutes au plus — les autres sessions attendent.
set -u
# CALM_ROOT : pour les essais de ce script seulement.
root="${CALM_ROOT:-$HOME/.cache/tentacle-coeur}"
lock="$root/calm.lock"
max_load="${CALM_LOAD:-5}"
max_wait="${CALM_WAIT_MAX:-1200}"
gap="${CALM_GAP:-600}"
last="$root/calm.last"

if [ "$#" -eq 0 ]; then
  echo "usage : core/tools/calm.sh <commande de mesure> [arguments…]" >&2
  exit 2
fi

alive() { kill -0 "$1" 2>/dev/null; }
give_up() {
  echo "calme : $1 après ${waited} s — abandon, rien n'a été mesuré (code 75)." >&2
  exit 75
}

# 0. L'écran. `ioreg` ne porte la clé que lorsque la session est verrouillée.
waited=0
if [ "${CALM_SCREEN:-1}" != "0" ] && ioreg -n Root -d1 2>/dev/null | grep -q '"CGSSessionScreenIsLocked" *= *Yes'; then
  give_up "l'écran est verrouillé (rien ne se dessine)"
fi

mkdir -p "$root"
held=""
trap '[ -n "$held" ] && { rm -f "$lock/owner"; rmdir "$lock" 2>/dev/null; touch "$last"; }' EXIT
trap 'exit 130' INT TERM

# 0 bis. L'équité : une mesure vient de finir et la file lourde attend — elle passe d'abord.
# Un ticket de `heavy.sh` est un dossier `queue/<secondes>-<pid>`, retiré dès que sa place est prise.
queue_waiting() {
  for t in "$root"/heavy/queue/*; do
    [ -d "$t" ] || continue
    pid="$(basename "$t" | sed 's/.*-0*//')"
    [ -n "$pid" ] && alive "$pid" && return 0
  done
  return 1
}
said=""
while [ -f "$last" ] && queue_waiting; do
  age=$(( $(date +%s) - $(stat -f %m "$last" 2>/dev/null || echo 0) ))
  [ "$age" -ge "$gap" ] && break
  [ -z "$said" ] && echo "calme : une mesure vient de finir et des commandes lourdes attendent — je les laisse passer (au plus $((gap - age)) s)." >&2
  said=1
  sleep 10
  waited=$((waited + 10))
  [ "$waited" -ge "$max_wait" ] && give_up "la file lourde attend toujours"
done

# 1. Le verrou.
while ! mkdir "$lock" 2>/dev/null; do
  pid="$(cut -d' ' -f1 "$lock/owner" 2>/dev/null || true)"
  if [ -n "$pid" ] && ! alive "$pid"; then
    rm -f "$lock/owner"
    rmdir "$lock" 2>/dev/null
    continue
  fi
  if [ -z "$pid" ] && [ -n "$(find "$lock" -maxdepth 0 -mmin +1 2>/dev/null)" ]; then
    rmdir "$lock" 2>/dev/null
    continue
  fi
  [ "$waited" -eq 0 ] && echo "calme : une autre mesure tient le verrou ($(cat "$lock/owner" 2>/dev/null)) — j'attends." >&2
  sleep 5
  waited=$((waited + 5))
  [ "$waited" -ge "$max_wait" ] && give_up "le verrou est toujours pris"
done
held=1
echo "$$ $(date +%H:%M:%S) $PWD $*" > "$lock/owner"

# 2. Le calme.
busy() {
  for s in "$root"/heavy/slot-*; do
    [ -d "$s" ] || continue
    pid="$(cut -d' ' -f1 "$s/owner" 2>/dev/null || true)"
    if [ -n "$pid" ] && alive "$pid"; then
      echo "commande lourde en cours"
      return 0
    fi
  done
  [ -d "$root/emulator.lock" ] && { echo "émulateur allumé"; return 0; }
  load="$(LC_ALL=C uptime | sed 's/.*load averages*: *//' | tr -d ',' | awk '{print $1}')"
  if ! awk -v l="$load" -v m="$max_load" 'BEGIN { exit !(l + 0 <= m + 0) }'; then
    echo "charge à $load (au-dessus de $max_load)"
    return 0
  fi
  return 1
}
said=""
while why="$(busy)"; do
  [ "$said" != "$why" ] && echo "calme : $why — j'attends." >&2
  said="$why"
  sleep 10
  waited=$((waited + 10))
  [ "$waited" -ge "$max_wait" ] && give_up "le Mac n'est pas au calme ($why)"
done
[ "$waited" -gt 0 ] && echo "calme : obtenu après ${waited} s." >&2

# 3. La mesure.
"$@"
exit $?
