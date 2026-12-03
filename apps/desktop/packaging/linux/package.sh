#!/usr/bin/env bash
# Le bureau GPUI pour LINUX (x86_64), construit SUR Linux (la CI : `desktop.yml`, et tout poste
# Linux). Sortie, hors du dépôt : un AppDir COMPLET, son archive, et l'AppImage.
#
#   AppDir/AppRun                    lance l'app ; ne touche à l'environnement que pour le secours ci-dessous
#   AppDir/usr/lib/fallback/         OpenSSL 3, prise SEULEMENT si le système n'a pas la sienne (Arch : OpenSSL 4)
#   AppDir/usr/bin/tentacle          l'app ;  AppDir/usr/bin/tentacle-update  l'assistant
#   AppDir/usr/bin/libmpv.so.2       → ../lib : l'app cherche SA libmpv à côté de l'exécutable, avant tout
#   AppDir/usr/lib/                  la chaîne de lecture LGPL (`chain.sh`), les bibliothèques embarquées et
#                                    `libtentacle-wl-compat.so` (Wayland 1.22), chacune avec le RUNPATH
#                                    `$ORIGIN` (aucun LD_LIBRARY_PATH)
#   AppDir/tentacle.desktop, tentacle.png, .DirIcon, usr/share/{applications,icons,licenses,tentacle}
#
# Tout ce que le paquet ne porte pas est du SOCLE, nommé dans `system-libs.txt` : une bibliothèque
# qui n'y est pas arrête la construction. La vidéo se dessine sous Wayland (contexte `wlhostvk` de la
# libmpv du fork) ; sous X11, pas encore : `desktop.yml` refuse Linux au cran store tant que
# `linux/READY` n'existe pas.
#
#   TENTACLE_DIST=<dossier>  TENTACLE_PACKAGE_VERSION=X.Y.Z
#   TENTACLE_LINUX_CHAIN=<prefix de la chaîne>   (défaut : ~/.cache/tentacle-desktop/deps/linux-<arch>/prefix ;
#                            `none` : un paquet SANS vidéo, pour un essai seulement)
#   TENTACLE_APPIMAGE=0      pas d'AppImage (sinon : `appimagetool` du PATH, ou celui épinglé ci-dessous)
#   TENTACLE_JELLYFIN_DIRECT=1   la connexion directe à Jellyfin (H-11 ; éteinte d'office) — `build-info.json`
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../../.." && pwd)"
[[ "$(uname -s)" == Linux ]] || { echo "à lancer sur Linux" >&2; exit 2; }
arch="$(uname -m)"
cache="${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}"
dist="${TENTACLE_DIST:-$cache/dist/linux-$arch}"
target="${CARGO_TARGET_DIR:-$cache/target}"
# `appimagetool` et le runtime des AppImage, ÉPINGLÉS (x86_64) : version, adresse, SHA-256.
APPIMAGETOOL_URL="https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage"
APPIMAGETOOL_SHA256="ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"
APPIMAGE_RUNTIME_URL="https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64"
APPIMAGE_RUNTIME_SHA256="2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"
command -v gcc >/dev/null 2>&1 || { echo "gcc manque (wl-compat.c)" >&2; exit 2; }
command -v patchelf >/dev/null 2>&1 || { echo "patchelf manque (apt install patchelf) : le RUNPATH des bibliothèques ne se pose pas sans lui" >&2; exit 2; }
cd "$root"
. "$here/../update-defaults.env"
if [[ -n "${TENTACLE_UPDATE_PUBLIC_KEYS:-}" && -z "${TENTACLE_UPDATE_FEED:-}" ]]; then
  export TENTACLE_UPDATE_FEED="$TENTACLE_UPDATE_FEED_BASE/${TENTACLE_UPDATE_CHANNEL:-stable}.json"
fi
. "$here/../build-info.sh"
direct_features="$(jellyfin_direct_cargo_features)"
# shellcheck disable=SC2086
CARGO_TARGET_DIR="$target" cargo build --manifest-path apps/desktop/Cargo.toml -p tentacle-gpui --locked --release $direct_features
CARGO_TARGET_DIR="$target" cargo build -p tentacle-updater --bin tentacle-update --locked --release
out="$target/release"
version="${TENTACLE_PACKAGE_VERSION:-$(sed -n 's/.*"desktop": *"\([0-9.]*\)".*/\1/p' versions.json)}"
# Ce que porte le binaire, dit par lui-même (H-11) : à côté des paquets, et dans l'AppDir.
build_info_write "$out/tentacle-gpui" "$dist/build-info.json" "$version"

app="$dist/AppDir"
rm -rf "$app" && mkdir -p "$app/usr/bin" "$app/usr/lib" "$app/usr/share/tentacle" \
  "$app/usr/share/applications" "$app/usr/share/icons/hicolor/512x512/apps"
