#!/usr/bin/env bash
# L'APP macOS du bureau GPUI : `Tentacle.app` — le binaire GPUI (profil `release`),
# l'assistant de remplacement des mises à jour (`tentacle-update`, HORS boutique seulement : un
# paquet dont les mises à jour sont gérées — TENTACLE_UPDATE_MANAGED_BY — ne l'emporte pas, et le Mac
# App Store refuse un exécutable sans le droit sandbox, 409 du 30/11/2026), libmpv et sa chaîne LGPL
# minimale (MoltenVK et son manifeste sur Apple Silicon), les licences. Produit HORS du dépôt.
# Repris de `apps/desktop/tools/package-mac.sh` (Apple Silicon) et du paquet du bureau Rust d'avant
# (`ui/crates/tentacle-desktop/packaging/macos/package.sh` : Intel), réunis le 29/11/2026.
#
#   apps/desktop/packaging/macos/package.sh                    # Apple Silicon, signature AD HOC
#   TENTACLE_ARCH=x86_64 …                                # Intel (SDR : libmpv sans Vulkan)
#   TENTACLE_ARCH=universal …                             # les deux, fusionnés (Mac App Store)
#   TENTACLE_DIST=<dossier>                               # ailleurs que ~/.cache/tentacle-desktop/dist
#   TENTACLE_LIBMPV_DIR=<prefix> / TENTACLE_LIBMPV_DIR_X86_64=<prefix>   # d'autres chaînes
#   TENTACLE_PACKAGE_VERSION=X.Y.Z  TENTACLE_PACKAGE_BUILD=<n>           # versions écrites (CI)
#   TENTACLE_BUNDLE_ID=…                                  # défaut : identifiant de DÉVELOPPEMENT
#   TENTACLE_SIGN_IDENTITY=… TENTACLE_ENTITLEMENTS=<plist> TENTACLE_PROVISIONING=<profil>
#                                                         # signature de livraison (CI)
#   TENTACLE_UPDATE_FEED=… TENTACLE_UPDATE_PUBLIC_KEYS=id:base64 / TENTACLE_UPDATE_MANAGED_BY=…
#                                                         # le flux COMPILÉ, ou la boutique qui gère
#   TENTACLE_JELLYFIN_DIRECT=1                            # la connexion directe à Jellyfin (H-11 ;
#                                                         # éteinte d'office) — `build-info.json`
#   TENTACLE_MAC_STAGE=slice TENTACLE_SLICES=<dossier> TENTACLE_ARCH=<arch> …
#                                                         # CI : la TRANCHE d'une architecture (app non
#                                                         # signée + build-info), sans fusion ni signature
#   TENTACLE_MAC_STAGE=assemble TENTACLE_SLICES=<dossier> TENTACLE_ARCH=universal …
#                                                         # CI : fusionne les tranches déjà construites
#                                                         # (une par runner, en même temps), puis signe
#
# Construction : une machine Apple Silicon fait tout (Intel par la cible Rust `x86_64-apple-darwin`) ;
# un Mac Intel, la tranche Intel et l'assemblage (la CI). Sur le Mac du chantier, les compilations passent par la file commune
# (`core/tools/heavy.sh`) et un verrou des builds natifs ; ailleurs (CI) directement.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../../.." && pwd)"
pack="$here"
arch="${TENTACLE_ARCH:-arm64}"
cache="${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}"
dist="${TENTACLE_DIST:-$cache/dist/macos-$arch}"
bundle_id="${TENTACLE_BUNDLE_ID:-tv.tentacle.desktop}"
desktop_target="${TENTACLE_DESKTOP_TARGET:-${CARGO_TARGET_DIR:-$cache/target}}"
# Un Mac Intel sait construire la moitié Intel (sa chaîne de lecture déjà là) et assembler ; la moitié arm64 embarque la
# MoltenVK de Homebrew, qui est celle de la machine : Apple Silicon seulement.
case "$(uname -m)-$arch-${TENTACLE_MAC_STAGE:-all}" in
  arm64-* | x86_64-x86_64-* | x86_64-universal-assemble) ;;
  *) echo "la moitié arm64 se construit sur Apple Silicon seulement (machine : $(uname -m))" >&2; exit 2 ;;
esac

