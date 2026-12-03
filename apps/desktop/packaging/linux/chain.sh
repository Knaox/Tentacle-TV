#!/usr/bin/env bash
# La chaîne de lecture du paquet LINUX, de zéro et REPRODUCTIBLE — pour la CI (`desktop.yml`, job
# `linux`) comme pour un poste : les sources ÉPINGLÉES par commit, puis `deps.sh` dans une image
# épinglée par empreinte. Rien n'est pris d'un autre poste (les « sources du Mac » de `deps.sh`).
#
#   chain.sh                 récupère les sources, construit, range ce qui s'embarque
#   chain.sh --sources       les sources seulement (rien n'est construit)
#
#   TENTACLE_LINUX_DEPS=<dossier>     sortie (défaut : ~/.cache/tentacle-desktop/deps/linux-<arch>) :
#                                     prefix/ (la chaîne), bundle/ (bibliothèques embarquées, licences,
#                                     SOURCES.txt), sources/ (les dépôts épinglés)
#   TENTACLE_CONTAINER_ENGINE=podman|docker   (défaut : podman s'il est là, sinon docker)
#   TENTACLE_JOBS=<n>                 fils de compilation (défaut : nproc)
#   TENTACLE_APT_SNAPSHOT=<AAAAMMJJThhmmssZ>  fige aussi les paquets `-dev` d'Ubuntu à cet instantané
#                                     (snapshot.ubuntu.com : lent certains jours — 60 ko/s le 3 déc. —,
#                                     d'où l'option plutôt que la règle)
#
# L'image est Ubuntu 24.04 : la glibc de la construction (2.39) borne le PLANCHER du paquet (mesuré :
# 2.38 — Ubuntu 24.04, Debian 13, Fedora 39 et après). mpv exige Wayland ≥ 1.23 pour se CONSTRUIRE
# (24.04 a 1.22) : on le construit ici, pour l'édition de liens seulement. Le seul symbole de 1.23 que
# libmpv importe (`wl_display_create_queue_with_name`, jamais appelé par le contexte `wlhostvk`) est
# fourni au paquet par `wl-compat.c` (`package.sh`) ; `--inside` refuse tout AUTRE symbole de 1.23.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../../../.." && pwd)"
arch="$(uname -m)"
out="${TENTACLE_LINUX_DEPS:-${TENTACLE_DEPS_CACHE:-$HOME/.cache/tentacle-desktop}/deps/linux-$arch}"
sources="$out/sources"

# L'image de construction, épinglée par empreinte.
IMAGE="docker.io/library/ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391"
# Les sources : <nom> <dépôt> <commit> — les versions de la chaîne macOS (`deps/paquet-deps.sh`,
# `paquet-libs.sh`), plus Wayland pour l'édition de liens. Un commit git EST une empreinte du contenu.
PINS="
dav1d              https://github.com/videolan/dav1d.git                         54706fc6bc0cdecab7e9593974a4039cc038fca7
glslang            https://github.com/KhronosGroup/glslang.git                   168d452a4f460d24b588fed08477a81c44ee27a1
libplacebo         https://github.com/haasn/libplacebo.git                       cee9b076f2c63104ccfd497fa79c39a867293ec4
ffmpeg             https://github.com/FFmpeg/FFmpeg.git                          946fcce07b6dcd0331c8cc609192aeff5e1924f8
mpv                https://github.com/andrewrabert/mpv.git                       ab0467ff24c2efc995b2b6e6b50a8b0912d373a6
wayland            https://gitlab.freedesktop.org/wayland/wayland.git            a9fec8dd65977c57f4039ced34327204d9b9d779
wayland-protocols  https://gitlab.freedesktop.org/wayland/wayland-protocols.git  88223018d1b578d0d8869866da66d9608e05f928
"
# dav1d 1.5.4 · glslang vulkan-sdk-1.4.357.0 · libplacebo v7.360.1 · FFmpeg n9.0.2 · mpv : le fork
# (base des correctifs 0001-0003) · Wayland 1.23.1 · wayland-protocols 1.47.
# La branche que `deps.sh` attend porte l'empreinte du jeu de correctifs communs.
MPV_BRANCH="paquet-93355861"
PLACEBO_SUBMODULES="3rdparty/Vulkan-Headers 3rdparty/glad 3rdparty/jinja 3rdparty/markupsafe 3rdparty/fast_float"

