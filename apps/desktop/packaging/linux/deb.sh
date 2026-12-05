#!/usr/bin/env bash
# Le paquet `.deb` du bureau GPUI, d'après l'AppDir de `linux/package.sh` : l'app sous
# /opt/tentacle-tv, la commande `tentacle-tv`, l'entrée de menu et l'icône, le schéma `tentacle://`.
# Nom du paquet : `tentacle-tv`, celui des paquets Electron (1.49.x) — une installation d'avant se
# met à jour par lui. `dpkg-deb` seul (Debian, Ubuntu) : aucun outil tiers.
#
# Les `Depends` ne s'écrivent pas à la main : ce sont les paquets du SOCLE (`system-libs.txt`) que le
# paquet demande vraiment (`system-needs.txt`, écrit par `package.sh` à côté de l'AppDir), et la
# glibc de la construction (`usr/share/tentacle/glibc-floor`).
#
# Usage : deb.sh <AppDir> <version X.Y.Z> <dossier de sortie>
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
appdir="$1"; version="$2"; out="$3"
needs="$(dirname "$appdir")/system-needs.txt"
[[ -s "$needs" ]] || { echo "$needs manque : package.sh l'écrit" >&2; exit 1; }
case "$(uname -m)" in x86_64) arch=amd64 ;; aarch64) arch=arm64 ;; *) arch="$(uname -m)" ;; esac
floor="$(sed 's/^GLIBC_//' "$appdir/usr/share/tentacle/glibc-floor")"
depends="libc6 (>= $floor)"
while read -r pkgs; do
  [[ "$pkgs" == libc6 ]] || depends+=", $pkgs"
done < <(while read -r soname; do
  awk -v s="$soname" '$1 == s && $2 == "system" { $1 = $2 = ""; sub(/^ +/, ""); print; exit }' "$here/system-libs.txt"
done <"$needs" | sort -u)

root="$(mktemp -d)"
trap 'rm -rf "$root"' EXIT
mkdir -p "$root/DEBIAN" "$root/opt/tentacle-tv" "$root/usr/bin" "$root/usr/share/applications" \
  "$root/usr/share/doc/tentacle-tv"
cp -R "$appdir/." "$root/opt/tentacle-tv/"
ln -s /opt/tentacle-tv/AppRun "$root/usr/bin/tentacle-tv"
# Le nom du fichier = l'identifiant de la fenêtre (`tentacle-tv`) : le bureau relie l'un à l'autre.
sed -e 's|^Exec=tentacle |Exec=tentacle-tv |' -e 's|^Icon=tentacle$|Icon=tentacle-tv|' \
  "$appdir/tentacle.desktop" >"$root/usr/share/applications/tentacle-tv.desktop"
# Les icônes de toutes les tailles que l'AppDir pose sous hicolor, au nom du paquet.
for icon in "$appdir"/usr/share/icons/hicolor/*/apps/tentacle.png; do
  size="$(basename "$(dirname "$(dirname "$icon")")")"
  mkdir -p "$root/usr/share/icons/hicolor/$size/apps"
  cp "$icon" "$root/usr/share/icons/hicolor/$size/apps/tentacle-tv.png"
done
# Les licences et l'offre des sources, là où Debian les attend.
ln -s /opt/tentacle-tv/usr/share/licenses "$root/usr/share/doc/tentacle-tv/licenses"
cp "$appdir/usr/share/licenses/LICENSE" "$root/usr/share/doc/tentacle-tv/copyright"
find "$root" -type d -exec chmod 755 {} +
size="$(du -sk "$root" | cut -f1)"
cat >"$root/DEBIAN/control" <<CONTROL
Package: tentacle-tv
Version: $version
Section: video
Priority: optional
Architecture: $arch
Installed-Size: $size
Depends: $depends
Recommends: mesa-vulkan-drivers | vulkan-icd, xdg-utils, xdg-desktop-portal
Suggests: gnome-keyring | kwalletmanager
Maintainer: ${TENTACLE_DEB_MAINTAINER:-Tentacle TV <tentacle-tv@users.noreply.github.com>}
Homepage: https://github.com/Knaox/Tentacle-TV
Description: Tentacle TV — client de bureau pour Jellyfin
 Le bureau de Tentacle TV (GPUI, moteur Rust), avec sa chaîne de lecture
 (libmpv, FFmpeg : LGPL) sous /opt/tentacle-tv/usr/lib.
CONTROL
mkdir -p "$out"
dpkg-deb --root-owner-group --build "$root" "$out/tentacle-tv_${version}_${arch}.deb"
echo "Paquet : $out/tentacle-tv_${version}_${arch}.deb"
echo "Depends : $depends"