# La chaîne de lecture d'une architecture : celle du bureau, sinon celle qu'avait construite la
# coquille CEF (`~/.cache/tentacle-cef`, même script, même résultat) tant qu'elle est sur le disque.
chain_of() {
  local a="$1" own legacy
  if [[ "$a" == arm64 ]]; then
    own="${TENTACLE_LIBMPV_DIR:-$cache/deps/paquet/prefix}"
    legacy="$HOME/.cache/tentacle-cef/deps/paquet/prefix"
  else
    own="${TENTACLE_LIBMPV_DIR_X86_64:-$cache/deps/mac-x86_64/prefix}"
    legacy="$HOME/.cache/tentacle-coeur/deps/mac-x86_64/prefix"
  fi
  if [[ -f "$own/lib/libmpv.2.dylib" ]]; then echo "$own"
  elif [[ -f "$legacy/lib/libmpv.2.dylib" ]]; then echo "$legacy"
  else
    echo "libmpv ($a) introuvable dans $own/lib — arm64 : apps/desktop/packaging/deps/paquet-deps.sh ;" \
         "x86_64 : apps/desktop/packaging/macos/deps/mac-x86_64.sh" >&2
    return 1
  fi
}

run_heavy() {
  if [[ -x "$root/core/tools/heavy.sh" && -z "${CI:-}" ]]; then "$root/core/tools/heavy.sh" "$@"; else "$@"; fi
}

lock="$HOME/.cache/tentacle-coeur/native-build.lock"
if [[ -z "${CI:-}" ]]; then
  mkdir -p "$(dirname "$lock")"
  until mkdir "$lock" 2>/dev/null; do echo "verrou natif pris — j'attends" >&2; sleep 20; done
  trap 'rmdir "$lock" 2>/dev/null || true' EXIT
fi

cd "$root"
. "$pack/../build-info.sh"
direct_features="$(jellyfin_direct_cargo_features)"
# Les mises à jour : le flux par défaut du canal, SEULEMENT si une clé est compilée.
. "$pack/../update-defaults.env"
if [[ -n "${TENTACLE_UPDATE_PUBLIC_KEYS:-}" && -z "${TENTACLE_UPDATE_FEED:-}" ]]; then
  export TENTACLE_UPDATE_FEED="$TENTACLE_UPDATE_FEED_BASE/${TENTACLE_UPDATE_CHANNEL:-stable}.json"
fi
# L'assistant ne sert qu'à l'app qui se remplace elle-même : une boutique ou un gestionnaire de
# paquets met l'app à jour, le canal de l'app (`update/channel.rs`) ne l'appelle jamais.
ship_helper=1
[[ -z "${TENTACLE_UPDATE_MANAGED_BY:-}" ]] || ship_helper=0
version="${TENTACLE_PACKAGE_VERSION:-$(sed -n 's/.*"desktop": *"\([0-9.]*\)".*/\1/p' versions.json)}"
build="${TENTACLE_PACKAGE_BUILD:-$version}"

case "$arch" in
  arm64) arches=(arm64) ;;
  x86_64) arches=(x86_64) ;;
  universal) arches=(arm64 x86_64) ;;
  *) echo "TENTACLE_ARCH : arm64, x86_64 ou universal" >&2; exit 2 ;;
esac

# Un paquet par architecture, dans un dossier de travail ; « universal » les fusionne ensuite. En CI,
# chaque architecture se construit sur SON runner (`slice`) et un dernier job les fusionne
# (`assemble`) : les tranches vivent alors dans TENTACLE_SLICES, qui n'est jamais effacé ici.
stage="${TENTACLE_MAC_STAGE:-all}"
case "$stage" in
  all) work="$dist/.work"; rm -rf "$work" && mkdir -p "$work" ;;
  slice | assemble)
    [[ -n "${TENTACLE_SLICES:-}" ]] || { echo "TENTACLE_MAC_STAGE=$stage : TENTACLE_SLICES manque" >&2; exit 2; }
    work="$TENTACLE_SLICES"; mkdir -p "$work" ;;
  *) echo "TENTACLE_MAC_STAGE : all, slice ou assemble" >&2; exit 2 ;;
esac
[[ "$stage" == assemble ]] && built=() || built=("${arches[@]}")
for a in ${built[@]+"${built[@]}"}; do
  rm -rf "${work:?}/$a" "$work/build-info-$a.json"
  chain="$(chain_of "$a")"
  # L'architecture de la machine se construit sans `--target` (le dossier `release/` déjà tiède) ;
  # l'autre, par sa cible Rust.
  if [[ "$a" == arm64 ]]; then out="$desktop_target/release"; target=()
  else out="$desktop_target/x86_64-apple-darwin/release"; target=(--target x86_64-apple-darwin); fi
  # shellcheck disable=SC2086
  CARGO_TARGET_DIR="$desktop_target" run_heavy cargo build --manifest-path apps/desktop/Cargo.toml \
    -p tentacle-gpui --locked --release ${target[@]+"${target[@]}"} $direct_features
  # Ce que porte le binaire, dit par lui-même (H-11) — avant toute retouche (signé par l'éditeur de liens).
  build_info_write "$out/tentacle-gpui" "$work/build-info-$a.json" "$version"
  app="$work/$a/Tentacle.app"
  mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$app/Contents/Frameworks"
  cp "$out/tentacle-gpui" "$app/Contents/MacOS/Tentacle"
  if [[ "$ship_helper" == 1 ]]; then
    # L'assistant : espace RACINE (le moteur n'y est pas compilé). Il vit À CÔTÉ de l'exécutable :
    # l'app le copie hors du paquet avant de s'en servir.
    CARGO_TARGET_DIR="$desktop_target" run_heavy cargo build -p tentacle-updater --bin tentacle-update \
      --locked --release ${target[@]+"${target[@]}"}
    cp "$out/tentacle-update" "$app/Contents/MacOS/tentacle-update"
    strip "$app/Contents/MacOS/tentacle-update"
  fi
  TENTACLE_ARCH="$a" bash "$pack/embed-dylibs.sh" "$app" "$app/Contents/MacOS/Tentacle" "$chain/lib"
  strip -x "$app/Contents/Frameworks/"*.dylib
  bash "$pack/licenses.sh" "$app/Contents/Resources/licenses" "$chain" "$a"
