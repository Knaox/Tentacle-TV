#!/usr/bin/env bash
# Fusionne deux `Tentacle.app` (arm64, x86_64) en une app UNIVERSELLE : la forme qu'exige le
# Mac App Store (un seul paquet par build). Chaque Mach-O présent des deux côtés est fusionné
# (`lipo -create`) ; une dylib d'un seul côté (MoltenVK et le chargeur Vulkan : Apple Silicon
# seulement) est gardée telle quelle — l'autre moitié ne la charge jamais. Les ressources (licences,
# manifeste ICD de MoltenVK) viennent du paquet arm64, complétées de celles du paquet Intel.
# Repris de `apps/desktop-electron/scripts/lipo-libs.sh` (Electron, 1.49.x).
#
# Usage : universal.sh <arm64/Tentacle.app> <x86_64/Tentacle.app> <sortie/Tentacle.app>
set -euo pipefail
arm="$1"; x64="$2"; out="$3"
[[ -d "$arm" && -d "$x64" ]] || { echo "deux paquets attendus : $arm $x64" >&2; exit 1; }
rm -rf "$out"
cp -R "$arm" "$out"
# Les ressources d'Intel que le paquet arm64 n'a pas (sans rien écraser).
(cd "$x64/Contents/Resources" && find . -type f) | while read -r f; do
  [[ -e "$out/Contents/Resources/$f" ]] || { mkdir -p "$(dirname "$out/Contents/Resources/$f")"; cp "$x64/Contents/Resources/$f" "$out/Contents/Resources/$f"; }
done
merged=0; single=0
for exe in Tentacle tentacle-update; do
  # L'assistant n'est pas dans un paquet de boutique (`package.sh`, TENTACLE_UPDATE_MANAGED_BY).
  [[ -f "$arm/Contents/MacOS/$exe" ]] || continue
  lipo -create "$arm/Contents/MacOS/$exe" "$x64/Contents/MacOS/$exe" -output "$out/Contents/MacOS/$exe"
done
for lib in "$arm/Contents/Frameworks/"*.dylib; do
  name="$(basename "$lib")"
  if [[ -f "$x64/Contents/Frameworks/$name" ]]; then
    lipo -create "$lib" "$x64/Contents/Frameworks/$name" -output "$out/Contents/Frameworks/$name"
    merged=$((merged + 1))
  else
    echo "  · $name : arm64 seul"; single=$((single + 1))
  fi
done
for lib in "$x64/Contents/Frameworks/"*.dylib; do
  name="$(basename "$lib")"
  [[ -f "$out/Contents/Frameworks/$name" ]] && continue
  cp "$lib" "$out/Contents/Frameworks/$name"; echo "  · $name : x86_64 seul"; single=$((single + 1))
done
[[ -f "$out/Contents/Frameworks/libmpv.2.dylib" ]] || { echo "libmpv.2.dylib absente de l'app fusionnée" >&2; exit 1; }
lipo -info "$out/Contents/Frameworks/libmpv.2.dylib"
echo "==> $merged dylibs universelles, $single d'une seule architecture → $out"
