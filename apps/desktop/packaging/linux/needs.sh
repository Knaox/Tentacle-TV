#!/usr/bin/env bash
# Le contrôle du paquet Linux : tout ce qu'un binaire de l'AppDir demande est DANS le paquet ou dans le
# socle nommé (`system-libs.txt`) — sinon, arrêt. Écrit ce que le paquet attend du système, d'où
# `deb.sh` tire ses `Depends`. Appelé par `package.sh` ; `distro-matrix.sh --make-deb` le rejoue sur
# l'AppDir d'une AppImage déjà construite.
#
# Usage : needs.sh <AppDir> <system-needs.txt>      (patchelf requis)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
app="$1"; needs="$2"
command -v patchelf >/dev/null 2>&1 || { echo "patchelf manque" >&2; exit 2; }
: >"$needs"
for elf in "$app"/usr/bin/tentacle "$app"/usr/bin/tentacle-update "$app"/usr/lib/*.so* "$app"/usr/lib/fallback/*; do
  [[ -f "$elf" && ! -L "$elf" ]] || continue
  for soname in $(patchelf --print-needed "$elf"); do
    [[ -e "$app/usr/lib/$soname" || -e "$app/usr/lib/fallback/$soname" ]] && continue
    awk -v s="$soname" '$1 == s && $2 == "system" { found = 1 } END { exit !found }' "$here/system-libs.txt" || {
      echo "$(basename "$elf") demande $soname : ni dans le paquet, ni dans le socle (linux/system-libs.txt)" >&2; exit 1; }
    echo "$soname" >>"$needs"
  done
done
# Ce que l'app charge PAR NOM (GPUI : Wayland, Vulkan) — absent de ses NEEDED, dans le socle quand même.
printf '%s\n' libwayland-client.so.0 libwayland-cursor.so.0 libvulkan.so.1 >>"$needs"
sort -u -o "$needs" "$needs"
