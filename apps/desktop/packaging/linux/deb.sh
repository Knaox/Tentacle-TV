#!/usr/bin/env bash
# Le paquet `.deb` du bureau GPUI, d'après l'AppDir de `linux/package.sh` : l'app sous
# /opt/tentacle-tv, la commande `tentacle-tv`, l'entrée de menu et l'icône, le schéma `tentacle://`.
# Nom du paquet : `tentacle-tv`, celui des paquets Electron (1.49.x) — une installation d'avant se
# met à jour par lui. `dpkg-deb` seul (Debian, Ubuntu) : aucun outil tiers.
#
# Usage : deb.sh <AppDir> <version X.Y.Z> <dossier de sortie>
set -euo pipefail
appdir="$1"; version="$2"; out="$3"
case "$(uname -m)" in x86_64) arch=amd64 ;; aarch64) arch=arm64 ;; *) arch="$(uname -m)" ;; esac
root="$(mktemp -d)"
trap 'rm -rf "$root"' EXIT
mkdir -p "$root/DEBIAN" "$root/opt/tentacle-tv" "$root/usr/bin" "$root/usr/share/applications" \
  "$root/usr/share/icons/hicolor/512x512/apps"
cp -R "$appdir/." "$root/opt/tentacle-tv/"
ln -s /opt/tentacle-tv/AppRun "$root/usr/bin/tentacle-tv"
sed -e 's|^Exec=tentacle |Exec=tentacle-tv |' -e 's|^Icon=tentacle$|Icon=tentacle-tv|' \
  "$appdir/tentacle.desktop" >"$root/usr/share/applications/tentacle-tv.desktop"
cp "$appdir/tentacle.png" "$root/usr/share/icons/hicolor/512x512/apps/tentacle-tv.png"
size="$(du -sk "$root" | cut -f1)"
cat >"$root/DEBIAN/control" <<CONTROL
Package: tentacle-tv
Version: $version
Section: video
Priority: optional
Architecture: $arch
Installed-Size: $size
Depends: libc6 (>= 2.35), libxkbcommon0, libxkbcommon-x11-0, libxcb1, libwayland-client0, libvulkan1, libfontconfig1, libasound2 | libasound2t64
Maintainer: ${TENTACLE_DEB_MAINTAINER:-Tentacle TV <tentacle-tv@users.noreply.github.com>}
Homepage: https://github.com/Knaox/Tentacle-TV
Description: Tentacle TV — client de bureau pour Jellyfin
 Le bureau de Tentacle TV (GPUI, moteur Rust).
CONTROL
mkdir -p "$out"
dpkg-deb --root-owner-group --build "$root" "$out/tentacle-tv_${version}_${arch}.deb"
echo "Paquet : $out/tentacle-tv_${version}_${arch}.deb"
