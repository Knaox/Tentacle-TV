#!/usr/bin/env bash
# L'essai d'UNE distribution, DANS son conteneur (lancé par `distro-matrix.sh`, jamais à la main sur un
# poste : il installe des paquets en root). Tout ce qu'il voit va dans /bench/out :
#   result.tsv   une ligne par épreuve : <épreuve> <OK|KO|AVIS|—> <détail>
#   *.log, *.png les journaux de l'app, les sorties d'outils, les captures
#
#   distro-matrix-inside.sh appimage   l'AppImage montée en /bench/app.AppImage
#   distro-matrix-inside.sh deb        le paquet en /bench/app.deb (Debian, Ubuntu)
#
# Rien n'est fait sur un écran : Xvfb (X11, avec openbox) et
# sway sans écran (Wayland), le Vulkan logiciel de Mesa (lavapipe), aucun son (TENTACLE_MUTE=1), profil et coffre jetables.
set -uo pipefail
mode="${1:-appimage}"
out=/bench/out
mkdir -p "$out"
: >"$out/result.tsv"
# shellcheck disable=SC1091
. /etc/os-release
res() { printf '%s\t%s\t%s\n' "$1" "$2" "$3" >>"$out/result.tsv"; echo "[$1] $2 — $3" >&2; }
res distribution — "${PRETTY_NAME:-$ID} · glibc $(getconf GNU_LIBC_VERSION 2>/dev/null | cut -d' ' -f2)"

family=""
case "$ID ${ID_LIKE:-}" in
  *debian* | *ubuntu*) family=apt ;;
  *fedora*) family=dnf ;;
  *arch*) family=pacman ;;
  *suse*) family=zypper ;;
esac
[[ -n "$family" ]] || { res famille KO "gestionnaire de paquets inconnu ($ID)"; exit 0; }
refreshed=0
# Installe chaque paquet SÉPARÉMENT : un nom absent d'une distribution ne bloque pas les autres.
pkg_install() {
  local p missing=()
  if [[ "$refreshed" == 0 ]]; then
    case "$family" in
      apt) export DEBIAN_FRONTEND=noninteractive; apt-get update -qq >/dev/null 2>&1 ;;
      pacman) pacman -Sy --noconfirm >/dev/null 2>&1 ;;
      zypper) zypper -q refresh >/dev/null 2>&1 ;;
    esac
    refreshed=1
  fi
  for p in "$@"; do
    case "$family" in
      apt) apt-get install -y -qq --no-install-recommends "$p" >/dev/null 2>&1 ;;
      dnf) dnf install -y -q --setopt=install_weak_deps=False "$p" >/dev/null 2>&1 ;;
      pacman) pacman -S --noconfirm --needed "$p" >/dev/null 2>&1 ;;
      zypper) zypper -q install -y --no-recommends "$p" >/dev/null 2>&1 ;;
    esac || missing+=("$p")
  done
  [[ ${#missing[@]} == 0 ]] || echo "${missing[*]}" >>"$out/missing-packages.txt"
}

# Le socle d'un bureau (ce que `system-libs.txt` attend), nommé par famille. apt : lu dans
# system-libs.txt lui-même (la première alternative que la distribution connaît).
socle() {
  case "$family" in
    apt)
      local alts a
      pkg_install apt-utils >/dev/null 2>&1
      while read -r alts; do
        for a in ${alts//|/ }; do
          apt-cache show "$a" >/dev/null 2>&1 && { pkg_install "$a"; break; }
        done
      done < <(awk '$2 == "system" || $2 == "fallback" { $1 = $2 = ""; sub(/^ +/, ""); print }' /bench/scripts/system-libs.txt | sort -u) ;;
    dnf) pkg_install libwayland-client libwayland-cursor libwayland-egl libxkbcommon libxkbcommon-x11 libxcb \
      vulkan-loader libglvnd-egl libva libdrm alsa-lib pulseaudio-libs pipewire-libs openssl-libs libcurl \
      fontconfig freetype harfbuzz fribidi ;;
    pacman) pkg_install wayland libxkbcommon libxkbcommon-x11 libxcb vulkan-icd-loader libglvnd libva libdrm \
      alsa-lib libpulse libpipewire curl fontconfig freetype2 harfbuzz fribidi ;;
    zypper) pkg_install libwayland-client0 libwayland-cursor0 libwayland-egl1 libxkbcommon0 libxkbcommon-x11-0 \
      libxcb1 libvulkan1 libEGL1 libva2 libva-drm2 libva-wayland2 libdrm2 libasound2 libpulse0 \
      libpipewire-0_3-0 libopenssl3 libcurl4 fontconfig libfreetype6 libharfbuzz0 libfribidi0 ;;
  esac
}
# Les outils du banc : X11 (Xvfb, openbox), Wayland sans écran (sway + grim : weston --backend=headless
# n'a pas de wl_seat, et GPUI panique sans lui), Vulkan logiciel, capture.
tools() {
  case "$family" in
    apt) pkg_install binutils file procps xvfb xauth openbox imagemagick x11-utils sway grim desktop-file-utils \
      mesa-vulkan-drivers ;;
    dnf) pkg_install binutils file procps-ng xorg-x11-server-Xvfb openbox ImageMagick xwininfo xprop sway grim \
      desktop-file-utils mesa-vulkan-drivers ;;
    pacman) pkg_install binutils file procps-ng xorg-server-xvfb openbox imagemagick xorg-xwininfo xorg-xprop sway grim \
      desktop-file-utils vulkan-swrast ;;
    zypper) pkg_install binutils file procps xvfb-run xorg-x11-server-Xvfb openbox ImageMagick xwininfo xprop sway grim \
      desktop-file-utils Mesa-vulkan-device-select libvulkan_lvp ;;
  esac
}
fonts() {
  case "$family" in
    apt) pkg_install fonts-dejavu-core fonts-noto-color-emoji ;;
    dnf) pkg_install dejavu-sans-fonts google-noto-color-emoji-fonts ;;
    pacman) pkg_install ttf-dejavu noto-fonts-emoji ;;
    zypper) pkg_install dejavu-fonts google-noto-coloremoji-fonts ;;
  esac
}

