#!/bin/sh
# La matrice « IMAGES JUSTES » du lecteur : ce que montre le décodeur d'office est-il l'image du logiciel ?
# Fabrique six mires de 12 s avec le ffmpeg du système (H.264 avec images B, H.264 10 bits, HEVC 8 et
# 10 bits, AV1, VP9), puis joue l'épreuve `exact` de `player_bench` sur chacune : une ligne par flux, code 1
# à la moindre image fausse. À rejouer dès que la liste `hwdec`, la chaîne ou un pilote changent — le 3 déc.
# 2026, le H.264 décodé par Vulkan Video (pilote NVIDIA) était faux sans qu'une seule image soit perdue.
#
#   bench/exact-matrix.sh [dossier des mires]      (défaut : ~/.cache/tentacle-desktop/bench-media/exact)
#
# - le banc : $TENTACLE_PLAYER_BENCH_BIN, sinon $CARGO_TARGET_DIR/fast/examples/player_bench
#   (`cargo build --profile fast -p tentacle-gpui-player --features bench --example player_bench`) ;
# - Linux : dans la session Wayland où le banc doit PARAÎTRE — sa fenêtre s'ouvre au premier plan et doit
#   rester visible (une fenêtre masquée ne reçoit plus d'images : le témoin compare alors des images
#   périmées). Pour ne rien montrer à personne : un KWin VIRTUEL (`kwin_wayland --virtual`), et VÉRIFIER
#   que WAYLAND_DISPLAY le désigne avant de lancer. La chaîne du fork dans LD_LIBRARY_PATH comme
#   `apps/desktop/run.sh` la pose ; `ZED_DEVICE_ID=<id PCI>` choisit la carte de la page, donc celle de mpv.
set -eu
media="${1:-$HOME/.cache/tentacle-desktop/bench-media/exact}"
bin="${TENTACLE_PLAYER_BENCH_BIN:-${CARGO_TARGET_DIR:?CARGO_TARGET_DIR ou TENTACLE_PLAYER_BENCH_BIN}/fast/examples/player_bench}"
[ -x "$bin" ] || { echo "banc introuvable : $bin" >&2; exit 2; }
echo "session : WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-(aucune)}" >&2
command -v ffmpeg >/dev/null || { echo "ffmpeg absent : les mires ne peuvent pas être fabriquées" >&2; exit 2; }
mkdir -p "$media"

make() {  # make <fichier> <options de ffmpeg…> : une mire animée 1080p, 24 i/s, 12 s
  out="$media/$1"; shift
  # Le ffmpeg du SYSTÈME, avec SES bibliothèques : la chaîne du lecteur (LD_LIBRARY_PATH) n'a aucun encodeur.
  [ -f "$out" ] || env -u LD_LIBRARY_PATH ffmpeg -nostdin -hide_banner -loglevel error -y \
    -f lavfi -i "testsrc2=s=1920x1080:r=24" -t 12 "$@" "$out"
}
# Le H.264 qui a fauté : x264 « veryfast » (celui des transcodages de Jellyfin), des images B.
make h264-images-b.mp4  -c:v libx264 -preset veryfast -pix_fmt yuv420p
make h264-10-bits.mkv   -c:v libx264 -preset ultrafast -pix_fmt yuv420p10le
make hevc-8-bits.mkv    -c:v libx265 -preset veryfast -pix_fmt yuv420p -x265-params log-level=error
make hevc-10-bits.mkv   -c:v libx265 -preset veryfast -pix_fmt yuv420p10le -x265-params log-level=error
make av1.mkv            -c:v libsvtav1 -preset 10 -pix_fmt yuv420p -svtav1-params lp=4
make vp9.webm           -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -row-mt 1 -pix_fmt yuv420p -b:v 6M

failed=0
for file in h264-images-b.mp4 h264-10-bits.mkv hevc-8-bits.mkv hevc-10-bits.mkv av1.mkv vp9.webm; do
  log="$media/${file%.*}.log"
  code=0
  TENTACLE_PLAYER_BENCH=exact TENTACLE_PLAYER_FILE="$media/$file" TENTACLE_BENCH_STEP="${TENTACLE_BENCH_STEP:-0.7}" \
    TENTACLE_BENCH_PLAY_SECS=11 "$bin" > "$log" 2>&1 || code=$?
  decoder="$(sed -n 's/.*hwdec-current \([^ ]*\) ;.*/\1/p' "$log" | head -1)"
  verdict="$(grep -E '^(OK|ÉCHEC) +les images montrées|verdict' "$log" | tail -1 | cut -c1-110)"
  printf '%-18s %-10s %s\n' "$file" "${decoder:-?}" "${verdict:-pas de verdict (code $code) : $log}"
  [ "$code" -eq 0 ] || failed=1
done
exit "$failed"
