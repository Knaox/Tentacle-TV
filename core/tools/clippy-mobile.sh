#!/bin/sh
# Clippy du moteur POUR LE MOBILE : ce que le contrôle du bureau ne compile jamais, le code gardé
# par `cfg(target_os = "ios")` et `cfg(target_os = "android")` (la porte JNI, `android.rs`, le
# vérificateur de certificats). Aucun avertissement toléré.
#
#   core/tools/clippy-mobile.sh           # iOS puis Android
#   core/tools/clippy-mobile.sh ios       # demande un Mac et Xcode (le C de SQLite et de ring)
#   core/tools/clippy-mobile.sh android   # demande le NDK (macOS ou Linux)
#
# Une cible arm64 par système suffit : aucun code du moteur ne dépend de l'architecture.
set -eu
cd "$(dirname "$0")/../.."
. core/tools/env.sh

lint() { cargo clippy --locked -p tentacle-core -p tentacle-core-native --target "$1" -- -D warnings; }

for platform in ${*:-ios android}; do
  echo "clippy — $platform"
  case "$platform" in
    ios)
      export IPHONEOS_DEPLOYMENT_TARGET=15.1
      lint aarch64-apple-ios
      ;;
    android)
      . core/tools/android-env.sh
      android_target arm64-v8a
      lint "$android_triple"
      ;;
    *) echo "plateforme inconnue : $platform (ios, android)" >&2; exit 1 ;;
  esac
done
