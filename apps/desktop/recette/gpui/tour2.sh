#!/bin/sh
# Les mesures CHIFFRÉES du deuxième tour sur une tête intégrée, en UNE fenêtre de calme (à lancer par
# `core/tools/calm.sh sh apps/desktop/recette/gpui/tour2.sh <tête>`) : instantané (fiche, bibliothèque, profil),
# départ d'un aperçu (repères du kit, puis rafale système), ouverture du lecteur (trace), serveur puis direct.
set -u
head="${1:-?}"
cd "$(dirname "$0")/../../../.."
echo "== instantané (sombre)"; node apps/desktop/recette/gpui/instant.mjs --repeat 5 --head "$head"
echo "== aperçu, repères (serveur)"; node apps/desktop/recette/gpui/preview.mjs --marks 6 --mode serveur
echo "== aperçu, rafale (serveur)"; node apps/desktop/recette/gpui/preview.mjs --repeat 2 --mode serveur
echo "== lecteur (serveur)"; node apps/desktop/recette/gpui/player-open.mjs --repeat 3 --mode serveur
echo "== lecteur (direct)"; node apps/desktop/recette/gpui/player-open.mjs --repeat 3 --mode direct
echo "== fin"