done

if [[ "$stage" == slice ]]; then
  echo "Tranche ${arches[*]} : $work"
  exit 0
fi
for a in "${arches[@]}"; do
  [[ -d "$work/$a/Tentacle.app" && -f "$work/build-info-$a.json" ]] || { echo "tranche $a absente de $work" >&2; exit 1; }
done
# Les deux moitiés d'une app universelle portent la MÊME version et la MÊME connexion directe (H-11) :
# deux tranches construites à part pourraient diverger. Seul « verified » peut différer (Intel ne se
# lance pas toujours sur la machine qui construit).
if [[ "$arch" == universal ]]; then
  said() { sed -e 's/,"verified":[a-z]*//' "$work/build-info-$1.json"; }
  [[ "$(said arm64)" == "$(said x86_64)" ]] || {
    echo "tranches divergentes : arm64 $(said arm64) ≠ x86_64 $(said x86_64)" >&2; exit 3; }
fi

mkdir -p "$dist"
app="$dist/Tentacle.app"
rm -rf "$app"
if [[ "$arch" == universal ]]; then
  bash "$pack/universal.sh" "$work/arm64/Tentacle.app" "$work/x86_64/Tentacle.app" "$app"
else
  mv "$work/$arch/Tentacle.app" "$app"
fi
# Le binaire de la machine fait foi (l'autre architecture ne se lance pas toujours ici).
info="$work/build-info-${arches[0]}.json"
cp "$info" "$app/Contents/Resources/build-info.json"
cp "$info" "$dist/build-info.json"
[[ "$stage" != all ]] || rm -rf "$work"
sed -e "s/@BUNDLE_ID@/$bundle_id/" -e "s/@VERSION@/$version/" -e "s/@BUILD@/$build/" \
  "$pack/Info.plist.in" >"$app/Contents/Info.plist"
cp "$pack/../icons/icon.icns" "$app/Contents/Resources/icon.icns"

# Signature : AD HOC par défaut (paquet de développement) ; une identité réelle (CI) signe chaque
# Mach-O de l'intérieur vers l'extérieur, avec les droits et le profil de la boutique.
if [[ -n "${TENTACLE_SIGN_IDENTITY:-}" ]]; then
  [[ -z "${TENTACLE_PROVISIONING:-}" ]] || cp "$TENTACLE_PROVISIONING" "$app/Contents/embedded.provisionprofile"
  ents=()
  [[ -z "${TENTACLE_ENTITLEMENTS:-}" ]] || ents=(--entitlements "$TENTACLE_ENTITLEMENTS")
  for f in "$app/Contents/Frameworks/"*.dylib "$app/Contents/MacOS/tentacle-update"; do
    [[ -e "$f" ]] || continue
    codesign --force --timestamp --options runtime --sign "$TENTACLE_SIGN_IDENTITY" "$f"
  done
  codesign --force --timestamp --options runtime --sign "$TENTACLE_SIGN_IDENTITY" ${ents[@]+"${ents[@]}"} "$app"
  codesign --verify --deep --strict "$app"
else
  codesign --force --deep --sign - "$app" >/dev/null
fi
echo "Paquet ($arch) : $app"
echo "Taille : $(du -sh "$app" | cut -f1) (exécutable $(du -h "$app/Contents/MacOS/Tentacle" | cut -f1), Frameworks $(du -sh "$app/Contents/Frameworks" | cut -f1))"
lipo -info "$app/Contents/MacOS/Tentacle"
( cd "$dist" && rm -f Tentacle.zip && ditto -c -k --keepParent Tentacle.app Tentacle.zip )
echo "Archive zip : $(du -h "$dist/Tentacle.zip" | cut -f1)"
