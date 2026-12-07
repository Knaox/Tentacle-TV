#!/usr/bin/env bash
# Le paquet `.deb` du bureau GPUI, d'après l'AppDir de `linux/package.sh` : l'arbre commun de
# `tree.sh` (l'app sous /opt/tentacle-tv, la commande `tentacle-tv`, l'entrée de menu et l'icône, le
# schéma `tentacle://`), et le contrôle de Debian.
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
# L'arbre commun des paquets (`tree.sh` : /opt/tentacle-tv, commandes, entrées de bureau, icônes,
# licences, `managed-by`) ; ici, seulement ce qui est propre à Debian.
bash "$here/tree.sh" "$appdir" "$root" deb
mkdir -p "$root/DEBIAN"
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
