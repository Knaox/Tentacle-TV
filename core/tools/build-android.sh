#!/bin/sh
# Construit la bibliothèque du cœur pour Android et Android TV, et la pose là
# où le module natif la charge : `packages/core-native/android/src/main/jniLibs/`.
#
#   core/tools/build-android.sh            # arm64-v8a, armeabi-v7a, x86_64, x86
#   core/tools/build-android.sh arm64-v8a  # une seule
#
# Demande le NDK d'Android (`ANDROID_NDK_HOME`, sinon le plus récent du SDK).
set -eu
cd "$(dirname "$0")/../.."
. core/tools/env.sh
. core/tools/android-env.sh

out="packages/core-native/android/src/main/jniLibs"

# Une ABI après l'autre : `cargo rustc --crate-type` n'accepte qu'une cible par appel.
for abi in ${*:-arm64-v8a armeabi-v7a x86_64 x86}; do
  android_target "$abi"
  # `$core_features` : la connexion directe, ou rien (`env.sh`).
  # shellcheck disable=SC2086
  cargo rustc --locked -p tentacle-core-native --release $core_features --target "$android_triple" --crate-type cdylib
  mkdir -p "$out/$abi"
  cp "$CARGO_TARGET_DIR/$android_triple/release/libtentacle_core_native.so" "$out/$abi/libtentacle_core.so"
  "$android_bin/llvm-strip" --strip-unneeded "$out/$abi/libtentacle_core.so"
  printf '%s : %s octets\n' "$abi" "$(wc -c < "$out/$abi/libtentacle_core.so" | tr -d ' ')"
done
# Android 15 : une bibliothèque 64 bits mal alignée ne se charge pas (exigence de Google Play).
node core/tools/page-size-check.mjs "$out"
