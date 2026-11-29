#!/usr/bin/env bash
# La chaîne de lecture du paquet INTEL (x86_64) du bureau Rust, construite en croisé sur un Mac
# Apple Silicon (Rosetta exécute les sondes de meson et de FFmpeg) — LGPL, pour macOS 14.0.
#
# Le montage d'Intel est celui de l'app Electron (`Tentacle-TV/docs/MACOS-FENETRE-VIDEO.md`) :
# l'API de rendu OpenGL de libmpv, renderer classique, VideoToolbox sans copie par
# `CGLTexImageIOSurface2D` — ni Vulkan, ni MoltenVK (le « macvk » chauffait les Mac
# Intel ; aucun écran Intel intégré n'affiche le HDR). Donc :
#   - FFmpeg : les MÊMES composants que le paquet Apple Silicon (`ffmpeg-components.sh` de la
#     coquille CEF, sourcé tel quel), sans encodeurs ni muxers, VideoToolbox, Secure Transport ;
#   - libplacebo SANS Vulkan ni glslang (OpenGL seul) ; ni chargeur Vulkan, ni MoltenVK ;
#   - libmpv : même fork, mêmes correctifs que le paquet arm64, `gl-cocoa` + `videotoolbox-gl`,
#     Swift compilé pour x86_64 (mpv 0.41 l'exige avec `cocoa`), sans `cocoa-cb`, sans le lecteur
#     `mpv`, sans X11.
# Sources : COPIES APFS (instantanées) de celles de la chaîne arm64 (`~/.cache/tentacle-desktop/deps/
# paquet/src`, mêmes versions) — rien à télécharger. Sortie : $OUT/prefix/{lib,include,licenses}.
#
# Usage : …/deps/mac-x86_64.sh [--force]     (idempotent : marques dans $OUT/stamps ; -j4)
#   TENTACLE_X86_ROOT=<dossier>               (défaut ~/.cache/tentacle-desktop/deps/mac-x86_64)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
cef_src="${TENTACLE_DEPS_SOURCES:-${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}/deps/paquet/src}"
cef_scripts="$(cd "$here/../../deps" && pwd)"
out="${TENTACLE_X86_ROOT:-${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}/deps/mac-x86_64}"
prefix="$out/prefix"; src="$out/src"; logs="$out/logs"; stamps="$out/stamps"
MPV_BRANCH=paquet-93355861  # le jeu de correctifs de la coquille CEF (0001 à 0003)
[[ "${1:-}" == "--force" ]] && rm -rf "$prefix" "$stamps"
mkdir -p "$src" "$prefix/lib/pkgconfig" "$logs" "$stamps"
export MACOSX_DEPLOYMENT_TARGET=14.0
export PKG_CONFIG_LIBDIR="$prefix/lib/pkgconfig" PKG_CONFIG_PATH=""
arch_flags="-arch x86_64 -mmacosx-version-min=14.0"

for d in dav1d Little-CMS uchardet fribidi freetype harfbuzz libass libplacebo ffmpeg mpv; do
  [[ -d "$src/$d" ]] || cp -cR "$cef_src/$d" "$src/$d"
done

# Le fichier de croisement de meson : hôte x86_64, sondes exécutées (Rosetta), rien de Homebrew.
cross="$out/x86_64-darwin.ini"
cat >"$cross" <<EOF
[binaries]
c = ['clang', '-arch', 'x86_64']
cpp = ['clang++', '-arch', 'x86_64']
objc = ['clang', '-arch', 'x86_64']
objcpp = ['clang++', '-arch', 'x86_64']
ar = 'ar'
strip = 'strip'
nasm = 'nasm'
pkg-config = 'pkg-config'
[built-in options]
c_args = ['-mmacosx-version-min=14.0']
cpp_args = ['-mmacosx-version-min=14.0']
objc_args = ['-mmacosx-version-min=14.0']
c_link_args = ['-mmacosx-version-min=14.0']
cpp_link_args = ['-mmacosx-version-min=14.0']
objc_link_args = ['-mmacosx-version-min=14.0']
pkg_config_path = '$prefix/lib/pkgconfig'
[properties]
needs_exe_wrapper = false
pkg_config_libdir = '$prefix/lib/pkgconfig'
[host_machine]
system = 'darwin'
cpu_family = 'x86_64'
cpu = 'x86_64'
endian = 'little'
EOF

