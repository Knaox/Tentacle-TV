#!/usr/bin/env bash
# Les licences d'un paquet Windows ou Linux : celle de Tentacle (AGPL + exceptions), les textes
# des licences tierces de la chaîne de lecture (LGPL 2.1 et 3.0 : mpv, FFmpeg — textes du dépôt,
# `packages/shared/src/licenses/texts/`), et la liste des crates Rust LIÉES pour cette cible
# (`cargo tree`, licence et dépôt de chacune). macOS a la sienne (`macos/licenses.sh`).
# Usage : licenses.sh <dossier de sortie> <cible Rust> <nom de la plateforme>
set -euo pipefail
out="$1"; triple="$2"; label="$3"
root="$(cd "$(dirname "$0")/../../../.." && pwd)"
texts="$root/packages/shared/src/licenses/texts"
rm -rf "$out" && mkdir -p "$out"
cp "$root/LICENSE" "$out/LICENSE"
cp "$root/LICENSE-EXCEPTIONS" "$out/LICENSE-EXCEPTIONS"
# Les images EMBARQUÉES dans l'exécutable (pas des crates : absentes de RUST-CRATES.txt) — icônes
# Phosphor du kit, drapeaux de country-flag-icons ; MIT, dont la notice accompagne chaque copie.
cp "$root/apps/desktop/crates/tentacle-gpui-kit/assets/icons/LICENSE-phosphor.txt" "$out/Phosphor.txt"
cp "$root/apps/desktop/crates/tentacle-gpui-admin/assets/flags/LICENSE.txt" "$out/country-flag-icons.txt"
for id in LGPL-2.1 LGPL-3.0 MIT Apache-2.0 BSD-3-Clause Zlib Unicode-3.0 MPL-2.0 ISC; do
  [[ -f "$texts/$id.txt" ]] && cp "$texts/$id.txt" "$out/$id.txt"
done
printf '%s\n' "Bibliothèques tierces de Tentacle TV (bureau, $label)." \
  "libmpv (mpv) et FFmpeg sont en LGPL, sans composant GPL ni nonfree, en bibliothèques" \
  "DYNAMIQUES livrées à côté de l'exécutable : on peut les remplacer par une version modifiée." \
  "Images embarquées : Phosphor.txt (icônes), country-flag-icons.txt (drapeaux) — MIT." \
  "Source de Tentacle et des scripts de construction : https://github.com/Knaox/Tentacle-TV" \
  "(au tag de la version). Crates Rust liées : RUST-CRATES.txt." >"$out/LISEZMOI.txt"
(cd "$root" && cargo tree --manifest-path apps/desktop/Cargo.toml -p tentacle-gpui -e normal --target "$triple" --locked --prefix none \
    -f '{p} — {l} — {r}') | sed 's/ (\*)$//; s/ (proc-macro)//' | grep -v "^tentacle-" | sort -u |
  sed -E 's#\(/[^)]*/(apps/desktop/vendor/[^)]*)\)#(\1)#' >"$out/crates.tmp"
{ echo "Crates Rust liées dans l’exécutable ($(wc -l <"$out/crates.tmp" | tr -d ' ')) :"; echo; cat "$out/crates.tmp"; } \
  >"$out/RUST-CRATES.txt"
rm -f "$out/crates.tmp"
