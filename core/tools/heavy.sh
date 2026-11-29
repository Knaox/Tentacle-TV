#!/bin/sh
# Lance une commande LOURDE sous le sémaphore du chantier : au plus HEAVY_SLOTS
# en même temps sur le Mac, toutes sessions confondues.
#
#   core/tools/heavy.sh core/tools/check.sh
#   core/tools/heavy.sh cargo test -p tentacle-core playback::
#   core/tools/heavy.sh pnpm --filter @tentacle-tv/mobile test
#
# Pourquoi : le 13/11, huit sessions qui compilaient ensemble ont tenu la machine
# (10 cœurs, 24 Go) à une charge de 50 à 80 ; un contrôle de 3 min en prenait 40
# à 80, et aucune session n'a pu finir le sien. Une file d'attente coûte moins.
#
# « Lourd » = cargo (build, test, clippy, check), un `check.sh`, un `build-*.sh`,
# `dx build`, `tsc`/`typecheck` d'un paquet entier, vitest/jest, `pnpm build:*`.
# Lire, écrire, `git`, `rg`, un `node` court : jamais par ici.
#
# ÉQUITABLE (14/11, relevé de socle-ui : une attente a perdu six libérations de
# suite) : chaque arrivée prend un TICKET (`queue/<secondes>-<pid>`), et seule la
# plus ancienne arrivée VIVANTE prend une place libre ; on repasse toutes les 2 s.
# Une place se prend par `mkdir` (atomique) ; une place ou un ticket dont le
# processus est mort (session coupée, Ctrl-C manqué) se reprend d'elle-même. Ne
# jamais imbriquer : `check.sh` ne prend pas de place lui-même, c'est l'appelant
# qui l'enveloppe.
#
# MESURE AU CALME (14/11, chantier du bureau) : tant qu'une mesure tient le verrou
# de calme (`core/tools/calm.sh`, dossier `calm.lock`), AUCUNE place ne se prend —
# une compilation à côté fausse une médiane. Les commandes déjà lancées finissent ;
# c'est la mesure qui les attend. Un verrou dont le processus est mort se lève seul.
set -u
# Défaut par machine : 3 places sur le Mac (10 cœurs, 24 Go) ; UNE sous Windows (VM de 16 Go,
# mesuré le 17/11 : un rustc à froid 5,7 Go, celui des essais du moteur 9,46 Go — deux à la fois
# saturent la VM). `HEAVY_SLOTS` l'emporte toujours.
case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*) default_slots=1 ;;
  *) default_slots=3 ;;
esac
slots="${HEAVY_SLOTS:-$default_slots}"
dir="$HOME/.cache/tentacle-coeur/heavy"
queue="$dir/queue"
mkdir -p "$queue"

if [ "$#" -eq 0 ]; then
  echo "usage : core/tools/heavy.sh <commande> [arguments…]" >&2
  exit 2
fi

ticket="$queue/$(printf '%011d-%07d' "$(date +%s)" "$$")"
mkdir "$ticket"
slot=""
trap 'rmdir "$ticket" 2>/dev/null; [ -n "$slot" ] && { rm -f "$slot/owner"; rmdir "$slot" 2>/dev/null; }' EXIT
trap 'exit 130' INT TERM

# Le pid d'un ticket est la fin de son nom.
alive() { kill -0 "$1" 2>/dev/null; }

# Une mesure au calme est-elle en cours ? Le verrou est un dossier dont `owner`
# commence par le pid de la mesure ; sans `owner` il vient d'être pris (moins
# d'une minute), sinon il est mort et on le lève.
calm="$HOME/.cache/tentacle-coeur/calm.lock"
calm_held() {
  [ -d "$calm" ] || return 1
  calm_pid="$(cut -d' ' -f1 "$calm/owner" 2>/dev/null || true)"
  if [ -n "$calm_pid" ]; then
    alive "$calm_pid" && return 0
  elif [ -z "$(find "$calm" -maxdepth 0 -mmin +1 2>/dev/null)" ]; then
    return 0
  fi
  rm -f "$calm/owner"
  rmdir "$calm" 2>/dev/null
  return 1
}

waited=0
while :; do
  # Tickets morts : on les retire, puis on lit le plus ancien.
  head=""
  for t in $(ls "$queue" 2>/dev/null | sort); do
    pid="${t##*-}"
    pid="$(echo "$pid" | sed 's/^0*//')"
    if [ -n "$pid" ] && alive "$pid"; then
      [ -z "$head" ] && head="$t"
    else
      rmdir "$queue/$t" 2>/dev/null
    fi
  done
  if [ "$queue/$head" = "$ticket" ] && ! calm_held; then
    i=1
    while [ "$i" -le "$slots" ]; do
      candidate="$dir/slot-$i"
      if mkdir "$candidate" 2>/dev/null; then
        slot="$candidate"
        echo "$$ $(date +%H:%M:%S) $PWD $*" > "$slot/owner"
        rmdir "$ticket" 2>/dev/null
        [ "$waited" -gt 0 ] && echo "heavy : place $i obtenue après ${waited} s d'attente." >&2
        "$@"
        exit $?
      fi
      # Place tenue par un processus mort : on la libère.
      owner_pid="$(cut -d' ' -f1 "$candidate/owner" 2>/dev/null || true)"
      if [ -n "$owner_pid" ] && ! alive "$owner_pid"; then
        rm -f "$candidate/owner"
        rmdir "$candidate" 2>/dev/null
        continue
      fi
      i=$((i + 1))
    done
  fi
  if [ "$waited" -eq 0 ]; then
    if [ -d "$calm" ]; then
      echo "heavy : une mesure au calme est en cours ($(cat "$calm/owner" 2>/dev/null)) — j'attends qu'elle finisse." >&2
    else
      echo "heavy : les $slots places sont prises ou d'autres attendent avant moi — j'attends (ls $dir)." >&2
    fi
  fi
  sleep 2
  waited=$((waited + 2))
done
