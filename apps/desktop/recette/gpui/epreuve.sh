#!/bin/bash
# L'ÉPREUVE d'une tête intégrée (session `recette`, vague 4E) : rejoue la carte (serveur / direct, sombre / clair, tranches),
# les gestes, l'accueil, le trickplay et l'administration sur UN binaire de banc, dans un dossier jetable.
#
#   apps/desktop/recette/gpui/epreuve.sh <binaire> <dossier de sortie> [port=5901]
#
# Rien ne passe devant l'utilisateur (paquet agent, arrière-plan, muet) ; écran verrouillé → arrêt net (GPUI ne dessine rien).
set -u
BIN="$1"; OUT="$2"; PORT="${3:-5901}"
HERE="$(cd "$(dirname "$0")" && pwd)"
export TENTACLE_GPUI_BIN="$BIN"
mkdir -p "$OUT"
locked() { ioreg -n Root -d1 | grep -q CGSSessionScreenIsLocked; }
run() { # run <nom> <commande…> : journal par étape, arrêt si l'écran se verrouille
  locked && { echo "écran verrouillé : arrêt avant « $1 »"; exit 75; }
  echo "== $1 ($(date +%H:%M))"
  shift
  "$@" > "$OUT/$name.log" 2>&1
  echo "   code $? ; $(grep -cE '→|tranche|construit|ÉCHEC' "$OUT/$name.log") lignes"
}
LOTS=coquille,accueil,bibliotheque,fiche,listes,recherche,pour-vous,reglages,pages,octave
name=carte-serveur-sombre; run $name node "$HERE/carte.mjs" --lot $LOTS --mode serveur --themes sombre --variant sans-verre --slices --port "$PORT" --out "$OUT/$name"
name=carte-direct-sombre; run $name node "$HERE/carte.mjs" --lot $LOTS --mode direct --themes sombre --variant sans-verre --port "$PORT" --out "$OUT/$name"
name=carte-serveur-clair; run $name node "$HERE/carte.mjs" --lot $LOTS --mode serveur --themes clair --variant sans-verre --port "$PORT" --out "$OUT/$name"
name=carte-admin; run $name node "$HERE/carte.mjs" --lot admin --account Knaoxadmin --mode serveur --themes sombre --variant sans-verre --slices --port "$PORT" --out "$OUT/$name"
name=carte-admin-direct; run $name node "$HERE/carte.mjs" --lot admin --account Knaoxadmin --mode direct --themes sombre --variant sans-verre --port "$PORT" --out "$OUT/$name"
name=gestes-serveur; run $name node "$HERE/gestes.mjs" --lot barre,bibliotheque,fiche,recherche,octave --mode serveur --port "$PORT" --out "$OUT/$name"
name=gestes-direct-admin; run $name node "$HERE/gestes.mjs" --lot barre --account Knaoxadmin --mode direct --port "$PORT" --out "$OUT/$name"
name=accueil; run $name node "$HERE/accueil-gestes.mjs" --mode serveur --port "$PORT" --out "$OUT/$name"
name=trickplay; run $name node "$HERE/trickplay.mjs" --modes serveur,direct --port "$PORT" --out "$OUT/$name"
echo "fin $(date +%H:%M) — paires : $OUT/*/paires/"