meson_lib() {  # meson_lib <nom> <source> [options meson…]
  local n="$1" d="$2"; shift 2
  [[ -f "$stamps/$n" ]] && return
  echo "== $n" >&2
  rm -rf "$d/build-x86_64"
  meson setup "$d/build-x86_64" "$d" --cross-file "$cross" --prefix="$prefix" --libdir=lib \
    --buildtype=release -Ddefault_library=shared -Db_ndebug=true "$@" >"$logs/$n.log" 2>&1
  ninja -C "$d/build-x86_64" -j4 >>"$logs/$n.log" 2>&1
  ninja -C "$d/build-x86_64" install >>"$logs/$n.log" 2>&1
  touch "$stamps/$n"
}
cmake_lib() {  # cmake_lib <nom> <source> [options cmake…]
  local n="$1" d="$2"; shift 2
  [[ -f "$stamps/$n" ]] && return
  echo "== $n" >&2
  rm -rf "$d/build-x86_64"
  cmake -G Ninja -S "$d" -B "$d/build-x86_64" -DCMAKE_BUILD_TYPE=Release -DCMAKE_OSX_ARCHITECTURES=x86_64 \
    -DCMAKE_INSTALL_PREFIX="$prefix" -DCMAKE_INSTALL_LIBDIR=lib -DCMAKE_PREFIX_PATH="$prefix" \
    -DCMAKE_OSX_DEPLOYMENT_TARGET=14.0 -DCMAKE_INSTALL_NAME_DIR="$prefix/lib" "$@" >"$logs/$n.log" 2>&1
  ninja -C "$d/build-x86_64" -j4 >>"$logs/$n.log" 2>&1
  ninja -C "$d/build-x86_64" install >>"$logs/$n.log" 2>&1
  touch "$stamps/$n"
}

# Les bibliothèques : options de `paquet-libs.sh` (coquille CEF), sans Vulkan.
meson_lib dav1d "$src/dav1d" -Denable_tools=false -Denable_tests=false -Denable_examples=false \
  -Denable_docs=false
meson_lib lcms2 "$src/Little-CMS" -Djpeg=disabled -Dtiff=disabled -Dutils=false -Dtests=disabled
cmake_lib uchardet "$src/uchardet" -DBUILD_BINARY=OFF -DBUILD_STATIC=OFF -DCMAKE_POLICY_VERSION_MINIMUM=3.5
meson_lib fribidi "$src/fribidi" -Ddocs=false -Dbin=false -Dtests=false
meson_lib freetype "$src/freetype" -Dpng=disabled -Dbrotli=disabled -Dbzip2=disabled \
  -Dharfbuzz=disabled -Dzlib=system -Dtests=disabled
meson_lib harfbuzz "$src/harfbuzz" -Dglib=disabled -Dgobject=disabled -Dcairo=disabled \
  -Dchafa=disabled -Dicu=disabled -Dgraphite=disabled -Dgraphite2=disabled -Dfreetype=enabled \
  -Dcoretext=disabled -Dsubset=disabled -Draster=disabled -Dvector=disabled -Dgpu=disabled \
  -Dtests=disabled -Ddocs=disabled -Dutilities=disabled -Dintrospection=disabled -Dbenchmark=disabled
