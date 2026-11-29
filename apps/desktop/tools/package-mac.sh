#!/usr/bin/env bash
# L'app macOS du bureau GPUI — RENVOI : l'empaquetage vit dans `apps/desktop/packaging/macos/package.sh`
# depuis le 29/11/2026 (Apple Silicon, Intel, universel ; signature de livraison). Gardé pour les
# bancs qui l'appellent : mêmes variables (TENTACLE_DIST, TENTACLE_LIBMPV_DIR, TENTACLE_PACKAGE_VERSION,
# TENTACLE_UPDATE_*), même dossier de sortie par défaut qu'avant.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
export TENTACLE_DIST="${TENTACLE_DIST:-$HOME/.cache/tentacle-coeur/dist/bureau-gpui}"
exec bash "$here/../packaging/macos/package.sh" "$@"
