#!/bin/sh
# Quatrième tour, suite : les animations image par image contre CEF (D-1, D-16, D-17 sur maquette), sombre puis clair.
set -u
head="${1:-?}"
cd "$(dirname "$0")/../../../.."
echo "== animations sombre"; node apps/desktop/recette/gpui/anim.mjs --variant sombre-sans-verre --head "$head"
echo "== animations clair"; node apps/desktop/recette/gpui/anim.mjs --variant clair-sans-verre --head "$head" --scenes survol-affiche,banniere-suivante,menu-compte,menu-colonne,palette,pour-vous-banniere
echo "== fin"
