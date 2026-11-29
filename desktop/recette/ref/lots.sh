#!/bin/bash
# Joue des lots de la référence l'un après l'autre (4 variantes), et annonce chacun dans `recette/pret.txt`
# avec le nombre d'états manqués. Usage : lots.sh "<titre>|<lots>|<options de run.mjs>" …
here="$(cd "$(dirname "$0")" && pwd)"
notes="/Users/damienrouge/Desktop/Projet - local/Tentacle-Coeur/.claude/coeur/refonte/vague4b/recette"
ref="$HOME/.cache/tentacle-coeur/reference/cef-0660079d1"
log="$HOME/.cache/tentacle-coeur/recette/v4/lots.log"
for spec in "$@"; do
  IFS='|' read -r title lots options <<< "$spec"
  until ! [ -d "$HOME/.cache/tentacle-coeur/cef-ref.lock" ]; do sleep 5; done
  # shellcheck disable=SC2086
  node "$here/run.mjs" --lot "$lots" $options > "$log.$lots" 2>&1
  code=$?
  missed=$(grep -c "MANQUÉ" "$log.$lots")
  failed=$(grep -c "ÉCHEC\|ARRÊT" "$log.$lots")
  routes=$(grep -c "^[0-9:]* sombre-sans-verre " "$log.$lots")
  node "$here/make-index.mjs" > /dev/null 2>&1
  echo "$(date +%H:%M) $title — $routes routes, 4 variantes ; états manqués : $missed, échecs : $failed (code $code) — $ref/ (INDEX.md)" >> "$notes/pret.txt"
  echo "FIN $lots : routes $routes, manqués $missed, échecs $failed, code $code"
  grep "MANQUÉ\|ÉCHEC\|ARRÊT\|premier plan" "$log.$lots" | cut -c1-120 | sort -k2 | uniq -c -f1 | head -30
done
