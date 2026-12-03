#!/usr/bin/env bash
# Un `appimagetool` de BANC, pour un poste qui n'a pas le vrai : une AppImage de type 2 est le
# programme d'amorce (`runtime`) suivi de l'AppDir en squashfs — rien d'autre. Le banc des mises à
# jour (`linux.sh`) le pose dans son PATH sous le nom `appimagetool` quand l'outil manque, pour que
# `linux/package.sh` produise son AppImage SANS être modifié.
#
#   TENTACLE_APPIMAGE_RUNTIME=<runtime de type 2>  appimagetool-bench.sh [--options…] <AppDir> <sortie>
#
# L'amorce n'est PAS dans le dépôt : celle d'un `appimagetool` déjà présent sur le poste (ici, le
# cache d'electron-builder : `~/.cache/electron-builder/appimage-*/*/runtime-x64`). gzip : lue par
# toutes les amorces de type 2, les anciennes comprises.
set -euo pipefail
runtime="${TENTACLE_APPIMAGE_RUNTIME:?TENTACLE_APPIMAGE_RUNTIME : chemin de l amorce AppImage (type 2)}"
[[ -f "$runtime" ]] || { echo "amorce introuvable : $runtime" >&2; exit 2; }
plain=()
for arg in "$@"; do [[ "$arg" == --* ]] || plain+=("$arg"); done
[[ ${#plain[@]} -eq 2 ]] || { echo "usage : appimagetool [--options] <AppDir> <sortie>" >&2; exit 64; }
dir="${plain[0]}" out="${plain[1]}"
image="$out.squashfs"
mksquashfs "$dir" "$image" -root-owned -noappend -comp gzip -quiet -no-progress >/dev/null
cat "$runtime" "$image" >"$out"
chmod +x "$out"
# Le squashfs intermédiaire est vidé, pas effacé (ce banc ne supprime rien).
: >"$image"
echo "AppImage (amorce de banc) : $out"
