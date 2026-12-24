# À SOURCER, après `core/tools/env.sh` : les outils du NDK d'Android pour cargo.
#
#   . core/tools/android-env.sh
#   android_target arm64-v8a      # pose CC_…, AR_… et l'éditeur de liens de l'ABI
#   cargo … --target "$android_triple"
#
# Une seule écriture pour construire (`build-android.sh`) et contrôler (`clippy-mobile.sh`) : le C
# de SQLite et de ring se compile avec le clang du NDK dans les deux cas. NDK : `ANDROID_NDK_HOME`
# (la CI y pose la version de `apps/mobile/android/gradle.properties`), sinon le plus récent du SDK.
_android_sdk="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
android_ndk="${ANDROID_NDK_HOME:-$(ls -d "$_android_sdk"/ndk/* | sort -V | tail -1)}"
android_bin="$(ls -d "$android_ndk"/toolchains/llvm/prebuilt/*/bin | head -1)"
# Android 8 (API 26) : le `minSdkVersion` des apps (mobile et TV).
android_api=26
unset _android_sdk

android_target() {
  case "$1" in
    arm64-v8a) android_triple=aarch64-linux-android; _android_clang=aarch64-linux-android ;;
    armeabi-v7a) android_triple=armv7-linux-androideabi; _android_clang=armv7a-linux-androideabi ;;
    x86_64) android_triple=x86_64-linux-android; _android_clang=x86_64-linux-android ;;
    x86) android_triple=i686-linux-android; _android_clang=i686-linux-android ;;
    *) echo "ABI inconnue : $1" >&2; return 1 ;;
  esac
  _android_env="$(printf '%s' "$android_triple" | tr '-' '_')"
  _android_upper="$(printf '%s' "$_android_env" | tr '[:lower:]' '[:upper:]')"
  export "CC_${_android_env}=$android_bin/${_android_clang}${android_api}-clang"
  export "AR_${_android_env}=$android_bin/llvm-ar"
  export "CARGO_TARGET_${_android_upper}_LINKER=$android_bin/${_android_clang}${android_api}-clang"
  unset _android_clang _android_env _android_upper
}
