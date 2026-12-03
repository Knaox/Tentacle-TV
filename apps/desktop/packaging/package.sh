#!/usr/bin/env bash
# `pnpm build:desktop` : le paquet de livraison du bureau GPUI pour le système HÔTE, hors du dépôt
# (`~/.cache/tentacle-desktop/dist/…`). macOS : `Tentacle.app` + zip (Apple Silicon ; Intel par
# TENTACLE_ARCH=x86_64, universel par TENTACLE_ARCH=universal) ; Windows : dossier et disposition
# MSIX ; Linux : AppDir et AppImage (la chaîne de lecture d'abord : `linux/chain.sh`). Chaque script dit ses variables.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
case "$(uname -s)" in
  Darwin) exec bash "$here/macos/package.sh" "$@" ;;
  MINGW* | MSYS* | CYGWIN*) exec bash "$here/windows/package.sh" "$@" ;;
  Linux) exec bash "$here/linux/package.sh" "$@" ;;
  *) echo "système non pris en charge : $(uname -s)" >&2; exit 2 ;;
esac
