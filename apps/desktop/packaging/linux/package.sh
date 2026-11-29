#!/usr/bin/env bash
# Le bureau GPUI pour LINUX (x86_64 ou aarch64), construit SUR Linux (la CI : `desktop.yml`, et
# tout poste Linux). Sortie, hors du dépôt : un AppDir (le contenu d'une AppImage, archive
# `linux-<arch>-appimage` du flux), et l'AppImage elle-même si `appimagetool` est dans le PATH :
#
#   AppDir/AppRun                    lance l'app (libmpv du paquet d'abord, sinon celle du système)
#   AppDir/usr/bin/tentacle          l'app ;  AppDir/usr/bin/tentacle-update  l'assistant
#   AppDir/usr/lib/                  la chaîne de lecture LGPL (`linux/deps.sh`), SI elle est construite
#   AppDir/tentacle.desktop, tentacle.png, usr/share/licenses/
#
# ⚠️ La VIDÉO du bureau GPUI n'a pas encore de surface sous Linux (`tentacle-gpui-player`,
# `video/surface/mod.rs` : « Linux : étape 8 ») — le paquet s'ouvre et navigue, mais n'affiche pas
# un film. `desktop.yml` refuse donc Linux au cran store tant que `linux/READY` n'existe pas.
# (Le paquet construit sur le Mac par conteneur, du bureau Rust d'avant, est dans l'archive Dioxus.)
#
#   TENTACLE_DIST=<dossier>  TENTACLE_PACKAGE_VERSION=X.Y.Z  TENTACLE_LINUX_CHAIN=<prefix de libmpv>
#   TENTACLE_JELLYFIN_DIRECT=1   la connexion directe à Jellyfin (H-11 ; éteinte d'office) — `build-info.json`
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../../.." && pwd)"
[[ "$(uname -s)" == Linux ]] || { echo "à lancer sur Linux" >&2; exit 2; }
arch="$(uname -m)"
cache="${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}"
dist="${TENTACLE_DIST:-$cache/dist/linux-$arch}"
target="${CARGO_TARGET_DIR:-$cache/target}"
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
rm -rf "$app" && mkdir -p "$app/usr/bin" "$app/usr/lib" "$app/usr/share"
cp "$out/tentacle-gpui" "$app/usr/bin/tentacle"
cp "$out/tentacle-update" "$app/usr/bin/tentacle-update"
mkdir -p "$app/usr/share/tentacle" && cp "$dist/build-info.json" "$app/usr/share/tentacle/build-info.json"
strip "$app/usr/bin/tentacle" "$app/usr/bin/tentacle-update"
cp "$here/../icons/icon.png" "$app/tentacle.png"
printf '%s\n' "$version" >"$app/VERSION"
cat >"$app/tentacle.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Tentacle TV
Exec=tentacle %U
Icon=tentacle
Categories=AudioVideo;Video;Player;
MimeType=x-scheme-handler/tentacle;
X-AppImage-Version=$version
DESKTOP
cat >"$app/AppRun" <<'APPRUN'
#!/bin/sh
here="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="$here/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$here/usr/bin/tentacle" "$@"
APPRUN
chmod +x "$app/AppRun"
# La chaîne de lecture LGPL (libmpv du fork + ce qu'elle tire hors du socle des distributions),
# quand elle est construite (`linux/deps.sh`) ; sinon l'app cherche la libmpv du système.
chain="${TENTACLE_LINUX_CHAIN:-$cache/deps/linux-$arch/prefix}"
if [[ -f "$chain/lib/libmpv.so.2" ]]; then
  cp -L "$chain/lib/"*.so* "$app/usr/lib/" 2>/dev/null || true
else
  echo "avis : chaîne de lecture absente ($chain) — l'AppImage s'appuiera sur la libmpv du système." >&2
fi
bash "$here/../cross/licenses.sh" "$app/usr/share/licenses" "$arch-unknown-linux-gnu" "Linux $arch"
( cd "$dist" && rm -f "Tentacle-linux-$arch.tar.gz" && tar -czf "Tentacle-linux-$arch.tar.gz" AppDir )
if command -v appimagetool >/dev/null 2>&1; then
  ( cd "$dist" && ARCH="$arch" appimagetool --no-appstream AppDir "Tentacle_TV-$version-$arch.AppImage" )
  echo "AppImage : $dist/Tentacle_TV-$version-$arch.AppImage"
fi
echo "AppDir : $app — $(du -sh "$app" | cut -f1)"
