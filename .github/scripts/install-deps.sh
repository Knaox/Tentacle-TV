#!/usr/bin/env bash
# L'installation des dépendances du dépôt, en CI : le lockfile figé, et une seconde chance.
#
# POURQUOI. Cache de pnpm vide, `node-linker=hoisted` range les paquets PENDANT qu'il les télécharge, et ses copies
# imbriquées se marchent parfois dessus : « ERR_PNPM_ENOENT … rename _tmp_… » sous `@react-native/codegen` (14/12, puis
# l'envoi Android de la 1.50.0, le 27/12). Un job tombé ne garde pas son cache : le suivant repartait à froid, au même tirage.
# Au second passage tout est déjà dans le magasin, rien ne se télécharge plus, et cette course n'a jamais été vue.
#
# Une vraie faute (un lockfile en retard sur un manifeste) échoue deux fois, donc échoue.
set -euo pipefail
cd "$(dirname "$0")/../.."
pnpm install --frozen-lockfile && exit 0
echo "::warning::pnpm install a échoué ; on recommence de zéro, les paquets déjà téléchargés."
rm -rf node_modules apps/*/node_modules packages/*/node_modules
pnpm install --frozen-lockfile
