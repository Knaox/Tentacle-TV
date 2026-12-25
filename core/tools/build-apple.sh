#!/bin/sh
# Construit la bibliothèque statique du cœur pour les plateformes d'Apple et
# l'assemble en XCFramework, là où le module natif la lie :
# `packages/core-native/ios/TentacleCore.xcframework` (jamais commité).
#
#   core/tools/build-apple.sh                 # iOS, tvOS (appareils et simulateurs), macOS
#   core/tools/build-apple.sh tvos-sim macos  # seulement celles-là
set -eu
cd "$(dirname "$0")/../.."
. core/tools/env.sh

# Les planchers des apps : iOS 15.1 (mobile), tvOS 17.0 (TV), macOS 12.
export IPHONEOS_DEPLOYMENT_TARGET=15.1
export TVOS_DEPLOYMENT_TARGET=17.0
export MACOSX_DEPLOYMENT_TARGET=12.0

triple_of() {
  case "$1" in
    ios) echo aarch64-apple-ios ;;
    ios-sim) echo aarch64-apple-ios-sim ;;
    tvos) echo aarch64-apple-tvos ;;
    tvos-sim) echo aarch64-apple-tvos-sim ;;
    macos) echo aarch64-apple-darwin ;;
    *) echo "plateforme inconnue : $1" >&2; exit 1 ;;
  esac
}

headers="core/crates/tentacle-core-native/include"
framework="packages/core-native/ios/TentacleCore.xcframework"
libraries=""
for platform in ${*:-ios ios-sim tvos tvos-sim macos}; do
  triple="$(triple_of "$platform")"
  # `$core_features` : la connexion directe, ou rien (`env.sh`).
  # shellcheck disable=SC2086
  cargo rustc --locked -p tentacle-core-native --release $core_features --target "$triple" --crate-type staticlib
  library="$CARGO_TARGET_DIR/$triple/release/libtentacle_core_native.a"
  printf '%s : %s octets\n' "$platform" "$(wc -c < "$library" | tr -d ' ')"
  libraries="$libraries -library $library -headers $headers"
done

rm -rf "$framework"
# La liste se découpe volontairement en arguments.
# shellcheck disable=SC2086
xcodebuild -create-xcframework $libraries -output "$framework" | tail -1