# `ldd` de chaque binaire du paquet : les « not found » (<nom du relevé>).
links() {
  local tag="$1" dir="$2" f miss
  : >"$out/ldd-$tag.txt"
  for f in "$dir"/usr/bin/tentacle "$dir"/usr/bin/tentacle-update "$dir"/usr/lib/*.so*; do
    [[ -f "$f" ]] || continue
    ldd "$f" 2>&1 | grep -E 'not found|version .* not found' | sed "s|^|$(basename "$f"): |" >>"$out/ldd-$tag.txt"
  done
  # « libfoo.so => not found », ou « version `GLIBC_2.38' not found » (guillemet ouvrant ` fermant ').
  miss="$(grep -oE "[^[:space:]]+ => not found|version \`[^']+' not found" "$out/ldd-$tag.txt" \
    | sed -E "s/ => not found//; s/^version \`//; s/' not found\$//" | sort -u | tr '\n' ' ')"
  # Ce que le paquet porte en SECOURS (usr/lib/fallback, pris par AppRun quand le système ne l'a pas) n'est pas un manque.
  local m rest="" helped=""
  for m in $miss; do
    if [[ -e "$dir/usr/lib/fallback/$m" ]]; then helped+="$m "; else rest+="$m "; fi
  done
  if [[ -n "$rest" ]]; then res "liens ($tag)" KO "$rest${helped:+· secours du paquet : $helped}"
  else res "liens ($tag)" OK "aucun « not found »${helped:+ hors secours du paquet ($helped)}"; fi
}

# Lance la commande (<épreuve> <attente s> <commande…>) dans la session ouverte, capture, arrête.
run_app() {
  local tag="$1" wait="$2"; shift 2
  local profile; profile="$(mktemp -d)"
  # Une app lancée sous `nobody` (sway d'avant 1.8, voir wayland_session) écrit son profil quand même.
  [[ -z "${RUN_AS:-}" ]] || chown 65534:65534 "$profile"
  # Son propre groupe de processus (setsid) : l'arrêt emporte aussi l'enfant du runtime de l'AppImage.
  setsid env TENTACLE_MUTE=1 TENTACLE_DATA_DIR="$profile" TENTACLE_VAULT=memory RUST_BACKTRACE=1 "$@" \
    >"$out/app-$tag.log" 2>&1 &
  local pid=$! t=0
  while (( t < wait )) && kill -0 "$pid" 2>/dev/null; do sleep 1; t=$((t + 1)); done
  if ! kill -0 "$pid" 2>/dev/null; then
    wait "$pid"; local rc=$?
    res "$tag" KO "s'arrête au bout de ${t} s (code $rc) : $(grep -m1 -iE 'error|panic|not found|cannot|impossible' "$out/app-$tag.log" | cut -c1-160)"
    return 1
  fi
  capture "$tag"
  local seen="${SEEN:-}"
  local verdict=OK; [[ "$seen" != *NOIRE* ]] || verdict=AVIS
  res "$tag" "$verdict" "en vie à ${wait} s${seen:+ · $seen} · capture $tag.png"
  kill -- -"$pid" 2>/dev/null; sleep 2; kill -9 -- -"$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
  return 0
}
capture() {  # capture <épreuve> : selon la session ouverte (X11 : DISPLAY, Wayland : sway)
  SEEN=""
  if [[ -n "${DISPLAY:-}" ]]; then
    SEEN="$(xwininfo -root -tree 2>/dev/null | grep -ciE '"tentacle' ) fenêtre(s) « tentacle »"
    xwininfo -root -tree >"$out/$1-windows.txt" 2>&1
    # La classe (ce que relie StartupWMClass) et l'icône de la fenêtre (_NET_WM_ICON : barre des tâches X11).
    local win; win="$(xwininfo -root -tree | grep -iE '"tentacle' | grep -oE '0x[0-9a-f]+' | head -1)"
    [[ -n "$win" ]] && xprop -id "$win" WM_CLASS _NET_WM_NAME _NET_WM_PID >"$out/$1-xprop.txt" 2>&1
    [[ -n "$win" ]] && SEEN+=" · $(xprop -id "$win" WM_CLASS | sed 's/.*= //') · _NET_WM_ICON : $(xprop -id "$win" _NET_WM_ICON 2>/dev/null | grep -q 'not found\|no such' && echo absente || echo présente)"
    import -display "$DISPLAY" -window root "$out/$1.png" 2>>"$out/$1-capture.log"
  elif [[ -n "${WAYLAND_DISPLAY:-}" ]]; then
    grim "$out/$1.png" >>"$out/$1-capture.log" 2>&1
    SEEN="$(swaymsg -t get_tree 2>/dev/null | grep -c '"app_id": "tentacle')" ; SEEN="$SEEN fenêtre(s) « tentacle »"
  fi
  # Une fenêtre en vie n'est pas une fenêtre dessinée : le centre de la capture tout noir le dit
  # (vu le 06/12 : X11 sous Xvfb avec le lavapipe de Mesa 22-23, Ubuntu 22.04 et Debian 12).
  local im max; im="$(command -v magick || command -v convert || true)"
  if [[ -n "$im" && -f "$out/$1.png" ]]; then
    max="$("$im" "$out/$1.png" -gravity center -crop 50%x50%+0+0 +repage -format '%[fx:maxima]' info: 2>/dev/null)"
    [[ "$max" == 0 ]] && SEEN+=" · capture NOIRE (rien de dessiné)"
  fi
  return 0
}
x11_session() {  # x11_session <épreuve> <commande…>
  local tag="$1"; shift
  Xvfb :99 -screen 0 1600x1000x24 -nolisten tcp >"$out/xvfb.log" 2>&1 &
  local xpid=$!; sleep 2
  DISPLAY=:99 openbox >"$out/openbox.log" 2>&1 &
  local wpid=$!; sleep 1
  DISPLAY=:99 run_app "$tag" 30 env -u WAYLAND_DISPLAY DISPLAY=:99 "$@"
  kill "$wpid" "$xpid" 2>/dev/null; wait "$wpid" "$xpid" 2>/dev/null
}
wayland_session() {
  local tag="$1"; shift
  export XDG_RUNTIME_DIR=/tmp/xdg; mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
  printf 'output HEADLESS-1 resolution 1600x1000\n' >/tmp/sway.conf
  # Une copie sans capacités de fichier (Fedora pose cap_sys_nice sur sway : refusé sans racine).
  cp "$(command -v sway)" /tmp/sway
  # sway d'avant 1.8 (Ubuntu 22.04, Debian 12) refuse de tourner en root (« Unable to drop root ») :
  # alors sway ET l'app tournent sous `nobody` (setpriv), dans un dossier d'exécution à lui.
  local as=() wpid t sock
  for attempt in root nobody; do
    if [[ "$attempt" == nobody ]]; then
      grep -q 'Unable to drop root' "$out/sway.log" || break
      as=(setpriv --reuid=65534 --regid=65534 --clear-groups env HOME=/tmp/home-nobody)
      mkdir -p /tmp/home-nobody && chown 65534:65534 /tmp/home-nobody "$XDG_RUNTIME_DIR"
    fi
    "${as[@]}" env WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
      /tmp/sway --unsupported-gpu -c /tmp/sway.conf >"$out/sway.log" 2>&1 &
    wpid=$! t=0 sock=""
    while (( t < 10 )) && [[ -z "$sock" ]] && kill -0 "$wpid" 2>/dev/null; do
      sleep 1; t=$((t + 1)); for f in "$XDG_RUNTIME_DIR"/wayland-[0-9]; do [[ -S "$f" ]] && sock="${f##*/}"; done
    done
    [[ -n "$sock" ]] && break
  done
  if [[ -z "$sock" ]]; then res "$tag" — "sway sans écran ne démarre pas ici ($(tail -1 "$out/sway.log" | cut -c1-120))"; kill "$wpid" 2>/dev/null; return; fi
  export SWAYSOCK; SWAYSOCK="$(ls "$XDG_RUNTIME_DIR"/sway-ipc.* 2>/dev/null | head -1)"
  WAYLAND_DISPLAY="$sock" RUN_AS="${as[*]}" run_app "$tag" 30 "${as[@]}" env -u DISPLAY WAYLAND_DISPLAY="$sock" "$@"
  kill "$wpid" 2>/dev/null; wait "$wpid" 2>/dev/null; rm -f "$XDG_RUNTIME_DIR"/wayland-*
}

