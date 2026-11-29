#!/bin/sh
# Compile `probe.c` contre la bibliothèque du cœur et l'EXÉCUTE : sur le Mac,
# ou dans un simulateur iOS / tvOS déjà démarré (un simulateur JETABLE — jamais
# celui qui porte une vraie session).
#
#   core/tools/build-apple.sh
#   core/tools/probe/run-apple.sh macos    [adresse du Jellyfin]
#   core/tools/probe/run-apple.sh ios-sim  <UDID du simulateur> [adresse du Jellyfin]
#   core/tools/probe/run-apple.sh tvos-sim <UDID du simulateur> [adresse du Jellyfin]
set -eu
cd "$(dirname "$0")/../../.."
platform="$1"; shift
framework="packages/core-native/ios/TentacleCore.xcframework"
out="$HOME/.cache/tentacle-coeur/probe"
mkdir -p "$out/data"
frameworks="-framework Security -framework CoreFoundation -framework SystemConfiguration"
include="-Icore/crates/tentacle-core-native/include"

case "$platform" in
  macos)
    clang -O2 $include core/tools/probe/probe.c "$framework/macos-arm64/libtentacle_core_native.a" $frameworks -o "$out/probe-macos"
    "$out/probe-macos" "$out/data" "$@"
    ;;
  ios-sim | tvos-sim)
    udid="$1"; shift
    if [ "$platform" = ios-sim ]; then
      sdk=iphonesimulator; target=arm64-apple-ios15.1-simulator; slice=ios-arm64-simulator
    else
      sdk=appletvsimulator; target=arm64-apple-tvos17.0-simulator; slice=tvos-arm64-simulator
    fi
    xcrun --sdk "$sdk" clang -O2 -target "$target" $include core/tools/probe/probe.c \
      "$framework/$slice/libtentacle_core_native.a" $frameworks -o "$out/probe-$platform"
    # Le dossier de données du simulateur : hors de celui du Mac.
    data="$(xcrun simctl getenv "$udid" HOME 2>/dev/null || true)"
    xcrun simctl spawn "$udid" "$out/probe-$platform" "${data:-/tmp}/tmp" "$@"
    ;;
  *) echo "plateforme inconnue : $platform" >&2; exit 1 ;;
esac
