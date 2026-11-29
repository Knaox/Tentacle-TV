#!/bin/sh
# Départ de l'aperçu par les repères du kit (D-5) et bande-annonce d'un épisode (D-11), une fenêtre de calme.
set -u
cd "$(dirname "$0")/../../../.."
echo "== aperçu, repères (serveur)"; node apps/desktop/recette/gpui/preview.mjs --marks 6 --mode serveur
echo "== d11"; node apps/desktop/recette/gpui/behaviours.mjs --mode serveur --only d11
echo "== fin"
