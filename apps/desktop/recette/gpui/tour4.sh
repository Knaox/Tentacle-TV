#!/bin/sh
# Quatrième tour de `recette` (une fenêtre de calme) : D-5 (repères de l'aperçu), D-7 et bibliothèque (instantané,
# rafales gardées), puis les animations image par image contre CEF (D-1, D-16, D-17 sur maquette), sombre puis clair.
set -u
head="${1:-?}"
cd "$(dirname "$0")/../../../.."
echo "== aperçu, repères (serveur)"; node apps/desktop/recette/gpui/preview.mjs --marks 6 --mode serveur
echo "== instantané"; node apps/desktop/recette/gpui/instant.mjs --repeat 5 --scenes fiche,bibliotheque --keep 1 --head "$head"
echo "== animations sombre"; node apps/desktop/recette/gpui/anim.mjs --variant sombre-sans-verre --head "$head"
echo "== animations clair"; node apps/desktop/recette/gpui/anim.mjs --variant clair-sans-verre --head "$head" --scenes survol-affiche,banniere-suivante,menu-compte,menu-colonne,palette,pour-vous-banniere
echo "== fin"
