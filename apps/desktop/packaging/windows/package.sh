#!/usr/bin/env bash
# Le bureau GPUI pour WINDOWS (x64), construit SUR Windows (Git Bash, chaîne MSVC de rustup) —
# la CI (`desktop.yml`, runner windows-latest) et un poste Windows. Sortie, hors du dépôt :
#
#   <dist>/Tentacle/      Tentacle.exe, tentacle-update.exe, libmpv-2.dll, VERSION, licenses/
#   <dist>/msix/          la disposition MSIX (+ Assets, AppxManifest.xml) : `makeappx pack /d msix`
#
# Le paquet du Microsoft Store se compile avec TENTACLE_UPDATE_MANAGED_BY=microsoft-store (le bouton
# de mise à jour ouvre la fiche) ; la signature et l'index des ressources (`msix-resources.mjs`) se
# font à la CI. Repris du paquet du bureau Rust d'avant (construit sur le Mac par mingw, 15/11).
#
#   TENTACLE_DIST=<dossier>  TENTACLE_PACKAGE_VERSION=X.Y.Z  TENTACLE_WINDOWS_FORMAT=msix|zip
#   TENTACLE_MSIX_IDENTITY_NAME / TENTACLE_MSIX_PUBLISHER     (identité du Partner Center ; défaut : le bureau)
#   TENTACLE_JELLYFIN_DIRECT=1   la connexion directe à Jellyfin (H-11 ; éteinte d'office) — `build-info.json`
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../../.." && pwd)"
case "$(uname -s)" in MINGW* | MSYS* | CYGWIN*) ;; *) echo "à lancer sur Windows (Git Bash)" >&2; exit 2 ;; esac
cache="${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}"
dist="${TENTACLE_DIST:-$cache/dist/windows-x64}"
format="${TENTACLE_WINDOWS_FORMAT:-msix}"
[[ "$format" == msix ]] && export TENTACLE_UPDATE_MANAGED_BY="${TENTACLE_UPDATE_MANAGED_BY:-microsoft-store}"
target="${CARGO_TARGET_DIR:-$cache/target}"
triple=x86_64-pc-windows-msvc
cd "$root"
. "$here/../update-defaults.env"
if [[ -n "${TENTACLE_UPDATE_PUBLIC_KEYS:-}" && -z "${TENTACLE_UPDATE_FEED:-}" ]]; then
  export TENTACLE_UPDATE_FEED="$TENTACLE_UPDATE_FEED_BASE/${TENTACLE_UPDATE_CHANNEL:-stable}.json"
fi
. "$here/../build-info.sh"
direct_features="$(jellyfin_direct_cargo_features)"
# shellcheck disable=SC2086
CARGO_TARGET_DIR="$target" cargo build --manifest-path apps/desktop/Cargo.toml -p tentacle-gpui --locked --release --target "$triple" $direct_features
CARGO_TARGET_DIR="$target" cargo build -p tentacle-updater --bin tentacle-update --locked --release --target "$triple"
out="$target/$triple/release"
version="${TENTACLE_PACKAGE_VERSION:-$(sed -n 's/.*"desktop": *"\([0-9.]*\)".*/\1/p' versions.json)}"

app="$dist/Tentacle"
rm -rf "$app" && mkdir -p "$app"
cp "$out/tentacle-gpui.exe" "$app/Tentacle.exe"
cp "$out/tentacle-update.exe" "$app/tentacle-update.exe"
# libmpv : la DLL LGPL de mpv-winbuild, celle que la coquille CEF livrait (même fichier).
cp "$here/mpv/libmpv-2.dll" "$app/libmpv-2.dll"
printf '%s\n' "$version" >"$app/VERSION"
# Ce que porte le binaire, dit par lui-même (H-11), sa DLL à côté : dans le paquet, et à côté de lui.
build_info_write "$app/Tentacle.exe" "$app/build-info.json" "$version"
cp "$app/build-info.json" "$dist/build-info.json"
bash "$here/../cross/licenses.sh" "$app/licenses" "$triple" "Windows x64"

if [[ "$format" == msix ]]; then
  msix="$dist/msix"
  rm -rf "$msix" && cp -R "$app" "$msix"
  cp -R "$here/msix/Assets" "$msix/Assets"
  name="${TENTACLE_MSIX_IDENTITY_NAME:-DamienROUGE.Tentacle}"
  publisher="${TENTACLE_MSIX_PUBLISHER:-CN=85A5E4E3-C832-4F7E-9A49-71BD355586E2}"
  sed -e "s/@VERSION@/$version.0/" -e "s/DamienROUGE\.Tentacle\"/$name\"/" \
      -e "s|CN=85A5E4E3-C832-4F7E-9A49-71BD355586E2\"|$publisher\"|" \
      "$here/AppxManifest.xml.in" >"$msix/AppxManifest.xml"
  echo "Disposition MSIX : $msix (makeappx pack /d msix /p Tentacle.msix /nv)"
  exit 0
fi
( cd "$dist" && rm -f Tentacle-windows-x86_64.zip && powershell -NoProfile -Command \
    "Compress-Archive -Path Tentacle -DestinationPath Tentacle-windows-x86_64.zip" )
echo "Paquet Windows (x64) : $app — $(du -sh "$app" | cut -f1)"
