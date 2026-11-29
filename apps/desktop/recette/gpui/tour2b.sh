#!/bin/sh
# Reprise des mesures du deuxième tour qui avaient échoué (repères de l'aperçu collés, retour du lecteur).
set -u
cd "$(dirname "$0")/../../../.."
echo "== aperçu, repères (serveur)"; node apps/desktop/recette/gpui/preview.mjs --marks 6 --mode serveur
echo "== lecteur (serveur)"; node apps/desktop/recette/gpui/player-open.mjs --repeat 4 --mode serveur
echo "== lecteur (direct)"; node apps/desktop/recette/gpui/player-open.mjs --repeat 4 --mode direct
echo "== fin"
