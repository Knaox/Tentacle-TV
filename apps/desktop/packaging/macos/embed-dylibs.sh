#!/usr/bin/env bash
# Embarque dans <App>.app/Contents/Frameworks les dylibs hors système dont dépendent
# l'exécutable ET libmpv (FFmpeg, libplacebo, libass…), plus — Apple Silicon seulement
# (`TENTACLE_ARCH`, défaut arm64) — MoltenVK et son manifeste ICD, puis réécrit les chemins : l'app ne touche plus ni /opt/homebrew ni un cache de build.
# Les dylibs se désignent entre elles par @loader_path, l'exécutable par @rpath
# (= @executable_path/../Frameworks). Repris de la coquille CEF (`scripts/deps/embed-dylibs.sh`,
# gelée), sans le framework de Chromium.
#
# Usage : embed-dylibs.sh <App.app> <exécutable> <dossier lib de libmpv>
# bash 3.2 (celui de macOS) : pas de tableaux associatifs.
set -euo pipefail
app="$1"; exe="$2"; mpvlib="$3"
arch="${TENTACLE_ARCH:-arm64}"
# Homebrew n'est cherché qu'en dernier, pour une libmpv de développement (`deps/mpv/<sha>`) :
# les chaînes du paquet n'en dépendent pas (leurs scripts le vérifient).
search=("$mpvlib" /opt/homebrew/lib)
fw="$app/Contents/Frameworks"
mkdir -p "$fw"
seen="$(mktemp)"; trap 'rm -f "$seen"' EXIT

is_system() { case "$1" in /usr/lib/*|/System/*) return 0 ;; *) return 1 ;; esac; }
deps_of() {
  local id; id="$(otool -D "$1" | sed -n 2p)"
  otool -L "$1" | tail -n +2 | awk '{print $1}' | while read -r d; do
    [[ "$d" == "$id" ]] && continue
    case "$d" in @executable_path/*|@loader_path/*) continue ;; esac
    is_system "$d" || echo "$d"
  done
}
resolve() {
  local d="$1" s
  case "$d" in
    @rpath/*) for s in "${search[@]}"; do
                [[ -e "$s/${d#@rpath/}" ]] && { realpath "$s/${d#@rpath/}"; return; }
              done
              echo "introuvable : $d" >&2; return 1 ;;
    @*) echo "chemin non géré : $d" >&2; return 1 ;;
    *) realpath "$d" ;;
  esac
}
rpaths_of() { otool -l "$1" | awk '/cmd LC_RPATH/ {getline; getline; print $2}'; }
drop_rpaths() {
  rpaths_of "$1" | while read -r r; do
    case "$r" in /usr/lib/*|@*) ;; *) install_name_tool -delete_rpath "$r" "$1" 2>/dev/null ;; esac
  done
}
copy_in() {  # copy_in <chemin réel> : copie dans Frameworks une fois, puis ses dépendances
  local src="$1" name
  name="$(basename "$(otool -D "$src" | sed -n 2p)")"
  [[ -n "$name" ]] || name="$(basename "$src")"
  if ! grep -qxF "$name" "$seen"; then
    echo "$name" >>"$seen"
    cp -f "$src" "$fw/$name" && chmod u+w "$fw/$name"
    install_name_tool -id "@rpath/$name" "$fw/$name" 2>/dev/null
    drop_rpaths "$fw/$name"
    relink "$fw/$name" @loader_path
  fi
  echo "$name"
}
relink() {  # relink <fichier> <préfixe>
  local f="$1" pre="$2" d src name
  for d in $(deps_of "$f"); do
    src="$(resolve "$d")"
    name="$(copy_in "$src" | tail -1)"
    install_name_tool -change "$d" "$pre/$name" "$f" 2>/dev/null
  done
}

relink "$exe" @rpath
# libmpv, liée ou non par l'exécutable : le lecteur du bureau la charge (`bureau-video`).
copy_in "$(realpath "$mpvlib/libmpv.2.dylib")" >/dev/null
drop_rpaths "$exe"
(( $(rpaths_of "$exe" | grep -cxF '@executable_path/../Frameworks') > 0 )) ||
  install_name_tool -add_rpath @executable_path/../Frameworks "$exe"

# MoltenVK (Apple Silicon : le contexte `moltenvk` de libmpv) : le chargeur Vulkan le trouve par
# un manifeste ICD, dans <bundle>/Contents/Resources/vulkan/icd.d (chemin relatif au manifeste),
# et le bureau le NOMME (`video/vulkan_driver.rs` : `VK_DRIVER_FILES`) — jamais celui du système.
# Intel : libmpv sans Vulkan (montage OpenGL), donc ni MoltenVK ni manifeste.
if [[ "$arch" == arm64 ]]; then
  mvk="$(realpath "${TENTACLE_MOLTENVK:-/opt/homebrew/opt/molten-vk/lib/libMoltenVK.dylib}")"
  cp -f "$mvk" "$fw/libMoltenVK.dylib" && chmod u+w "$fw/libMoltenVK.dylib"
  install_name_tool -id @rpath/libMoltenVK.dylib "$fw/libMoltenVK.dylib" 2>/dev/null
  icd="$app/Contents/Resources/vulkan/icd.d"
  mkdir -p "$icd"
  cat >"$icd/MoltenVK_icd.json" <<'JSON'
{
    "file_format_version": "1.0.0",
    "ICD": {
        "library_path": "../../../Frameworks/libMoltenVK.dylib",
        "api_version": "1.4.0",
        "is_portability_driver": true
    }
}
JSON
fi

# Garde-fou : plus aucun chemin absolu hors système dans les Mach-O embarqués.
bad=0
for f in "$exe" "$fw"/*.dylib; do
  if otool -L "$f" | tail -n +2 | awk '{print $1}' | grep -vE '^(/usr/lib/|/System/|@rpath/|@loader_path/|@executable_path/)'; then
    echo "  ↑ lien absolu restant dans $f" >&2; bad=1
  fi
done
# Garde-fou : chaque Mach-O embarqué a la tranche de l'architecture du paquet.
for f in "$exe" "$fw"/*.dylib; do
  # grep -c et non -q : avec pipefail, -q coupe le tube et rend un faux négatif.
  (( $(lipo -archs "$f" | tr ' ' '\n' | grep -cxF "$arch") > 0 )) || { echo "  $f : pas de tranche $arch" >&2; bad=1; }
done
(( bad == 0 )) || exit 1
echo "Dylibs embarquées : $(ls "$fw"/*.dylib | wc -l | tr -d ' ')"