glibc_floor() {  # glibc_floor <AppDir>
  local floor have
  floor="$(sed 's/^GLIBC_//' "$1/usr/share/tentacle/glibc-floor" 2>/dev/null)"
  have="$(getconf GNU_LIBC_VERSION | cut -d' ' -f2)"
  if [[ "$(printf '%s\n%s\n' "$floor" "$have" | sort -V | head -1)" == "$floor" ]]; then
    res plancher OK "glibc $have ≥ $floor"; return 0
  fi
  res plancher AVIS "glibc $have < $floor : le paquet ne peut pas tourner ici"
  return 1
}

desktop_entry() {  # desktop_entry <fichier .desktop> <nom de l'icône> <racine des icônes>
  if desktop-file-validate "$1" >"$out/desktop-validate.txt" 2>&1; then
    res "entrée de bureau" OK "$(basename "$1") valide"
  else
    res "entrée de bureau" KO "$(head -2 "$out/desktop-validate.txt" | tr '\n' ' ' | cut -c1-160)"
  fi
  local sizes; sizes="$(find "$3" -path "*/hicolor/*/apps/$2.png" -o -path "*/hicolor/*/apps/$2.svg" 2>/dev/null | sed 's|.*/hicolor/||; s|/apps/.*||' | sort -V | tr '\n' ' ')"
  if [[ -n "$sizes" ]]; then res icônes OK "hicolor : $sizes"; else res icônes KO "aucune icône $2 sous $3"; fi
}