cp "$out/tentacle-gpui" "$app/usr/bin/tentacle"
cp "$out/tentacle-update" "$app/usr/bin/tentacle-update"
cp "$dist/build-info.json" "$app/usr/share/tentacle/build-info.json"
strip "$app/usr/bin/tentacle" "$app/usr/bin/tentacle-update"
printf '%s\n' "$version" >"$app/VERSION"
# L'icône et l'entrée de bureau : à la racine (ce que lit une AppImage) et sous usr/share (ce que
# recopient les outils d'intégration). `StartupWMClass` = l'identifiant que l'app donne à sa fenêtre.
cp "$here/../icons/icon.png" "$app/tentacle.png"
ln -s tentacle.png "$app/.DirIcon"
cp "$app/tentacle.png" "$app/usr/share/icons/hicolor/512x512/apps/tentacle.png"
cat >"$app/tentacle.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Tentacle TV
GenericName=Media Player
Comment=Films, séries et musique de votre serveur Tentacle
Comment[en]=Movies, shows and music from your Tentacle server
Exec=tentacle %U
Icon=tentacle
Terminal=false
Categories=AudioVideo;Video;Player;
MimeType=x-scheme-handler/tentacle;
StartupWMClass=tentacle-tv
X-AppImage-Version=$version
DESKTOP
cp "$app/tentacle.desktop" "$app/usr/share/applications/tentacle.desktop"
cat >"$app/AppRun" <<'APPRUN'
#!/bin/sh
# L'app trouve sa libmpv à côté d'elle, et chaque bibliothèque de usr/lib trouve ses voisines par son
# RUNPATH ($ORIGIN) : rien à poser dans l'environnement. Seule exception, les bibliothèques de SECOURS
# (usr/lib/fallback : OpenSSL 3) — prises seulement si le système n'a pas la sienne (Arch : OpenSSL 4).
here="$(dirname "$(readlink -f "$0")")"
for lib in "$here"/usr/lib/fallback/*; do
  [ -e "$lib" ] || continue
  name="$(basename "$lib")"; found=0
  for dir in /usr/lib64 /lib64 /usr/lib/x86_64-linux-gnu /lib/x86_64-linux-gnu /usr/lib/aarch64-linux-gnu /usr/lib /lib; do
    [ -e "$dir/$name" ] && found=1 && break
  done
  if [ "$found" = 0 ]; then
    export LD_LIBRARY_PATH="$here/usr/lib/fallback${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    break
  fi
done
exec "$here/usr/bin/tentacle" "$@"
APPRUN
chmod +x "$app/AppRun"

# La chaîne de lecture (libmpv du fork, FFmpeg, libplacebo, dav1d) et ce qu'elle tire hors du socle.
chain="${TENTACLE_LINUX_CHAIN:-$cache/deps/linux-$arch/prefix}"
bash "$here/../cross/licenses.sh" "$app/usr/share/licenses" "$arch-unknown-linux-gnu" "Linux $arch"
if [[ "$chain" == none ]]; then
  echo "avis : paquet SANS chaîne de lecture (TENTACLE_LINUX_CHAIN=none) — aucune vidéo, essai seulement." >&2
else
  [[ -f "$chain/lib/libmpv.so.2" ]] || { echo "chaîne de lecture absente ($chain) : linux/chain.sh la construit" >&2; exit 1; }
  # Une copie par bibliothèque, sous son SONAME (ni lien de développement, ni doublon).
  for lib in "$chain"/lib/*.so* "$chain"/../bundle/lib/* "$chain"/../bundle/fallback/*; do
    [[ -f "$lib" && ! -L "$lib" ]] || continue
    soname="$(patchelf --print-soname "$lib")"
    dest="$app/usr/lib"; [[ "$lib" != */bundle/fallback/* ]] || dest="$app/usr/lib/fallback"
    mkdir -p "$dest" && cp "$lib" "$dest/${soname:-$(basename "$lib")}"
  done
  # Wayland 1.22 (Ubuntu 24.04) : le seul symbole de 1.23 que libmpv importe (`wl-compat.c`).
  gcc -shared -fPIC -O2 -Wl,-soname,libtentacle-wl-compat.so -o "$app/usr/lib/libtentacle-wl-compat.so" \
    "$here/wl-compat.c" -lwayland-client
  patchelf --add-needed libtentacle-wl-compat.so "$app/usr/lib/libmpv.so.2"
  libs=("$app"/usr/lib/*.so* "$app"/usr/lib/fallback/*)
  chmod u+w "${libs[@]}"
  strip --strip-unneeded "${libs[@]}"
  for lib in "${libs[@]}"; do patchelf --set-rpath '$ORIGIN' "$lib"; done
  # libmpv se charge par le lien de usr/bin : son $ORIGIN peut être usr/bin comme usr/lib.
  patchelf --set-rpath '$ORIGIN:$ORIGIN/../lib' "$app/usr/lib/libmpv.so.2"
  ln -s ../lib/libmpv.so.2 "$app/usr/bin/libmpv.so.2"
  mkdir -p "$app/usr/share/licenses/chain"
  cp "$chain"/licenses/*.txt "$app/usr/share/licenses/chain/"
  if [[ -d "$chain/../bundle" ]]; then
    cp "$chain"/../bundle/licenses/*.txt "$app/usr/share/licenses/chain/"
    cp "$chain/../bundle/SOURCES.txt" "$app/usr/share/licenses/SOURCES.txt"
  fi
  (( $(strings "$app/usr/lib/libmpv.so.2" | grep -c wlhostvk) > 0 )) || { echo "libmpv sans wlhostvk" >&2; exit 1; }
fi

# Le contrôle : tout ce qu'un binaire du paquet demande est DANS le paquet ou dans le socle nommé.
# Écrit aussi ce que le paquet attend du système (`deb.sh` en tire ses `Depends`).
: >"$dist/system-needs.txt"
for elf in "$app"/usr/bin/tentacle "$app"/usr/bin/tentacle-update "$app"/usr/lib/*.so* "$app"/usr/lib/fallback/*; do
  [[ -f "$elf" ]] || continue
  for soname in $(patchelf --print-needed "$elf"); do
    [[ -e "$app/usr/lib/$soname" || -e "$app/usr/lib/fallback/$soname" ]] && continue
    awk -v s="$soname" '$1 == s && $2 == "system" { found = 1 } END { exit !found }' "$here/system-libs.txt" || {
      echo "$(basename "$elf") demande $soname : ni dans le paquet, ni dans le socle (linux/system-libs.txt)" >&2; exit 1; }
    echo "$soname" >>"$dist/system-needs.txt"
  done
done
# Ce que l'app charge PAR NOM (GPUI : Wayland, Vulkan) — absent de ses NEEDED, dans le socle quand même.
printf '%s\n' libwayland-client.so.0 libwayland-cursor.so.0 libvulkan.so.1 >>"$dist/system-needs.txt"
sort -u -o "$dist/system-needs.txt" "$dist/system-needs.txt"
floor="$(objdump -T "$app"/usr/bin/tentacle "$app"/usr/bin/tentacle-update "$app"/usr/lib/*.so* "$app"/usr/lib/fallback/* 2>/dev/null | grep -oE 'GLIBC_[0-9.]+' | sort -uV | tail -1)"
echo "Socle attendu du système : $(tr '\n' ' ' <"$dist/system-needs.txt")"
echo "Plancher : $floor"
printf '%s\n' "$floor" >"$app/usr/share/tentacle/glibc-floor"

( cd "$dist" && rm -f "Tentacle-linux-$arch.tar.gz" && tar -czf "Tentacle-linux-$arch.tar.gz" AppDir )

# L'AppImage : `appimagetool` du PATH, sinon celui épinglé (lancé sans FUSE), avec le runtime épinglé.
fetch_pinned() {  # fetch_pinned <adresse> <sha256> <fichier>
  if [[ ! -f "$3" ]] || ! echo "$2  $3" | sha256sum -c --status -; then
    mkdir -p "$(dirname "$3")" && curl -fsSL "$1" -o "$3"
    echo "$2  $3" | sha256sum -c --status - || { echo "empreinte inattendue : $1" >&2; rm -f "$3"; exit 1; }
  fi
}
if [[ "${TENTACLE_APPIMAGE:-1}" != 0 ]]; then
  image="$dist/Tentacle_TV-$version-$arch.AppImage"
  rm -f "$image"
  if command -v appimagetool >/dev/null 2>&1; then
    ( cd "$dist" && ARCH="$arch" appimagetool --no-appstream AppDir "$image" )
  elif [[ "$arch" == x86_64 ]]; then
    tools="$cache/tools/appimage"
    fetch_pinned "$APPIMAGETOOL_URL" "$APPIMAGETOOL_SHA256" "$tools/appimagetool-1.9.1-x86_64.AppImage"
    fetch_pinned "$APPIMAGE_RUNTIME_URL" "$APPIMAGE_RUNTIME_SHA256" "$tools/runtime-20251108-x86_64"
    chmod +x "$tools/appimagetool-1.9.1-x86_64.AppImage"
    ( cd "$dist" && ARCH="$arch" "$tools/appimagetool-1.9.1-x86_64.AppImage" --appimage-extract-and-run \
        --no-appstream --runtime-file "$tools/runtime-20251108-x86_64" AppDir "$image" )
  else
    echo "avis : pas d'appimagetool épinglé pour $arch — pas d'AppImage." >&2
  fi
  [[ -f "$image" ]] && echo "AppImage : $image — $(du -sh "$image" | cut -f1)"
fi
echo "AppDir : $app — $(du -sh "$app" | cut -f1)"
