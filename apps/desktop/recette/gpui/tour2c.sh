#!/bin/sh
# Suite des mesures du deuxième tour (une fenêtre de calme) : départ de l'aperçu par les repères, planches visuelles
# de l'ouverture d'un profil et de la bibliothèque (rafales gardées), trickplay (serveur, direct, Jellyfin sans
# authentification héritée), bande-annonce d'un épisode (D-11).
set -u
head="${1:-?}"
cd "$(dirname "$0")/../../../.."
echo "== aperçu, repères (serveur)"; node apps/desktop/recette/gpui/preview.mjs --marks 6 --mode serveur
echo "== planches"; node apps/desktop/recette/gpui/instant.mjs --repeat 2 --scenes profil,bibliotheque --keep 1 --head "$head"
echo "== trickplay"; node apps/desktop/recette/gpui/trickplay.mjs --modes serveur,direct,direct-5861
echo "== d11"; node apps/desktop/recette/gpui/behaviours.mjs --mode serveur --only d11
echo "== fin"
