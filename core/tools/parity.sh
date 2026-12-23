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

# Une garde qui ne lit rien ne garde rien : sans essai trouvé, c'est un échec, pas un succès.
if [ -z "$(git ls-files '*.parity.test.ts')" ]; then
  echo "parité : aucun *.parity.test.ts suivi par git." >&2
  exit 1
fi

# Un paquet par ligne : « dossier-du-paquet fichier fichier… ».
git ls-files '*.parity.test.ts' | awk -F/ '
  { package = $1 "/" $2; file = $0; sub("^" package "/", "", file); files[package] = files[package] " " file }
  END { for (package in files) print package files[package] }
' | sort | {
  # Tous les paquets, même après un échec : un relevé entier plutôt que le premier défaut.
  failed=0
  while read -r package files; do
    echo "parité — $package"
    # `< /dev/null` : vitest lirait sinon la suite de la liste sur l'entrée de la boucle.
    # La liste se découpe volontairement en arguments.
    # shellcheck disable=SC2086
    pnpm --dir "$package" exec vitest run $files < /dev/null || failed=1
  done
  exit "$failed"
}
