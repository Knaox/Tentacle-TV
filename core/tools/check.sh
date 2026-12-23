#!/bin/sh
# Le CONTRÔLE du cœur — à passer avant chaque commit qui touche au Rust.
#
#   core/tools/check.sh          # format, clippy (natif et wasm), tests, table des capacités, parité
#   core/tools/check.sh --deps   # en plus : âge des dépendances changées, avis de sécurité
#
# Ciblé sur le MOTEUR : les trois crates de `core/crates/` (les `default-members`
# de l'espace de travail). L'interface Dioxus (`ui/crates/`) a son contrôle à
# elle, `ui/tools/check-ui.sh` : celui-ci ne compile jamais Dioxus.
#
# La parité se contrôle des DEUX côtés : `cargo test` relit les cas communs de
# core/parity/, `parity.sh` vérifie que le TypeScript d'origine les rend
# toujours. Après une retouche du TypeScript : PARITY_WRITE=1 core/tools/parity.sh.
set -eu
cd "$(dirname "$0")/../.."
. core/tools/env.sh

# Tout message du cœur s'écrit ET se relit (un client Rust hors du processus du moteur). Une
# dérivation qui manque — un type arrivé par une fusion — se pose par l'outil, jamais à la main.
node core/tools/wire-derives.mjs --check >/dev/null
# Aucune trace d'extension dans le cœur ni le bureau (F-13) : une fonction se lit sur le CONTRAT déclaré, un nom
# d'extension vient de SON manifeste (`apps/desktop/tools/extension-traces-check.mjs`, sa liste des noms qui traversent).
node apps/desktop/tools/extension-traces-check.mjs
cargo fmt -p tentacle-core -p tentacle-core-native -p tentacle-core-wasm --check
# Sans `-p` ni `--workspace` : les `default-members`, le moteur seul.
cargo clippy --all-targets --locked -- -D warnings
cargo clippy -p tentacle-core-wasm --target wasm32-unknown-unknown --locked -- -D warnings
# L'habit web tel que le web Dioxus le prend (sans les fonctions JavaScript exportées).
cargo clippy -p tentacle-core-wasm --no-default-features --target wasm32-unknown-unknown --locked -- -D warnings
cargo test --locked
# Le bureau GPUI lie le moteur avec `serde_json/preserve_order` (GPUI l'active, cargo unifie les
# fonctions par binaire) : `serde_json::Map` y garde l'ordre d'insertion au lieu de trier. Le
# moteur doit rendre les MÊMES réponses dans les deux modes — toute sa suite se rejoue donc ainsi.
cargo test -p tentacle-core --features serde_json/preserve_order --locked
node core/tools/gen-capabilities.mjs --check
sh core/tools/parity.sh
# Une règle branchée sur le cœur n'a plus de copie TypeScript chez les clients.
node core/tools/retired-ts-check.mjs
# Les types TypeScript générés par les tests doivent être ceux du dépôt : rien
# de modifié sans être indexé, et aucun fichier NON SUIVI (un type nouveau
# dont le fichier n'a pas été ajouté). Ce qui est indexé (`git add`) passe.
pending="$(git status --porcelain -- packages/core/src/generated | grep -v '^[MADRC]  ' || true)"
if [ -n "$pending" ]; then
  echo "packages/core/src/generated a changé : git add les types régénérés, et les commiter avec le Rust qui les change." >&2
  echo "$pending" >&2
  exit 1
fi
# Deux types générés de même nom s'écrasent ; un fichier que plus aucun type ne produit reste.
node core/tools/generated-check.mjs

# Les types générés doivent rester LISIBLES par la porte TypeScript : une forme de réponse nouvelle
# (une variante sans charge, par exemple) passe tous les tests Rust et casse `ask` chez les clients.
pnpm --filter @tentacle-tv/core typecheck

if [ "${1:-}" = "--deps" ]; then
  node core/tools/crate-age.mjs --changed
  if command -v cargo-audit >/dev/null 2>&1; then
    cargo audit
  else
    echo "cargo-audit absent : avis de sécurité non contrôlés (cargo install cargo-audit --locked)." >&2
  fi
fi
echo "cœur : contrôle passé."
