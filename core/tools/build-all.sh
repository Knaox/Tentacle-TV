#!/bin/sh
# Construit le cœur pour TOUTES les cibles : la preuve qu'une montée de la
# chaîne Rust ou d'une dépendance n'en casse aucune.
#
#   core/tools/build-all.sh
set -eu
cd "$(dirname "$0")/../.."
sh core/tools/build-apple.sh
sh core/tools/build-android.sh
sh core/tools/build-wasm.sh
echo "cœur : toutes les cibles construites."
