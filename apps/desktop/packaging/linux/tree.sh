#!/usr/bin/env bash
# L'arbre COMMUN des paquets de gestionnaire (`deb.sh`, `rpm.sh`, `pacman.sh`), d'après l'AppDir de
# `package.sh` : ce que le paquet pose sur le disque, sans les métadonnées de son format.
#
#   /opt/tentacle-tv/                      l'AppDir tel quel (AppRun, usr/bin/tentacle, usr/lib…)
#   /opt/tentacle-tv/tentacle-tv           → AppRun : le chemin qu'Electron (≤ 1.49) RELANCE après sa
#                                          mise à jour (`app.relaunch()` = `process.execPath`), et celui
#                                          qu'il interroge (`dpkg -S`, `rpm -qf`, `pacman -Qo`)
#   /opt/tentacle-tv/usr/share/tentacle/managed-by   `deb`, `rpm` ou `pacman` : le canal que l'app lit à
#                                          l'exécution (l'AppImage et l'AppDir n'en ont pas)
#   /usr/bin/tentacle-tv                   la commande (deb, rpm ; pacman : voir plus bas)
#   /usr/bin/tentacle-desktop              compat de l'app Tauri (≤ 1.17), qui se relançait par ce chemin
#   /usr/share/applications/tentacle-tv.desktop      l'entrée de menu (nom = identifiant de la fenêtre)
#   /usr/share/applications/Tentacle TV.desktop      compat Tauri, `NoDisplay` : les lanceurs épinglés
#   /usr/share/icons/hicolor/<taille>/apps/tentacle-tv.png
#   licences : /usr/share/doc/tentacle-tv (deb), /usr/share/licenses/tentacle-tv (rpm, pacman)
#
# ⚠️ `/usr/bin/tentacle-tv` est un SCRIPT, pas un lien : les paquets Electron le posaient par
# `update-alternatives` dans leur script d'installation, et leur script de désinstallation — que dpkg
# et rpm jouent APRÈS avoir déposé les fichiers du nouveau paquet — fait `update-alternatives --remove`,
# qui efface le lien qu'il trouve là, fût-il le nôtre ; un fichier ordinaire, il le laisse.
# pacman, lui, refuse d'écraser un fichier qu'aucun paquet ne possède (« exists in filesystem ») : le
# lien d'Electron y est encore là après la montée, le paquet pacman ne porte donc pas ce chemin et le
# pose par son `.INSTALL` (`pacman.sh`).
#
# Usage : tree.sh <AppDir> <racine à remplir> <deb|rpm|pacman>
set -euo pipefail
appdir="$1"; root="$2"; format="$3"
case "$format" in deb | rpm | pacman) ;; *) echo "format inconnu : $format" >&2; exit 2 ;; esac
[[ -x "$appdir/AppRun" && -f "$appdir/tentacle.desktop" ]] || { echo "AppDir incomplet : $appdir" >&2; exit 1; }
opt=/opt/tentacle-tv

mkdir -p "$root$opt" "$root/usr/bin" "$root/usr/share/applications"
cp -R "$appdir/." "$root$opt/"
ln -s AppRun "$root$opt/tentacle-tv"
mkdir -p "$root$opt/usr/share/tentacle"
printf '%s\n' "$format" >"$root$opt/usr/share/tentacle/managed-by"

# Les commandes : un script d'une ligne (voir l'en-tête pour `tentacle-tv`).
command_script() {  # command_script <chemin> <rôle>
  printf '#!/bin/sh\n# %s\nexec %s/tentacle-tv "$@"\n' "$2" "$opt" >"$1"
  chmod 755 "$1"
}
[[ "$format" == pacman ]] || command_script "$root/usr/bin/tentacle-tv" "Tentacle TV (paquet $format)."
command_script "$root/usr/bin/tentacle-desktop" "Compatibilité : l'application Tauri (≤ 1.17) s'installait ici."

# L'entrée de menu : un chemin ABSOLU (elle marche même sans `/usr/bin/tentacle-tv`), l'icône au nom
# du paquet ; la ligne propre à l'AppImage s'en va.
sed -e "s|^Exec=tentacle |Exec=$opt/tentacle-tv |" -e 's|^Icon=tentacle$|Icon=tentacle-tv|' \
  -e '/^X-AppImage-/d' "$appdir/tentacle.desktop" >"$root/usr/share/applications/tentacle-tv.desktop"
grep -q "^Exec=$opt/tentacle-tv " "$root/usr/share/applications/tentacle-tv.desktop" \
  || { echo "tentacle.desktop : ligne Exec inattendue" >&2; exit 1; }
cat >"$root/usr/share/applications/Tentacle TV.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Tentacle TV
Exec=$opt/tentacle-tv %U
Icon=tentacle-tv
StartupWMClass=tentacle-tv
Categories=AudioVideo;Video;Player;
Terminal=false
NoDisplay=true
DESKTOP

# Les icônes de toutes les tailles que l'AppDir pose sous hicolor, au nom du paquet.
for icon in "$appdir"/usr/share/icons/hicolor/*/apps/tentacle.png; do
  size="$(basename "$(dirname "$(dirname "$icon")")")"
  mkdir -p "$root/usr/share/icons/hicolor/$size/apps"
  cp "$icon" "$root/usr/share/icons/hicolor/$size/apps/tentacle-tv.png"
done

# Les licences et l'offre des sources, là où chaque famille les attend.
if [[ "$format" == deb ]]; then
  mkdir -p "$root/usr/share/doc/tentacle-tv"
  ln -s "$opt/usr/share/licenses" "$root/usr/share/doc/tentacle-tv/licenses"
  cp "$appdir/usr/share/licenses/LICENSE" "$root/usr/share/doc/tentacle-tv/copyright"
else
  mkdir -p "$root/usr/share/licenses"
  ln -s "$opt/usr/share/licenses" "$root/usr/share/licenses/tentacle-tv"
fi
find "$root" -type d -exec chmod 755 {} +
