#!/bin/sh
# La PARITÉ, côté TypeScript : rejoue tous les `*.parity.test.ts` du dépôt.
# Chacun compare ce que la règle d'origine rend AUJOURD'HUI aux cas communs
# de core/parity/ — un TypeScript retouché sans ses cas échoue ici ; un Rust
# en retard échoue dans `cargo test`.
#
#   core/tools/parity.sh            # vérifie
#   PARITY_WRITE=1 core/tools/parity.sh   # réécrit les cas communs
set -eu
cd "$(dirname "$0")/../.."

# Un paquet par ligne : « dossier-du-paquet fichier fichier… ».
git ls-files '*.parity.test.ts' | awk -F/ '
  { package = $1 "/" $2; file = $0; sub("^" package "/", "", file); files[package] = files[package] " " file }
  END { for (package in files) print package files[package] }
' | sort | while read -r package files; do
  echo "parité — $package"
  # shellcheck disable=SC2086 — la liste se découpe volontairement en arguments.
  pnpm --dir "$package" exec vitest run $files
done
