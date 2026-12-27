#!/usr/bin/env bash
# Les trois paquets de gestionnaire (`deb.sh`, `rpm.sh`, `pacman.sh`) EN MÊME TEMPS, d'après un AppDir déjà construit. Chacun
# compresse sur un cœur, dans son propre arbre : l'un après l'autre, 3 min 15 au paquet de la 1.60.1 ; ensemble, le plus long.
# Le journal de chacun s'affiche d'un bloc, dans l'ordre ; un seul refus arrête tout, APRÈS que les trois ont parlé.
#
# Usage : packages.sh <AppDir> <version X.Y.Z> <dossier de sortie>
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
[[ $# == 3 ]] || { echo "usage : packages.sh <AppDir> <version> <dossier de sortie>" >&2; exit 2; }
logs="$(mktemp -d)"
trap 'rm -rf "$logs"' EXIT
kinds=(deb rpm pacman)
pids=()
for kind in "${kinds[@]}"; do
  bash "$here/$kind.sh" "$@" >"$logs/$kind" 2>&1 &
  pids+=("$!")
done
failed=()
for i in "${!kinds[@]}"; do
  wait "${pids[$i]}" || failed+=("${kinds[$i]}")
  printf '\n== %s\n' "${kinds[$i]}"
  cat "$logs/${kinds[$i]}"
done
[[ ${#failed[@]} == 0 ]] || { echo "paquet refusé : ${failed[*]}" >&2; exit 1; }