fetch_sources() {
  mkdir -p "$sources"
  local name url commit dir
  while read -r name url commit; do
    [[ -n "$name" ]] || continue
    dir="$sources/$name"
    if [[ ! -d "$dir/.git" ]]; then
      echo "== source : $name @ ${commit:0:12}" >&2
      git init -q "$dir"
      git -C "$dir" remote add origin "$url"
      git -C "$dir" fetch -q --depth 1 origin "$commit"
      git -C "$dir" -c advice.detachedHead=false checkout -q FETCH_HEAD
    fi
    # Le commit de base, lu dans le dépôt : mpv porte ensuite les correctifs par-dessus.
    git -C "$dir" cat-file -e "$commit^{commit}" || { echo "$name : commit $commit absent" >&2; exit 1; }
    if [[ "$name" != mpv && "$(git -C "$dir" rev-parse HEAD)" != "$commit" ]]; then
      echo "$name : HEAD n'est pas le commit épinglé ($commit)" >&2; exit 1
    fi
  done <<<"$PINS"
  # Les sous-modules de libplacebo (en-têtes Vulkan, glad, jinja) : épinglés par son commit.
  # shellcheck disable=SC2086
  git -C "$sources/libplacebo" submodule update -q --init --depth 1 $PLACEBO_SUBMODULES
  # mpv : les correctifs communs (macOS et Linux) en commits, sur la branche que `deps.sh` attend.
  local set_id
  set_id="$(cat "$here"/../deps/mpv-patches/*.patch | sha1sum | cut -c1-8)"
  [[ "paquet-$set_id" == "$MPV_BRANCH" ]] || {
    echo "les correctifs de deps/mpv-patches ont changé (paquet-$set_id) : MPV_BRANCH et deps.sh sont à suivre" >&2; exit 1; }
  if ! git -C "$sources/mpv" rev-parse -q --verify "$MPV_BRANCH" >/dev/null; then
    git -C "$sources/mpv" switch -q -c "$MPV_BRANCH"
    git -C "$sources/mpv" -c user.name=tentacle -c user.email=tentacle@localhost am -q "$here"/../deps/mpv-patches/*.patch
  fi
}

# DANS l'image : les outils, Wayland 1.23 et les en-têtes Vulkan, `deps.sh`, puis ce qui s'embarque.
inside() {
  export DEBIAN_FRONTEND=noninteractive
  # Un serveur muet ne fige pas la construction (vécu : 7 min sans un octet) : délai court, reprises.
  printf 'Acquire::Retries "5";\nAcquire::http::Timeout "30";\nAcquire::https::Timeout "30";\n' >/etc/apt/apt.conf.d/80tentacle
  # Les paquets `-dev` : le dépôt courant d'Ubuntu 24.04 (signé ; une LTS n'y reçoit que des
  # correctifs), ou un instantané daté si TENTACLE_APT_SNAPSHOT le demande. L'instantané se sert en
  # HTTPS et l'image n'a pas de certificats : apt vérifie alors TLS avec le magasin de l'hôte, monté
  # en lecture seule, le temps d'installer ceux de l'instantané (ceux du dépôt courant le casseraient :
  # une libssl plus récente que celle qu'attend sa libssl-dev).
  local snap=()
  if [[ -n "${TENTACLE_APT_SNAPSHOT:-}" ]]; then
    snap=(--snapshot "$TENTACLE_APT_SNAPSHOT")
    { apt-get update -qq "${snap[@]}" -o Acquire::https::CAInfo=/run/host-ca.crt
      apt-get install -y -qq --no-install-recommends "${snap[@]}" -o Acquire::https::CAInfo=/run/host-ca.crt \
        ca-certificates; } >/dev/null
  fi
  apt-get update -qq "${snap[@]}"
  apt-get install -y -qq --no-install-recommends "${snap[@]}" \
    build-essential git ca-certificates pkg-config meson ninja-build cmake nasm python3 \
    libssl-dev zlib1g-dev libbz2-dev libva-dev libdrm-dev libvulkan-dev libegl-dev libgl-dev \
    libass-dev liblcms2-dev libuchardet-dev libcurl4-openssl-dev libasound2-dev libpulse-dev \
    libpipewire-0.3-dev libxkbcommon-dev libffi-dev libexpat1-dev libxml2-dev >/dev/null
  git config --global --add safe.directory '*'
  local logs="$out/logs"; mkdir -p "$logs"
  local multi; multi="lib/$(dpkg-architecture -qDEB_HOST_MULTIARCH)"
  echo "== wayland 1.23 (édition de liens), en-têtes Vulkan" >&2
  { rm -rf /tmp/wl /tmp/wlp /tmp/vkh
    meson setup /tmp/wl "$sources/wayland" --prefix=/usr/local --libdir="$multi" --buildtype=release \
      -Ddocumentation=false -Dtests=false -Ddtd_validation=false
    ninja -C /tmp/wl install
    meson setup /tmp/wlp "$sources/wayland-protocols" --prefix=/usr/local -Dtests=false
    ninja -C /tmp/wlp install
    # Les en-têtes Vulkan du sous-module de libplacebo (FFmpeg demande ≥ 1.3.277, Ubuntu 24.04 a
    # 1.3.275) : à la place de ceux de l'image, registre `vk.xml` compris.
    cmake -S "$sources/libplacebo/3rdparty/Vulkan-Headers" -B /tmp/vkh -DCMAKE_INSTALL_PREFIX=/usr
    cmake --install /tmp/vkh
    ldconfig; } >"$logs/host-libs.log" 2>&1
  TENTACLE_DEPS_SOURCES="$sources" TENTACLE_LINUX_DEPS="$out" TENTACLE_JOBS="${TENTACLE_JOBS:-$(nproc)}" \
    bash "$here/deps.sh" "$repo"
  bundle_and_check
  # docker (la CI) écrit en root : rendre les fichiers à qui a lancé. podman sans racine : déjà à lui.
  [[ -z "${HOST_OWNER:-}" ]] || chown -R "$HOST_OWNER" "$out"
}

# Range les bibliothèques `bundle` et `fallback` de `system-libs.txt`, refuse toute bibliothèque inconnue.
bundle_and_check() {
  local prefix="$out/prefix" b="$out/bundle" soname role pkgs file pending seen=" "
  rm -rf "$b" && mkdir -p "$b/lib" "$b/licenses"
  : >"$b/packages.txt"
  pending="$(find "$prefix/lib" -maxdepth 1 -name '*.so*' -type f)"
  while [[ -n "$pending" ]]; do
    local next=""
    for file in $pending; do
      for soname in $(readelf -d "$file" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'); do
        [[ "$seen" == *" $soname "* ]] && continue
        seen+="$soname "
        [[ -e "$prefix/lib/$soname" ]] && continue
        read -r role pkgs < <(awk -v s="$soname" '$1 == s { $1 = ""; print; exit }' "$here/system-libs.txt") || true
        case "${role:-}" in
          system) ;;
          bundle | fallback)
            local real dest="$b/lib"; [[ "$role" == bundle ]] || dest="$b/fallback"
            real="$(ldconfig -p | awk -v s="$soname" '$1 == s { print $NF; exit }')"
            mkdir -p "$dest" && cp -L "$real" "$dest/$soname"
            cp "/usr/share/doc/$pkgs/copyright" "$b/licenses/$pkgs.txt"
            dpkg-query -W -f '${Package} ${Version} (source : ${source:Package} ${source:Version})\n' "$pkgs" >>"$b/packages.txt"
            next+=" $dest/$soname" ;;
          *) echo "bibliothèque inconnue : $soname (demandée par $(basename "$file")) — à ranger dans system-libs.txt" >&2; exit 1 ;;
        esac
      done
    done
    pending="$next"
  done
  # Le plancher : la glibc la plus récente demandée ; et les symboles de Wayland 1.23 (voir l'en-tête).
  local floor wl
  floor="$(objdump -T "$prefix"/lib/*.so.* "$b"/lib/* "$b"/fallback/* | grep -oE 'GLIBC_[0-9.]+' | sort -uV | tail -1)"
  wl="$(nm -D --undefined-only "$prefix/lib/libmpv.so.2" | awk '$2 ~ /^wl_(display_create_queue_with_name|display_dispatch_queue_timeout|display_dispatch_timeout|proxy_get_queue|proxy_get_display|event_queue_get_name|display_set_max_buffer_size)$/ { print $2 }' | sort | tr '\n' ' ')"
  [[ "$wl" == "wl_display_create_queue_with_name " || -z "$wl" ]] || { echo "libmpv importe des symboles de Wayland 1.23 que wl-compat.c ne fournit pas : $wl" >&2; exit 1; }
  { echo "Chaîne de lecture du bureau Tentacle TV pour Linux ($arch) — sources et offre des sources."
    echo
    echo "Construite par apps/desktop/packaging/linux/chain.sh (dépôt https://github.com/Knaox/Tentacle-TV,"
    echo "au tag de la version) dans l'image $IMAGE,"
    echo "paquets d'Ubuntu : ${TENTACLE_APT_SNAPSHOT:+instantané }${TENTACLE_APT_SNAPSHOT:-dépôt courant du $(date -u +%F)}. Plancher : $floor."
    echo
    echo "Bibliothèques construites (LGPL pour mpv et FFmpeg, sans composant GPL ni nonfree) :"
    while read -r name url commit; do [[ -n "$name" ]] && echo "  $name — $url @ $commit"; done <<<"$PINS"
    echo "  mpv porte en plus les correctifs du dépôt : apps/desktop/packaging/deps/mpv-patches/ et mpv-patches-linux/."
    echo
    echo "Bibliothèques d'Ubuntu embarquées telles quelles (source : « apt source <paquet>=<version> »,"
    echo "ou https://launchpad.net/ubuntu/+source/<source>/<version>) :"
    sort -u "$b/packages.txt" | sed 's/^/  /'
    echo
    echo "Chacune est une bibliothèque DYNAMIQUE de usr/lib : on peut la remplacer par une version modifiée."
    echo "Les sources exactes de ce paquet s'obtiennent aussi sur demande, pendant trois ans, à l'adresse du dépôt."
  } >"$b/SOURCES.txt"
  rm -f "$b/packages.txt"
  echo "Embarqué : $(find "$b/lib" -type f -printf '%f ') · secours : $(find "$b/fallback" -type f -printf '%f ') — plancher $floor" >&2
}

case "${1:-}" in
  --inside) inside; exit 0 ;;
  --sources) fetch_sources; exit 0 ;;
  "") ;;
  *) echo "usage : chain.sh [--sources]" >&2; exit 2 ;;
esac
fetch_sources
engine="${TENTACLE_CONTAINER_ENGINE:-$(command -v podman >/dev/null 2>&1 && echo podman || echo docker)}"
extra=()
if [[ "$engine" == podman ]]; then extra+=(--security-opt label=disable); else extra+=(-e "HOST_OWNER=$(id -u):$(id -g)"); fi
# Le magasin de certificats de l'hôte (Debian, Ubuntu, Fedora ; sinon OpenSSL) : pour le premier appel d'apt.
for ca in /etc/ssl/certs/ca-certificates.crt /etc/ssl/cert.pem; do
  [[ -f "$ca" ]] && break
done
mkdir -p "$out"
"$engine" run --rm "${extra[@]}" -v "$repo:$repo:ro" -v "$out:$out" -v "$(readlink -f "$ca"):/run/host-ca.crt:ro" \
  -e TENTACLE_LINUX_DEPS="$out" -e TENTACLE_JOBS="${TENTACLE_JOBS:-}" -e TENTACLE_APT_SNAPSHOT="${TENTACLE_APT_SNAPSHOT:-}" "$IMAGE" bash "$here/chain.sh" --inside
echo "Chaîne : $out/prefix ($(du -sh "$out/prefix/lib" | cut -f1)), embarqué : $out/bundle/lib"