meson_lib libass "$src/libass" -Dfontconfig=disabled -Dcoretext=enabled -Ddirectwrite=disabled \
  -Dlibunibreak=disabled -Drequire-system-font-provider=true -Dtest=disabled -Dcompare=disabled \
  -Dprofile=disabled -Dfuzz=disabled -Dcheckasm=disabled
meson_lib libplacebo "$src/libplacebo" -Dvulkan=disabled -Dglslang=disabled -Dshaderc=disabled \
  -Dopengl=enabled -Dgl-proc-addr=enabled -Dlcms=enabled -Dd3d11=disabled -Ddovi=enabled \
  -Dlibdovi=disabled -Ddemos=false -Dtests=false -Dbench=false -Dfuzz=false -Dunwind=disabled \
  -Dxxhash=disabled

# zlib et libcurl du système (SDK, universelles) : décrites pour pkg-config, sans Homebrew.
sdk="$(xcrun --show-sdk-path)"
for pc in "zlib|zlib compression library|$(sed -n 's/^#define ZLIB_VERSION "\(.*\)"/\1/p' "$sdk/usr/include/zlib.h")|-lz" \
          "libcurl|curl|$(sed -n 's/^#define LIBCURL_VERSION "\(.*\)"/\1/p' "$sdk/usr/include/curl/curlver.h")|-lcurl"; do
  IFS='|' read -r name desc ver libs <<<"$pc"
  printf 'Name: %s\nDescription: %s (système)\nVersion: %s\nLibs: -L/usr/lib %s\nCflags: -I%s/usr/include\n' \
    "$name" "$desc" "$ver" "$libs" "$sdk" >"$prefix/lib/pkgconfig/$name.pc"
done

# FFmpeg : mêmes composants que le paquet arm64 (la liste de la coquille, sourcée telle quelle).
# shellcheck source=/dev/null
source "$cef_scripts/ffmpeg-components.sh"
if [[ ! -f "$stamps/ffmpeg" ]]; then
  echo "== ffmpeg" >&2
  # Dans l'arbre (la copie est à nous) : FFmpeg refuse de construire ailleurs quand un
  # `config.h` traîne dans ses sources — celui de la construction arm64 copiée.
  (cd "$src/ffmpeg" && { make distclean >/dev/null 2>&1 || true; } && ./configure --prefix="$prefix" \
    --enable-cross-compile --arch=x86_64 --target-os=darwin --cc="clang $arch_flags" \
    --cxx="clang++ $arch_flags" --x86asmexe=nasm --pkg-config=pkg-config \
    --enable-shared --disable-static --disable-programs --disable-doc --disable-debug \
    --disable-gpl --disable-nonfree --disable-autodetect --disable-everything \
    --enable-videotoolbox --enable-securetransport --enable-zlib --enable-bzlib --enable-iconv \
    --enable-libdav1d --enable-avdevice --enable-avfilter --enable-swscale --enable-swresample \
    "${FFMPEG_COMPONENTS[@]}" --extra-ldflags="-Wl,-dead_strip $arch_flags" --extra-libs=-liconv \
    --pkg-config-flags="--static" && make -j4 && make install) >"$logs/ffmpeg.log" 2>&1
  grep -q 'CONFIG_GPL 0' "$src/ffmpeg/config.h" || { echo "FFmpeg n'est pas LGPL" >&2; exit 1; }
  touch "$stamps/ffmpeg"
  rm -f "$stamps/mpv"  # libmpv suit son FFmpeg
fi

