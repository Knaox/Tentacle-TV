#!/usr/bin/env bash
# La chaîne de lecture du paquet LINUX (session `paquet`, 15/11) — la même idée que macOS : une
# libmpv LGPL MINIMALE, liée à un FFmpeg réduit construit avec elle, plutôt que la libmpv d'une
# distribution (celle de Fedora tire Samba, Tesseract, ICU, Flite… : 188 Mo et 240 bibliothèques).
#   - sources : COPIES (`cp -R`) de celles de la chaîne macOS (`~/.cache/tentacle-desktop/deps/paquet/src`,
#     mêmes versions), rien de téléchargé ; mpv = même fork, mêmes correctifs 0001-0003, plus le
#     0004 Linux de la coquille (`wlhostvk` : la sous-surface Wayland) ;
#   - FFmpeg : les composants de la coquille (`ffmpeg-components.sh`), le décodage matériel de Linux
#     (Vulkan Video : H.264, HEVC, AV1, VP9 — la carte où mpv dessine ; VA-API en repli hors NVIDIA)
#     au lieu de VideoToolbox, TLS par l'OpenSSL du système (`--enable-version3` : FFmpeg passe en
#     LGPL v3, toujours sans GPL ni nonfree). Pas de NVDEC : voir plus bas ;
#   - libplacebo : Vulkan ET OpenGL (API de rendu sous X11), glslang STATIQUE (sans shaderc) ;
#   - X11 (06/12) : `-Dx11=disabled` RESTE — le code X11 de mpv est GPL (meson le refuse en LGPL :
#     « Feature x11 cannot be enabled: the build is not GPL! »). Sous X11 la vidéo passe par l'API de
#     rendu OPENGL (`-Dgl=enabled`) dans un contexte EGL sans fenêtre, peinte par GPUI
#     (`tentacle-gpui-player/src/video/surface/linux_render.rs`) : à garder, la fin du script le vérifie ;
#   - libass, fribidi, lcms2, uchardet : celles de la distribution (petites) ; FreeType, HarfBuzz,
#     fontconfig, Wayland, EGL, Vulkan, audio (Pulse, ALSA), OpenSSL : le socle du système ;
#   - PipeWire : `-Dpipewire=disabled` (06/12) — la chaîne se construit dans Ubuntu 22.04 (plancher
#     glibc 2.35), dont la libpipewire 0.3.48 est trop vieille pour mpv (≥ 0.3.57). Le son passe par
#     PulseAudio : `pipewire-pulse` le sert sur toute distribution PipeWire.
# S'exécute DANS le conteneur (image Fedora du banc CEF : meson, ninja, cmake, en-têtes) :
#   docker run --rm -v "$HOME:$HOME" tentacle-cef-linux:f44 bash …/linux/deps.sh <racine du dépôt>
set -euo pipefail
repo="$1"
cef_src="${TENTACLE_DEPS_SOURCES:-${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}/deps/paquet/src}"
arch="$(uname -m)"
out="${TENTACLE_LINUX_DEPS:-${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}/deps/linux-$arch}"
prefix="$out/prefix"; src="$out/src"; logs="$out/logs"; stamps="$out/stamps"
mkdir -p "$src" "$prefix/lib/pkgconfig" "$logs" "$stamps"
export PKG_CONFIG_PATH="$prefix/lib/pkgconfig:$prefix/lib64/pkgconfig"
# glslang est STATIQUE dans le préfixe : gcc et meson (`find_library`) le trouvent par là.
export LIBRARY_PATH="$prefix/lib"
jobs="${TENTACLE_JOBS:-4}"
for d in dav1d glslang libplacebo ffmpeg mpv; do
  [[ -d "$src/$d" ]] || cp -R "$cef_src/$d" "$src/$d"
done

meson_lib() {  # meson_lib <nom> <source> [options…]
  local n="$1" d="$2"; shift 2
  [[ -f "$stamps/$n" ]] && return
  echo "== $n" >&2
  rm -rf "$d/build-linux"
  meson setup "$d/build-linux" "$d" --prefix="$prefix" --libdir=lib --buildtype=release \
    -Ddefault_library=shared -Db_ndebug=true "$@" >"$logs/$n.log" 2>&1
  ninja -C "$d/build-linux" -j"$jobs" >>"$logs/$n.log" 2>&1
  ninja -C "$d/build-linux" install >>"$logs/$n.log" 2>&1
  touch "$stamps/$n"
}

