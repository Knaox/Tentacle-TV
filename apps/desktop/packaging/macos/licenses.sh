#!/usr/bin/env bash
# Les licences du paquet macOS, dans <App>/Contents/Resources/licenses :
#   - celles de la chaîne de lecture (LGPL : FFmpeg, mpv, libplacebo, fribidi ; et les autres),
#     copiées du `licenses/` de la chaîne (écrit par son script de construction), et un LISEZMOI
#     qui dit comment la refaire et la remplacer (LGPL : dylibs remplaçables de Frameworks) ;
#   - celles de Tentacle TV (AGPL-3.0-or-later, exceptions) ;
#   - la liste des crates Rust LIÉES dans l'exécutable (nom, version, licence, dépôt), tirée du
#     verrou par `cargo tree` pour la cible du paquet : rien d'écrit à la main.
# Usage : licenses.sh <dossier de sortie> <prefix de la chaîne> <arm64|x86_64>
set -euo pipefail
out="$1"; chain="$2"; arch="$3"
root="$(cd "$(dirname "$0")/../../../.." && pwd)"
case "$arch" in arm64) triple=aarch64-apple-darwin ;; *) triple=x86_64-apple-darwin ;; esac
rm -rf "$out"; mkdir -p "$out"
# SDL3 sert la coquille CEF, pas ce paquet ; le LISEZMOI de la chaîne CEF parle de CEF.
for f in "$chain/licenses"/*.txt; do
  case "$(basename "$f")" in SDL3.txt|LISEZMOI.txt) ;; *) cp "$f" "$out/" ;; esac
done
[[ "$arch" == arm64 ]] || rm -f "$out/MoltenVK.txt" "$out/Vulkan-Loader.txt" "$out/glslang.txt"
cp "$root/LICENSE" "$out/LICENSE"
cp "$root/LICENSE-EXCEPTIONS" "$out/LICENSE-EXCEPTIONS"
# Les images EMBARQUÉES dans l'exécutable (pas des crates : absentes de RUST-CRATES.txt) — icônes
# Phosphor du kit, drapeaux de country-flag-icons ; MIT, dont la notice accompagne chaque copie.
cp "$root/apps/desktop/crates/tentacle-gpui-kit/assets/icons/LICENSE-phosphor.txt" "$out/Phosphor.txt"
cp "$root/apps/desktop/crates/tentacle-gpui-admin/assets/flags/LICENSE.txt" "$out/country-flag-icons.txt"
printf '%s\n' "Bibliothèques tierces de Tentacle TV (bureau macOS, $arch)." \
  "La chaîne de lecture (libmpv, FFmpeg en LGPL 2.1 sans composant GPL ni nonfree, libplacebo," \
  "libass…) est faite de bibliothèques DYNAMIQUES de Contents/Frameworks, que l'on peut remplacer" \
  "par une version modifiée (LGPL). Comment la refaire : dépôt https://github.com/Knaox/Tentacle-TV," \
  "au tag de la version — arm64 : apps/desktop/packaging/deps/paquet-deps.sh ;" \
  "x86_64 : apps/desktop/packaging/macos/deps/mac-x86_64.sh (versions, options," \
  "correctifs de mpv)." \
  "Images embarquées : Phosphor.txt (icônes), country-flag-icons.txt (drapeaux) — MIT." \
  "Les crates Rust liées dans l'exécutable : RUST-CRATES.txt (licence de chacune)." \
  "Tentacle TV : LICENSE (AGPL-3.0-or-later), LICENSE-EXCEPTIONS." >"$out/LISEZMOI.txt"
# Arêtes « normales » seulement (ni build, ni dev), fonctions résolues pour le seul bureau ;
# les crates internes (chemin, hors `apps/desktop/vendor/`, la copie du rendu Metal de GPUI) n'y figurent pas.
(cd "$root" && cargo tree --manifest-path apps/desktop/Cargo.toml -p tentacle-gpui -e normal --target "$triple" --locked --prefix none \
    -f '{p} — {l} — {r}') | sed 's/ (\*)$//; s/ (proc-macro)//' | grep -v "^tentacle-" | sort -u |
  sed -E 's#\(/[^)]*/(apps/desktop/vendor/[^)]*)\)#(\1)#' >"$out/crates.tmp"
{ echo "Crates Rust liées dans l’exécutable ($(wc -l <"$out/crates.tmp" | tr -d ' ')) :"; echo
  cat "$out/crates.tmp"; } >"$out/RUST-CRATES.txt"
rm -f "$out/crates.tmp"
echo "Licences : $(ls "$out" | wc -l | tr -d ' ') fichiers, $(($(wc -l <"$out/RUST-CRATES.txt") - 2)) crates Rust"