# libmpv : la branche des correctifs de la coquille CEF (déjà appliqués dans la copie).
if [[ ! -f "$stamps/mpv" ]]; then
  echo "== mpv" >&2
  git -C "$src/mpv" checkout -q -- . && git -C "$src/mpv" switch -q "$MPV_BRANCH"
  # Sans Vulkan, `view.swift` nomme quand même `MetalLayer` (cas que l'amont ne construit pas) :
  # sa branche passe sous `#if HAVE_VULKAN`. Appliqué à la COPIE des sources, jamais commité.
  git -C "$src/mpv" apply "$here/mpv-x86_64-no-vulkan.patch"
  rm -rf "$src/mpv/build-x86_64"
  meson setup "$src/mpv/build-x86_64" "$src/mpv" --cross-file "$cross" --prefix="$prefix" \
    --libdir=lib --buildtype=release -Db_ndebug=true -Dgpl=false -Dlibmpv=true -Dcplayer=false \
    -Dcocoa=enabled -Dswift-build=enabled "-Dswift-flags=-target x86_64-apple-macos14.0" -Dmacos-cocoa-cb=disabled -Dmacos-media-player=disabled \
    -Dmacos-touchbar=disabled -Dgl=enabled -Dgl-cocoa=enabled -Dvideotoolbox-gl=enabled \
    -Dvulkan=disabled -Dvideotoolbox-pl=disabled -Dlua=disabled -Djavascript=disabled \
    -Dmanpage-build=disabled -Drubberband=disabled -Dvapoursynth=disabled -Dlibarchive=disabled \
    -Dlibbluray=disabled -Ddvdnav=disabled -Dzimg=disabled -Djpeg=disabled -Dlibavdevice=enabled \
    -Dsdl2-audio=disabled -Dsdl2-video=disabled -Dsdl2-gamepad=disabled -Dcdda=disabled \
    -Duchardet=enabled -Dx11=disabled -Dx11-clipboard=disabled -Dcaca=disabled >"$logs/mpv.log" 2>&1
  ninja -C "$src/mpv/build-x86_64" -j4 >>"$logs/mpv.log" 2>&1
  ninja -C "$src/mpv/build-x86_64" install >>"$logs/mpv.log" 2>&1
  touch "$stamps/mpv"
fi

# Licences (livrées par `licenses.sh` dans Contents/Resources/licenses).
lic="$prefix/licenses"; rm -rf "$lic"; mkdir -p "$lic"
for pair in "FFmpeg:$src/ffmpeg/COPYING.LGPLv2.1" "mpv:$src/mpv/LICENSE.LGPL" \
  "libplacebo:$src/libplacebo/LICENSE" "libass:$src/libass/COPYING" "harfbuzz:$src/harfbuzz/COPYING" \
  "freetype:$src/freetype/docs/FTL.TXT" "fribidi:$src/fribidi/COPYING" "dav1d:$src/dav1d/COPYING" \
  "lcms2:$src/Little-CMS/LICENSE" "uchardet:$src/uchardet/COPYING"; do
  cp "${pair#*:}" "$lic/${pair%%:*}.txt"
done

# Garde-fous (grep -c : avec pipefail, grep -q coupe le tube et rend un faux négatif).
libs=$(find "$prefix/lib" -name '*.dylib' -type f)
(( $(echo "$libs" | xargs otool -L | grep -c '/opt/homebrew/') == 0 )) || { echo "dépendance Homebrew" >&2; exit 1; }
(( $(echo "$libs" | xargs nm -u 2>/dev/null | grep -c '_lzma_') == 0 )) || { echo "symboles _lzma_*" >&2; exit 1; }
for f in $libs; do
  [[ "$(lipo -archs "$f")" == x86_64 ]] || { echo "$f n'est pas x86_64" >&2; exit 1; }
  minos=$(otool -l "$f" | awk '/LC_BUILD_VERSION/ {b=1} b && /minos/ {print $2; exit}')
  [[ "$minos" == 14.0 ]] || { echo "$f vise macOS $minos (attendu 14.0)" >&2; exit 1; }
done
(( $(strings "$prefix/lib/libmpv.2.dylib" | grep -c 'videotoolbox-gl') > 0 )) || { echo "libmpv sans videotoolbox-gl" >&2; exit 1; }
echo "Chaîne x86_64 prête : $prefix ($(du -sh "$prefix/lib" | cut -f1))"
