#!/bin/bash
# La matrice X11 : chaque environnement du banc, le parcours entier, une ligne par étape.
#
#   apps/desktop/bench/x11/matrice.sh <dossier> [environnement …]
#
# Environnements (tous par défaut) : kwin, openbox, xfwm4, xfwm4-nocomp, none, openbox-192, openbox-144.
# Le profil : une copie de $X11_PROFILE_SOURCE (un profil de banc CONNECTÉ, jamais celui de l'utilisateur ;
# sans lui, les étapes connectées sont « sautées »). Le binaire : celui de `x11.sh` (CARGO_TARGET_DIR…).
# Ports : 5810 à 5816 (X11_PORT_BASE pour d'autres). Chaque environnement se ferme après son parcours.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:?dossier des résultats}"; shift
envs=("$@"); [ ${#envs[@]} -eq 0 ] && envs=(kwin openbox xfwm4 xfwm4-nocomp none openbox-192 openbox-144)
base="${X11_PORT_BASE:-5810}"
mkdir -p "$out"
i=0
for env in "${envs[@]}"; do
  port=$((base + i)); i=$((i + 1))
  work="${X11_WORK_ROOT:-${XDG_CACHE_HOME:-$HOME/.cache}/tentacle-test/x11-bench}/$port"
  case "$env" in
    kwin) up=(up kwin "$port" 1920x1080 1) ;;
    openbox-192) up=(up xvfb "$port" openbox 3840x2160 192) ;;
    openbox-144) up=(up xvfb "$port" openbox 2560x1440 144) ;;
    *) up=(up xvfb "$port" "$env" 1920x1080 96) ;;
  esac
  bash "$here/x11.sh" down "$port" >/dev/null 2>&1
  bash "$here/x11.sh" "${up[@]}" >/dev/null || { echo "== $env : session impossible" | tee -a "$out/matrice.txt"; continue; }
  if [ -n "${X11_PROFILE_SOURCE:-}" ] && [ ! -d "$work/profil" ]; then
    cp -a "$X11_PROFILE_SOURCE" "$work/profil" && unlink "$work/profil/tentacle-profile.lock" 2>/dev/null
  fi
  bash "$here/x11.sh" app "$port" >/dev/null || { echo "== $env : app muette" | tee -a "$out/matrice.txt"; continue; }
  sleep 4
  echo "== $env (port $port)" | tee -a "$out/matrice.txt"
  python3 "$here/parcours.py" "$port" "$out/$env" | tee -a "$out/matrice.txt"
  bash "$here/x11.sh" down "$port" >/dev/null 2>&1
done
