#!/usr/bin/env bash
# La matrice des distributions du paquet Linux : chaque distribution dans une image NEUVE (podman),
# sans GPU, sans écran, sans FUSE ; l'app ouverte en X11 (Xvfb + openbox) et en Wayland (sway sans
# écran), Vulkan logiciel (lavapipe). Mode d'emploi et lecture des résultats : README.md.
#
#   distro-matrix.sh [options] <AppImage> <dossier de sortie>
#     --deb <fichier.deb>     essaie aussi ce .deb sur les distributions Debian et Ubuntu
#     --make-deb              fabrique ce .deb d'après l'AppImage (`deb.sh`, dans une Debian 13), puis l'essaie
#     --only "<clés>"         seulement ces distributions (clés de la liste DISTROS ci-dessous)
#     --jobs <n>              conteneurs en parallèle (défaut : 2)
#
# Sortie : <dossier>/<clé>/{result.tsv,*.log,*.png} et <dossier>/MATRIX.md (le tableau).
# Les conteneurs portent `--rm` et le nom `tentacle-matrix-<clé>` ; seules les images restent (podman rmi).
set -euo pipefail
{ # tout le script est lu avant d'agir (voir plus bas : les copies)
here="$(cd "$(dirname "$0")" && pwd)"
# <clé> <image>
DISTROS="
ubuntu-22.04      docker.io/library/ubuntu:22.04
debian-12         docker.io/library/debian:12
ubuntu-24.04      docker.io/library/ubuntu:24.04
ubuntu-25.10      docker.io/library/ubuntu:25.10
debian-13         docker.io/library/debian:13
fedora-43         registry.fedoraproject.org/fedora:43
fedora-44         registry.fedoraproject.org/fedora:44
archlinux         docker.io/library/archlinux:latest
opensuse-tw       registry.opensuse.org/opensuse/tumbleweed:latest
"
deb=""; make_deb=0; only=""; jobs=2
while [[ $# -gt 0 ]]; do
  case "$1" in
    --deb) deb="$(readlink -f "$2")"; shift 2 ;;
    --make-deb) make_deb=1; shift ;;
    --only) only="$2"; shift 2 ;;
    --jobs) jobs="$2"; shift 2 ;;
    -*) echo "option inconnue : $1" >&2; exit 2 ;;
    *) break ;;
  esac
