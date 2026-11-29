#!/usr/bin/env bash
# Lance UN outil de construction (éditeur de liens, compilateur C, pkg-config, dlltool…) DANS un
# conteneur, sur les MÊMES chemins que le Mac : Rust compile sur le Mac (la VM colima de 6 Go ne
# tient pas la compilation de l'app — relevé de `plateformes`), seuls les liens et quelques
# fichiers C passent par le conteneur. Seul le dossier personnel est monté (colima ne voit que
# lui) : l'appelant met `TMPDIR` dessous (fichiers de réponse de rustc, sorties de `cc`).
#   TENTACLE_CROSS_IMAGE=<image> cross/tool.sh <outil> [arguments…]
set -euo pipefail
image="${TENTACLE_CROSS_IMAGE:?image du conteneur}"
case "$PWD" in "$HOME"/*) ;; *) echo "cross/tool.sh : dossier hors de \$HOME ($PWD)" >&2; exit 2 ;; esac
env_args=()
for name in PKG_CONFIG_LIBDIR PKG_CONFIG_SYSROOT_DIR PKG_CONFIG_PATH; do
  [[ -n "${!name:-}" ]] && env_args+=(-e "$name=${!name}")
done
exec docker run --rm -i --network none -v "$HOME:$HOME" ${env_args[@]+"${env_args[@]}"} -w "$PWD" "$image" "$@"