meson_lib dav1d "$src/dav1d" -Denable_tools=false -Denable_tests=false -Denable_examples=false -Denable_docs=false
if [[ ! -f "$stamps/glslang" ]]; then
  echo "== glslang" >&2
  rm -rf "$src/glslang/build-linux"
  cmake -G Ninja -S "$src/glslang" -B "$src/glslang/build-linux" -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_INSTALL_PREFIX="$prefix" -DCMAKE_INSTALL_LIBDIR=lib -DBUILD_SHARED_LIBS=OFF -DENABLE_OPT=OFF \
    -DGLSLANG_TESTS=OFF -DENABLE_GLSLANG_BINARIES=OFF -DENABLE_HLSL=OFF -DCMAKE_POSITION_INDEPENDENT_CODE=ON \
    >"$logs/glslang.log" 2>&1
  ninja -C "$src/glslang/build-linux" -j"$jobs" install >>"$logs/glslang.log" 2>&1
  touch "$stamps/glslang"
fi
# Le meson de libplacebo cherche libglslang.a sans le dossier du préfixe (même geste que macOS).
sed -i "s/find_library('glslang', required: required, static: static)/find_library('glslang', required: required, static: static, dirs: '$(printf %s "$prefix/lib" | sed 's/[\/&]/\\&/g')')/" \
  "$src/libplacebo/src/glsl/meson.build"
meson_lib libplacebo "$src/libplacebo" -Dvulkan=enabled -Dvulkan-registry=/usr/share/vulkan/registry/vk.xml \
  -Dglslang=enabled -Dshaderc=disabled -Dopengl=enabled -Dlcms=enabled -Dd3d11=disabled -Ddovi=enabled \
  -Dlibdovi=disabled -Ddemos=false -Dtests=false -Dbench=false -Dfuzz=false -Dunwind=disabled -Dxxhash=disabled \
  -Dc_args="-I$prefix/include" -Dcpp_args="-I$prefix/include" \
  -Dcpp_link_args="$prefix/lib/libglslang-default-resource-limits.a"
(( $(grep -c 'Building without any GLSL compiler' "$logs/libplacebo.log") == 0 )) || { echo "libplacebo sans glslang" >&2; exit 1; }

# FFmpeg : les composants de la coquille, le matériel de Linux à la place de VideoToolbox.
# `vp9_vulkan` (3 déc. 2026) : NVIDIA comme RADV décodent VP9 par Vulkan Video ; sans lui, VP9 partait
# en VA-API — avec le pilote NVIDIA, celle de `nvidia-vaapi-driver` quand il est installé (NVDEC derrière
# VA-API : un second contexte de décodage, les images repassées par dmabuf — 1 738 Mo de mémoire vidéo
# et +310 Mo de mémoire système pour un 4K, mesuré) —, sinon en logiciel.
# NVDEC n'y est pas, exprès : il ne servirait qu'à ce que Vulkan Video ne prend pas (MPEG-2, VC-1,
# MPEG-4, VP8 — de la définition standard ou HD à faible coût en logiciel), au prix d'un contexte
# CUDA par lecture (mémoire système et vidéo en plus) et d'en-têtes de plus dans la chaîne.
# shellcheck source=/dev/null
source "$repo/apps/desktop/packaging/deps/ffmpeg-components.sh"
hw="h264_vaapi,hevc_vaapi,vp9_vaapi,av1_vaapi,mpeg2_vaapi,vc1_vaapi,h264_vulkan,hevc_vulkan,av1_vulkan,vp9_vulkan"
components=()
for c in "${FFMPEG_COMPONENTS[@]}"; do
  case "$c" in --enable-hwaccel=*) components+=("--enable-hwaccel=$hw") ;; *) components+=("$c") ;; esac