done
[[ $# == 2 ]] || { sed -n '6,11p' "$0" >&2; exit 2; }
appimage="$(readlink -f "$1")"; out="$(mkdir -p "$2" && cd "$2" && pwd)"
[[ -f "$appimage" ]] || { echo "AppImage absente : $appimage" >&2; exit 2; }
command -v podman >/dev/null 2>&1 || { echo "podman manque" >&2; exit 2; }
# Les scripts, COPIÉS : bash lit un script au fil de l'exécution, une retouche du dépôt pendant un
# passage fausserait les conteneurs en cours.
scripts="$out/.scripts"; rm -rf "$scripts"; mkdir -p "$scripts"
cp "$here"/{distro-matrix-inside.sh,AppRun.sh,needs.sh,tree.sh,deb.sh,system-libs.txt} "$scripts/"
common=(--rm --security-opt label=disable -v "$scripts:/bench/scripts:ro")

# Le .deb, d'après l'AppImage : l'AppDir extrait, son `system-needs.txt` (`needs.sh`), puis `deb.sh`.
if [[ "$make_deb" == 1 ]]; then
  work="$out/deb-build"; rm -rf "$work"; mkdir -p "$work"
  ( cd "$work" && "$appimage" --appimage-extract >/dev/null ) && mv "$work/squashfs-root" "$work/AppDir"
  version="$(cat "$work/AppDir/VERSION")"
  # Le lanceur du dépôt à la place de celui de l'AppImage : le .deb essaie celui que livrera le prochain paquet.
  install -m 755 "$scripts/AppRun.sh" "$work/AppDir/AppRun"
  # Et les tailles d'icônes que pose `package.sh` (même boucle) : le .deb essaie l'intégration du prochain paquet.
  for icon in 32x32:32x32 64x64:64x64 128x128:128x128 128x128@2x:256x256; do
    mkdir -p "$work/AppDir/usr/share/icons/hicolor/${icon#*:}/apps"
    cp "$here/../icons/${icon%%:*}.png" "$work/AppDir/usr/share/icons/hicolor/${icon#*:}/apps/tentacle.png"
  done
  podman run "${common[@]}" -v "$work:/work" docker.io/library/debian:13 bash -c '
    set -e; export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq >/dev/null && apt-get install -y -qq --no-install-recommends patchelf binutils >/dev/null
    bash /bench/scripts/needs.sh /work/AppDir /work/system-needs.txt
    bash /bench/scripts/deb.sh /work/AppDir "$1" /work' _ "$version" | tee "$work/deb.log"
  deb="$(ls "$work"/*.deb)"
fi

one() {  # one <clé> <image> <mode>
  local key="$1" image="$2" mode="$3" dir="$out/$1"
  [[ "$mode" == deb ]] && dir+="-deb"
  rm -rf "$dir"; mkdir -p "$dir"
  podman image exists "$image" || podman pull -q "$image" >/dev/null 2>"$dir/pull.log" \
    || { printf 'image\tKO\tpodman pull %s a échoué\n' "$image" >"$dir/result.tsv"; return 0; }
  local mount=(-v "$appimage:/bench/app.AppImage:ro")
  [[ "$mode" == deb ]] && mount=(-v "$deb:/bench/app.deb:ro")
  podman run "${common[@]}" --name "tentacle-matrix-$key-$mode" "${mount[@]}" -v "$dir:/bench/out" \
    "$image" bash /bench/scripts/distro-matrix-inside.sh "$mode" >"$dir/run.log" 2>&1 || true
}
runs=()
while read -r key image; do
  [[ -n "$key" ]] || continue
  [[ -z "$only" || " $only " == *" $key "* ]] || continue
  runs+=("$key $image appimage")
  [[ -n "$deb" && "$key" =~ ^(ubuntu|debian) ]] && runs+=("$key $image deb")
done <<<"$DISTROS"
for r in "${runs[@]}"; do
  while (( $(jobs -rp | wc -l) >= jobs )); do sleep 2; done
  # shellcheck disable=SC2086
  one $r &
  echo "== $r" >&2
done
wait

# Le tableau : une ligne par distribution (et par .deb), une colonne par épreuve.
{
  echo "# Matrice des distributions — $(basename "$appimage")${deb:+ · $(basename "$deb")}"
  echo
  echo "$(date -u '+%F %H:%M') UTC · conteneurs podman neufs, sans GPU ni FUSE · X11 : Xvfb + openbox · Wayland : sway sans écran · Vulkan : lavapipe"
  for r in "${runs[@]}"; do
    read -r key _ mode <<<"$r"
    dir="$out/$key"; [[ "$mode" == deb ]] && dir+="-deb"
    echo; echo "## $key ($mode)"; echo
    echo "| Épreuve | Verdict | Détail |"; echo "|---|---|---|"
    if [[ -f "$dir/result.tsv" ]]; then
      awk -F'\t' '{ gsub(/\|/, "\\|", $3); printf "| %s | %s | %s |\n", $1, $2, $3 }' "$dir/result.tsv"
    else
      echo "| conteneur | KO | aucun résultat (voir $dir/run.log) |"
    fi
    [[ -s "$dir/missing-packages.txt" ]] && echo && echo "Paquets introuvables ici : $(tr '\n' ' ' <"$dir/missing-packages.txt")"
  done
} >"$out/MATRIX.md"
echo "Tableau : $out/MATRIX.md"
exit 0
}
