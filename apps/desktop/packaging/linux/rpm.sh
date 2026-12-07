#!/usr/bin/env bash
# Le paquet `.rpm` du bureau GPUI (Fedora, openSUSE…), d'après l'AppDir de `linux/package.sh` : l'arbre
# commun de `tree.sh`, emballé par `rpmbuild` (Ubuntu : paquet `rpm`). Nom du paquet : `tentacle-tv`,
# celui des paquets Electron — `dnf install` / `zypper install` d'Electron 1.42 en font une mise à jour.
#
# Un seul script, `%posttrans`, qui répare ce que la désinstallation d'Electron 1.42 défait APRÈS la
# pose de nos fichiers (voir le spec) : la commande `tentacle-tv`, ses dossiers vides.
#
# Rien n'est déduit par rpm : `AutoReqProv: no`, et aucun script `brp` ne touche aux binaires (ni
# `strip`, ni contrôle du RUNPATH `$ORIGIN`, ni liens `.build-id` — `package.sh` a déjà tout posé).
# Les `Requires` sont les SONAME du socle que le paquet demande vraiment (`system-needs.txt`, écrit
# par `package.sh` à côté de l'AppDir) — `libX.so.N()(64bit)`, ce que fournissent Fedora comme openSUSE
# sans qu'on ait à nommer leurs paquets — et la glibc de la construction, par sa version de symboles
# (`libc.so.6(GLIBC_2.xx)(64bit)`, d'après `usr/share/tentacle/glibc-floor`).
#
# Usage : rpm.sh <AppDir> <version X.Y.Z> <dossier de sortie>
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
appdir="$1"; version="$2"; out="$3"
command -v rpmbuild >/dev/null 2>&1 || { echo "rpmbuild manque (apt install rpm)" >&2; exit 2; }
needs="$(dirname "$appdir")/system-needs.txt"
[[ -s "$needs" ]] || { echo "$needs manque : package.sh l'écrit" >&2; exit 1; }
arch="$(uname -m)"
case "$arch" in x86_64 | aarch64) bits='(64bit)' ;; *) bits='' ;; esac
floor="$(cat "$appdir/usr/share/tentacle/glibc-floor")"
[[ "$floor" =~ ^GLIBC_[0-9]+\.[0-9]+$ ]] || { echo "plancher illisible : $floor" >&2; exit 1; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
root="$work/tree"
bash "$here/tree.sh" "$appdir" "$root" rpm
# La copie de référence de la commande, que `%posttrans` repose (contenu, mode et date identiques :
# `rpm -V` n'y voit rien).
cp -p "$root/usr/bin/tentacle-tv" "$root/opt/tentacle-tv/usr/share/tentacle/command"

requires="Requires: libc.so.6($floor)$bits"
while read -r soname; do
  awk -v s="$soname" '$1 == s && $2 == "system" { found = 1 } END { exit !found }' "$here/system-libs.txt" \
    || { echo "$soname : absente du socle (system-libs.txt)" >&2; exit 1; }
  requires+=$'\n'"Requires: $soname()$bits"
done <"$needs"

# La liste des fichiers : /opt/tentacle-tv entier (un dossier nommé emporte tout ce qu'il contient,
# `.DirIcon` compris) ; ailleurs, seulement NOS fichiers — jamais /usr/bin ni /usr/share/applications,
# qui sont au système.
files="/opt/tentacle-tv"
while IFS= read -r path; do
  files+=$'\n'"\"${path#"$root"}\""
done < <(find "$root/usr" \( -type f -o -type l \) | sort)

mkdir -p "$work/rpmbuild/SPECS"
cat >"$work/rpmbuild/SPECS/tentacle-tv.spec" <<SPEC
%global debug_package %{nil}
%global __spec_install_post %{nil}
%global __os_install_post %{nil}
%global __arch_install_post %{nil}
%global __strip /bin/true
%global _build_id_links none
%global _missing_build_ids_terminate_build 0
%global _binary_payload w6.xzdio

Name: tentacle-tv
Version: $version
Release: 1
Summary: Tentacle TV — client de bureau pour Jellyfin
License: AGPL-3.0-or-later
URL: https://github.com/Knaox/Tentacle-TV
Packager: ${TENTACLE_DEB_MAINTAINER:-Tentacle TV <tentacle-tv@users.noreply.github.com>}
AutoReqProv: no
$requires
Recommends: xdg-utils
Recommends: xdg-desktop-portal

%description
Le bureau de Tentacle TV (GPUI, moteur Rust), avec sa chaîne de lecture
(libmpv, FFmpeg : LGPL) sous /opt/tentacle-tv/usr/lib.

%install
mkdir -p "%{buildroot}"
cp -a "$root/." "%{buildroot}/"

%posttrans
# Le %postun d'Electron 1.42 (update-alternatives --remove), joué après la pose de nos fichiers,
# efface /usr/bin/tentacle-tv sous openSUSE — fût-il un fichier ordinaire (Fedora le laisse).
[ -e /usr/bin/tentacle-tv ] || cp -p /opt/tentacle-tv/usr/share/tentacle/command /usr/bin/tentacle-tv
# Le paquet d'Electron 1.42 (fpm) ne possédait AUCUN dossier : rpm a retiré ses fichiers et laissé
# ses dossiers, vides, sous /opt/tentacle-tv — qui ne partirait plus à la désinstallation. Le
# GPUI n'a ni resources/ ni locales/ : seuls leurs dossiers vides s'en vont, rien d'autre.
for d in /opt/tentacle-tv/resources /opt/tentacle-tv/locales; do
  [ -d "\$d" ] && find "\$d" -depth -type d -empty -delete
done
exit 0

%files
%defattr(-,root,root,-)
$files
SPEC

mkdir -p "$out"
rpmbuild -bb --quiet --target "$arch" --define "_topdir $work/rpmbuild" \
  "$work/rpmbuild/SPECS/tentacle-tv.spec"
built="$(find "$work/rpmbuild/RPMS" -name '*.rpm' | head -n 1)"
[[ -f "$built" ]] || { echo "rpmbuild n'a rien produit" >&2; exit 1; }
mv "$built" "$out/tentacle-tv_${version}_${arch}.rpm"
echo "Paquet : $out/tentacle-tv_${version}_${arch}.rpm"
echo "Requires : $(rpm -qp --requires "$out/tentacle-tv_${version}_${arch}.rpm" 2>/dev/null | grep -v '^rpmlib(' | tr '\n' ' ')"