case "$mode" in
  appimage)
    cp /bench/app.AppImage /tmp/app.AppImage && chmod +x /tmp/app.AppImage
    # 1. Sans FUSE (le conteneur n'a ni /dev/fuse ni fusermount) : ce que voit quelqu'un qui double-clique.
    timeout 20 /tmp/app.AppImage >"$out/fuse.log" 2>&1; rc=$?
    res "sans FUSE" AVIS "code $rc : $(grep -m1 -iE 'fuse|mount' "$out/fuse.log" | cut -c1-150)"
    ( cd /tmp && /tmp/app.AppImage --appimage-extract >/dev/null 2>&1 )
    app=/tmp/squashfs-root
    [[ -x "$app/AppRun" ]] || { res extraction KO "--appimage-extract n'a rien donné"; exit 0; }
    # 2. Image nue : ce qui manque à une installation minimale (avis, pas un défaut).
    links nu "$app"
    socle
    links socle "$app"
    tools
    glibc_floor "$app"; floor_ok=$?
    # 3. Le message du plancher (AppRun) : ce que dit le paquet là où la glibc est trop vieille.
    if [[ "$floor_ok" != 0 ]]; then
      timeout 20 env -u DISPLAY -u WAYLAND_DISPLAY "$app/AppRun" >"$out/floor-message.log" 2>&1; rc=$?
      res "message du plancher (paquet)" AVIS "code $rc : $(head -2 "$out/floor-message.log" | tr '\n' ' ' | cut -c1-200)"
      # Le lanceur du dépôt (`AppRun.sh`), posé à la place de celui du paquet : ce que dira le prochain.
      install -m 755 /bench/scripts/AppRun.sh "$app/AppRun"
      timeout 20 env -u DISPLAY -u WAYLAND_DISPLAY "$app/AppRun" >"$out/floor-message-repo.log" 2>&1; rc=$?
      res "message du plancher (dépôt)" AVIS "code $rc : $(head -2 "$out/floor-message-repo.log" | tr '\n' ' ' | cut -c1-200)"
    fi
    desktop_entry "$app/tentacle.desktop" tentacle "$app/usr/share/icons"
    [[ "$floor_ok" == 0 ]] || exit 0
    # 4. X11 sans police du système (avant fonts) puis avec, puis Wayland ; par --appimage-extract-and-run.
    # Aucune police du système (une configuration fontconfig vide) : seules celles de l'exécutable.
    printf '<?xml version="1.0"?>\n<fontconfig></fontconfig>\n' >/tmp/no-fonts.conf
    x11_session "x11 sans polices" env FONTCONFIG_FILE=/tmp/no-fonts.conf /tmp/app.AppImage --appimage-extract-and-run
    fonts
    res polices — "$(fc-list 2>/dev/null | wc -l) police(s) · emoji : $(fc-list 2>/dev/null | grep -ci emoji)"
    x11_session x11 /tmp/app.AppImage --appimage-extract-and-run
    wayland_session wayland /tmp/app.AppImage --appimage-extract-and-run
    ;;
  deb)
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq >/dev/null 2>&1; refreshed=1
    cp /bench/app.deb /tmp/app.deb
    # Sans -qq : en cas de refus, apt dit quelle dépendance manque (« Depends: libc6 (>= 2.38) … »).
    if apt-get install -y --no-install-recommends /tmp/app.deb >"$out/deb-install.log" 2>&1; then
      res "deb : installation" OK "les Depends suffisent (sans Recommends)"
    else
      res "deb : installation" AVIS "$(grep -m1 -E 'Depends: |^E:' "$out/deb-install.log" | tr '\n' ' ' | cut -c1-200)"
      exit 0
    fi
    links deb /opt/tentacle-tv
    tools
    desktop_entry /usr/share/applications/tentacle-tv.desktop tentacle-tv /usr/share/icons
    fonts
    x11_session "deb x11" /usr/bin/tentacle-tv
    wayland_session "deb wayland" /usr/bin/tentacle-tv
    ;;
esac
