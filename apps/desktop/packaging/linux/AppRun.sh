#!/bin/sh
# L'app trouve sa libmpv à côté d'elle, et chaque bibliothèque de usr/lib trouve ses voisines par son
# RUNPATH ($ORIGIN) : rien à poser dans l'environnement. Seule exception, les bibliothèques de SECOURS
# (usr/lib/fallback : OpenSSL 3) — prises seulement si le système n'a pas la sienne (Arch : OpenSSL 4).
here="$(dirname "$(readlink -f "$0")")"
# Le plancher : une glibc plus vieille que celle du paquet ferait dire au chargeur « GLIBC_2.35 not
# found » (sur un terminal que personne ne voit depuis le menu). On le dit en clair, et en fenêtre.
floor="$(sed 's/^GLIBC_//' "$here/usr/share/tentacle/glibc-floor" 2>/dev/null)"
have="$(getconf GNU_LIBC_VERSION 2>/dev/null | sed 's/^glibc //')"
# `--build-info` ne fait que décrire le binaire (glibc 2.35 lui suffit) : la CI le lance sur ubuntu-22.04.
if [ -n "$floor" ] && [ -n "$have" ] && [ "${TENTACLE_SKIP_GLIBC_CHECK:-0}" != 1 ] && [ "${1:-}" != --build-info ] &&
  awk -v a="$have" -v b="$floor" 'BEGIN { split(a, x, "."); split(b, y, "."); exit !(x[1] < y[1] || (x[1] == y[1] && x[2] < y[2])) }'; then
  msg="Tentacle TV demande la glibc $floor ou plus récente ; ce système a la $have : il faut une distribution plus récente.
Tentacle TV needs glibc $floor or newer; this system has $have: a newer distribution is required."
  echo "$msg" >&2
  if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ] && [ ! -t 2 ]; then
    if command -v zenity >/dev/null 2>&1; then zenity --error --title="Tentacle TV" --text="$msg" 2>/dev/null
    elif command -v kdialog >/dev/null 2>&1; then kdialog --title "Tentacle TV" --error "$msg" 2>/dev/null
    elif command -v notify-send >/dev/null 2>&1; then notify-send -a "Tentacle TV" "Tentacle TV" "$msg" 2>/dev/null
    fi
  fi
  exit 1
fi
for lib in "$here"/usr/lib/fallback/*; do
  [ -e "$lib" ] || continue
  name="$(basename "$lib")"; found=0
  for dir in /usr/lib64 /lib64 /usr/lib/x86_64-linux-gnu /lib/x86_64-linux-gnu /usr/lib/aarch64-linux-gnu /usr/lib /lib; do
    [ -e "$dir/$name" ] && found=1 && break
  done
  if [ "$found" = 0 ]; then
    export LD_LIBRARY_PATH="$here/usr/lib/fallback${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    break
  fi
done
exec "$here/usr/bin/tentacle" "$@"
