#!/bin/sh
# La mesure de Damien (I-7, 30/11) : lancement → accueil → 60 s sans rien toucher → empreinte
# (la colonne « Mémoire » du Moniteur d'activité), ventilée ; et une capture de l'accueil (qualité).
#
#   apps/desktop/bench/mem_repos.sh <port> <session.json> <dossier> [VARIABLE=valeur …]
#
# Le binaire : $TENTACLE_GPUI_BIN, sinon $CARGO_TARGET_DIR/fast/tentacle-gpui (voir launch.sh).
# Écrit <dossier>/footprint.txt, vmmap.txt, etat.json, accueil.png (si le binaire a `bench`).
set -eu
port="$1"; session="$2"; out="$3"; shift 3
here="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$out"
line="$(sh "$here/launch.sh" "$port" "$session" "$@")"
pid="$(echo "$line" | sed 's/^pid=\([0-9]*\).*/\1/')"
ask() { python3 "$here/ask.py" "$port" "$@"; }
sleep 6
ask '{"op":"waitCalm","ms":20000}' >/dev/null || true
# La fenêtre des nouveautés (premier lancement d'un profil jetable) : Damien ne l'a plus, Échap.
for _ in 1 2 3; do ask '{"op":"key","key":"escape"}' >/dev/null || true; sleep 0.5; done
sleep 60
ask '{"op":"state"}' > "$out/etat.json"
footprint "$pid" > "$out/footprint.txt"
vmmap --summary "$pid" > "$out/vmmap.txt" 2>/dev/null || true
ask "{\"op\":\"shot\",\"path\":\"$out/accueil.png\"}" >/dev/null || true
ask '{"op":"quit"}' >/dev/null || true
sed -n 2p "$out/footprint.txt"
grep -E "IOSurface|IOAccelerator|Owned physical|MALLOC_SMALL" "$out/footprint.txt" || true
