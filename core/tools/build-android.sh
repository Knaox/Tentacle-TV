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

sdk="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
ndk="${ANDROID_NDK_HOME:-$(ls -d "$sdk"/ndk/* | sort -V | tail -1)}"
bin="$(ls -d "$ndk"/toolchains/llvm/prebuilt/*/bin | head -1)"
# Android 8 (API 26) : le `minSdkVersion` des apps (mobile et TV).
api=26
out="packages/core-native/android/src/main/jniLibs"

build() {
  abi="$1"; triple="$2"; clang="$3"
  env_triple="$(printf '%s' "$triple" | tr '-' '_')"
  upper="$(printf '%s' "$env_triple" | tr '[:lower:]' '[:upper:]')"
  export "CC_${env_triple}=$bin/${clang}${api}-clang"
  export "AR_${env_triple}=$bin/llvm-ar"
  export "CARGO_TARGET_${upper}_LINKER=$bin/${clang}${api}-clang"
  cargo rustc --locked -p tentacle-core-native --release --target "$triple" --crate-type cdylib
  mkdir -p "$out/$abi"
  cp "$CARGO_TARGET_DIR/$triple/release/libtentacle_core_native.so" "$out/$abi/libtentacle_core.so"
  "$bin/llvm-strip" --strip-unneeded "$out/$abi/libtentacle_core.so"
  printf '%s : %s octets\n' "$abi" "$(wc -c < "$out/$abi/libtentacle_core.so" | tr -d ' ')"
}

for abi in ${*:-arm64-v8a armeabi-v7a x86_64 x86}; do
  case "$abi" in
    arm64-v8a) build "$abi" aarch64-linux-android aarch64-linux-android ;;
    armeabi-v7a) build "$abi" armv7-linux-androideabi armv7a-linux-androideabi ;;
    x86_64) build "$abi" x86_64-linux-android x86_64-linux-android ;;
    x86) build "$abi" i686-linux-android i686-linux-android ;;
    *) echo "ABI inconnue : $abi" >&2; exit 1 ;;
  esac
done