done
if [[ ! -f "$stamps/ffmpeg" ]]; then
  echo "== ffmpeg" >&2
  (cd "$src/ffmpeg" && { make distclean >/dev/null 2>&1 || true; } && ./configure --prefix="$prefix" \
    --enable-shared --disable-static --disable-programs --disable-doc --disable-debug \
    --disable-gpl --disable-nonfree --enable-version3 --disable-autodetect --disable-everything \
    --enable-openssl --enable-zlib --enable-bzlib --enable-iconv --enable-libdav1d \
    --enable-vaapi --enable-libdrm --enable-vulkan --enable-pthreads \
    --enable-avdevice --enable-avfilter --enable-swscale --enable-swresample "${components[@]}" \
    && make -j"$jobs" && make install) >"$logs/ffmpeg.log" 2>&1
  grep -q 'CONFIG_GPL 0' "$src/ffmpeg/config.h" || { echo "FFmpeg n'est pas LGPL" >&2; exit 1; }
  touch "$stamps/ffmpeg"; rm -f "$stamps/mpv"
fi

if [[ ! -f "$stamps/mpv" ]]; then
  echo "== mpv" >&2
  # `clean` : les fichiers que les correctifs AJOUTENT (context_wlhost.c) restent sinon d'une
  # construction à l'autre, et `git apply` refuse de les recréer.
  git -C "$src/mpv" checkout -q -- . && git -C "$src/mpv" clean -fdq && git -C "$src/mpv" switch -q paquet-93355861
  git -C "$src/mpv" apply "$repo/apps/desktop/packaging/deps/mpv-patches-linux/"*.patch
  rm -rf "$src/mpv/build-linux"
  meson setup "$src/mpv/build-linux" "$src/mpv" --prefix="$prefix" --libdir=lib --buildtype=release \
    -Db_ndebug=true -Dgpl=false -Dlibmpv=true -Dcplayer=false -Dvulkan=enabled -Dwayland=enabled \
    -Degl=enabled -Dgl=enabled -Dx11=disabled -Dlua=disabled -Djavascript=disabled -Dmanpage-build=disabled \
    -Drubberband=disabled -Dvapoursynth=disabled -Dlibarchive=disabled -Dlibbluray=disabled -Ddvdnav=disabled \
    -Dzimg=disabled -Djpeg=disabled -Dlibavdevice=enabled -Dcdda=disabled -Duchardet=enabled -Dcaca=disabled \
    -Dsdl2-audio=disabled -Dsdl2-video=disabled -Dsdl2-gamepad=disabled -Dpipewire=disabled -Dpulse=enabled \
    -Dalsa=enabled -Dvaapi=enabled -Ddrm=disabled >"$logs/mpv.log" 2>&1
  ninja -C "$src/mpv/build-linux" -j"$jobs" install >>"$logs/mpv.log" 2>&1
  touch "$stamps/mpv"
fi

lic="$prefix/licenses"; rm -rf "$lic"; mkdir -p "$lic"
for pair in "FFmpeg:$src/ffmpeg/COPYING.LGPLv3" "mpv:$src/mpv/LICENSE.LGPL" "libplacebo:$src/libplacebo/LICENSE" \
  "dav1d:$src/dav1d/COPYING" "glslang:$src/glslang/LICENSE.txt"; do
  cp "${pair#*:}" "$lic/${pair%%:*}.txt"
done
# grep -c et non -q : avec pipefail, -q coupe le tube et rend un faux négatif.
(( $(strings "$prefix/lib/libmpv.so.2" | grep -c wlhostvk) > 0 )) || { echo "libmpv sans wlhostvk" >&2; exit 1; }
# L'API de rendu OpenGL (la vidéo sous X11) : une phrase de `video/out/opengl/libmpv_gl.c`.
(( $(strings "$prefix/lib/libmpv.so.2" | grep -c 'Rendering to FBO requested') > 0 )) || {
  echo "libmpv sans l'API de rendu OpenGL (-Dgl) : pas de vidéo sous X11" >&2; exit 1; }
echo "Chaîne Linux ($arch) prête : $prefix ($(du -sh "$prefix/lib" | cut -f1))"
