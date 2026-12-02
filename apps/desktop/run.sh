#!/bin/sh
# La commande d'ESSAI du bureau GPUI — une commande, aucune variable à poser :
#
#   apps/desktop/run.sh             construit puis ouvre le bureau GPUI au premier plan
#   apps/desktop/run.sh --fresh     efface d'abord le profil d'essai (écran de connexion, rien de prérempli)
#   apps/desktop/run.sh --debug     ouvre en plus le canal de banc (127.0.0.1) et journalise en détail
#   apps/desktop/run.sh --sans-verre coupe le verre (allumé d'office sur macOS 26, comme la 1.50.0)
#   apps/desktop/run.sh --build     construit seulement (n'ouvre rien) : le premier lancement sera immédiat
#
# Dans le dépôt officiel : `pnpm dev:desktop` (options après `--`). TENTACLE_DATA_DIR = un autre
# profil (un banc : un profil JETABLE), TENTACLE_BACKGROUND=1 n'active pas la fenêtre.
# La connexion DIRECTE à Jellyfin est compilée d'office en dev, comme le TestFlight (décision de
# Damien du 01/12) ; TENTACLE_JELLYFIN_DIRECT=0 l'éteint, comme une livraison au Store (H-11).
#
# macOS : le profil est celui de l'APP INSTALLÉE (TestFlight / Mac App Store) dès qu'elle l'a repris —
# même session, mêmes réglages, mêmes titres gardés ; app installée fermée. Ailleurs (ou
# TENTACLE_DEV_PROFILE=essai), le profil d'ESSAI, persistant et À PART : une connexion faite reste faite.
# Le menu de débogage de la référence est là : le bouton DEBUG en bas à droite, ou F9.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
windows=0
case "$(uname -s)" in
  Darwin) profile="$HOME/Library/Application Support/com.tentacle.media.gpui-essai" ;;
  # Windows (Git Bash) : le profil d'essai sous %APPDATA%, le cargo de rustup dans le PATH.
  MINGW* | MSYS* | CYGWIN*)
    windows=1
    profile="$(cygpath -u "$APPDATA")/com.tentacle.media.gpui-essai"
    PATH="$HOME/.cargo/bin:$PATH"
    ;;
  *) profile="${XDG_DATA_HOME:-$HOME/.local/share}/com.tentacle.media.gpui-essai" ;;
esac
# macOS : le profil de l'APP INSTALLÉE (Mac App Store / TestFlight, même conteneur qu'Electron),
# dès que le bureau GPUI livré l'a repris (son `tentacle-store.json` existe) — décision de Damien du
# 01/12 : le dev et l'app installée partagent UN profil. Le jeton est alors au Trousseau (comme
# l'app installée) ; `--fresh` y est refusé ; l'app installée doit être fermée. Le profil d'essai
# reste le repli (`TENTACLE_DEV_PROFILE=essai` le force). ⚠️ Un dev plus récent que l'app installée
# peut faire monter le schéma de ses bases : relivrer l'app avant de la rouvrir.
installed="$HOME/Library/Containers/com.tentacle.mobile/Data/Library/Application Support/com.tentacle.media"
shared=0
if [ "$(uname -s)" = "Darwin" ] && [ -z "${TENTACLE_DATA_DIR:-}" ] && [ "${TENTACLE_DEV_PROFILE:-}" != "essai" ]; then
  if [ -f "$installed/tentacle-store.json" ]; then
    profile="$installed"; shared=1
  elif [ -d "$installed" ]; then
    echo "avis : le profil de l'app installée n'est pas encore repris par le bureau GPUI — ouvre une fois l'app installée (TestFlight), puis relance : en attendant, le profil d'essai." >&2
  fi
fi
[ -z "${TENTACLE_DATA_DIR:-}" ] || profile="$TENTACLE_DATA_DIR"
# Le dossier de compilation (hors du dépôt) ; la première fois, une copie (clonefile) de celui
# qu'avait l'essai du chantier, s'il existe : pas de compilation complète.
hot="$HOME/.cache/tentacle-coeur/target/bureau-gpui-essai"
target="${CARGO_TARGET_DIR:-$HOME/.cache/tentacle-desktop/target}"
# Le canal de banc de --debug : 5719, ou le port que donne un banc (TENTACLE_BENCH_PORT).
port="${TENTACLE_BENCH_PORT:-5719}"
fresh=0; debug=0; no_glass=0; build_only=0
for arg in "$@"; do
  case "$arg" in
    --fresh) fresh=1 ;;
    --debug) debug=1 ;;
    --sans-verre) no_glass=1 ;;
    --verre) ;; # d'avant : le verre est allumé d'office
    --) ;; # `pnpm dev:desktop -- --fresh` : le séparateur de pnpm, sans effet
    --build) build_only=1 ;;
    -h|--help) sed -n '2,18p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "option inconnue : $arg (voir --help)" >&2; exit 2 ;;
  esac
done

if [ "$shared" = 1 ]; then
  [ "$fresh" = 1 ] && { echo "--fresh refusé : le profil est celui de l'app installée (il effacerait ta vraie session). TENTACLE_DEV_PROFILE=essai pour un profil d'essai à effacer." >&2; exit 2; }
  if [ "$build_only" = 0 ] && pgrep -f "/Applications/Tentacle TV.app/Contents/MacOS/" >/dev/null 2>&1; then
    echo "L'app installée (Tentacle TV) est ouverte : ferme-la d'abord, les deux ne partagent pas le profil en même temps." >&2; exit 5
  fi
fi

command -v cargo >/dev/null 2>&1 || { echo "cargo introuvable : installe la chaîne Rust (rustup), puis relance." >&2; exit 3; }
# libmpv de développement (macOS) : celle du bureau (`pnpm desktop:deps`) ; tant qu'elle manque, une
# copie (clonefile) de celle qu'avait construite la coquille CEF, si elle est encore sur le disque.
libmpv_dir="$HOME/.cache/tentacle-desktop/deps/mpv/b81be4b7"
legacy_mpv="$HOME/.cache/tentacle-cef/deps/mpv/b81be4b7"
if [ "$(uname -s)" = "Darwin" ] && [ ! -f "$libmpv_dir/lib/libmpv.2.dylib" ]; then
  if [ -f "$legacy_mpv/lib/libmpv.2.dylib" ]; then
    mkdir -p "$(dirname "$libmpv_dir")"
    cp -cR "$legacy_mpv" "$libmpv_dir" 2>/dev/null || cp -R "$legacy_mpv" "$libmpv_dir"
  else
    echo "avis : libmpv introuvable ($libmpv_dir) — la lecture vidéo ne s'ouvrira pas ; pnpm desktop:deps la construit." >&2
  fi
fi

# Le dossier de compilation : le sien ; la première fois, une copie (clonefile) du dossier chaud.
if [ ! -d "$target" ] && [ -d "$hot" ]; then
  echo "→ dossier de compilation : copie du dossier chaud (une fois)…"
  cp -cR "$hot" "$target" 2>/dev/null || cp -R "$hot" "$target"
fi
export CARGO_TARGET_DIR="$target"
# Linux sur un système IMMUABLE (Bazzite, Silverblue…) : les liens de développement (`libX.so`) des
# bibliothèques que GPUI lie (X11, xkbcommon) manquent, seules les `libX.so.N` sont là — vécu le
# 02/12 : `-lxkbcommon-x11` introuvable. On pose ceux qui manquent dans le dossier de compilation ;
# LIBRARY_PATH n'est lue qu'à l'édition de liens (cargo ne la suit pas : rien n'est recompilé).
if [ "$(uname -s)" = "Linux" ]; then
  links="$target/linux-dev-links"
  multiarch="/usr/lib/$(uname -m)-linux-gnu"
  for lib in xkbcommon xkbcommon-x11 xcb freetype; do
    for dir in /usr/lib64 "$multiarch" /usr/lib; do
      [ -e "$dir/lib$lib.so" ] && continue 2
    done
    for so in /usr/lib64/lib"$lib".so.[0-9]* "$multiarch"/lib"$lib".so.[0-9]* /usr/lib/lib"$lib".so.[0-9]*; do
      [ -e "$so" ] || continue
      mkdir -p "$links"
      [ -L "$links/lib$lib.so" ] || echo "→ lib$lib.so (lien de développement) absent du système : pris sur $so."
      ln -sf "$so" "$links/lib$lib.so"
      break
    done
  done
  [ -d "$links" ] && export LIBRARY_PATH="$links${LIBRARY_PATH:+:$LIBRARY_PATH}"
fi
features=""
[ "$debug" = 1 ] && features="bench"
# La connexion directe à Jellyfin (H-11) : ALLUMÉE d'office en dev (01/12) ; =0 pour le rendu du Store.
case "${TENTACLE_JELLYFIN_DIRECT:-1}" in
  1 | true) features="${features:+$features,}jellyfin-direct"; echo "→ connexion directe à Jellyfin : ALLUMÉE (TENTACLE_JELLYFIN_DIRECT=1)." ;;
  0 | false | "") echo "→ connexion directe à Jellyfin : ÉTEINTE (TENTACLE_JELLYFIN_DIRECT=0, comme le Store)." ;;
  *) echo "TENTACLE_JELLYFIN_DIRECT : 1 (allumée) ou 0 (éteinte), pas « $TENTACLE_JELLYFIN_DIRECT »." >&2; exit 2 ;;
esac
[ -n "$features" ] && features="--features $features"
echo "→ construction (optimisée, sans LTO) dans ${target}…"
# shellcheck disable=SC2086
(cd "$here" && cargo build --profile fast -p tentacle-gpui $features) || { echo "la construction a échoué." >&2; exit 4; }
bin="$target/fast/tentacle-gpui"
if [ "$windows" = 1 ]; then
  bin="$bin.exe"
  # libmpv : la DLL LGPL de mpv-winbuild (celle que livrait la coquille CEF), posée à
  # côté de l'exécutable, là où le lecteur la cherche (`video/mpv/ffi.rs`).
  dll="$here/packaging/windows/mpv/libmpv-2.dll"
  if [ -f "$dll" ]; then
    cmp -s "$dll" "$target/fast/libmpv-2.dll" 2>/dev/null || cp "$dll" "$target/fast/libmpv-2.dll"
  else
    echo "avis : $dll introuvable — la lecture vidéo ne s'ouvrira pas." >&2
  fi
fi
[ -x "$bin" ] || { echo "binaire introuvable après la construction : $bin" >&2; exit 4; }
[ "$build_only" = 1 ] && { echo "→ construit : $bin (rien n'est ouvert)."; exit 0; }

# Un paquet minimal : l'app a son nom dans la barre des menus et le Dock (pas « tentacle-gpui »).
if [ "$(uname -s)" = "Darwin" ]; then
  app="$target/essai/Tentacle TV (GPUI).app"
  rm -rf "$app"; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
  # L'icône de la marque (F-10) : celle du paquet livré, jamais redessinée (`brand/`).
  cp "$here/packaging/icons/icon.icns" "$app/Contents/Resources/icon.icns"
  cp -c "$bin" "$app/Contents/MacOS/tentacle-gpui" 2>/dev/null || cp "$bin" "$app/Contents/MacOS/tentacle-gpui"
  cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>tentacle-gpui</string>
<key>CFBundleIdentifier</key><string>app.tentacletv.gpui.essai</string>
<key>CFBundleName</key><string>Tentacle TV (GPUI)</string>
<key>CFBundleDisplayName</key><string>Tentacle TV (GPUI)</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
  bin="$app/Contents/MacOS/tentacle-gpui"
fi

set --
# Le menu de débogage de la référence (bouton DEBUG, F9) : l'app d'essai l'a toujours, comme la
# coquille de développement de CEF.
export TENTACLE_DEBUG_MENU=1
# Le coffre en FICHIER 0600 (le Trousseau lie un élément à la signature du binaire : chaque
# recompilation ferait surgir une demande de mot de passe). Le Trousseau : l'app empaquetée.
export TENTACLE_VAULT="${TENTACLE_VAULT:-file}"
# Le profil de l'app installée : SON coffre, le Trousseau (service `tv.tentacle.desktop`). macOS
# demande d'y autoriser l'app d'essai (« Toujours autoriser »), de nouveau après une recompilation.
[ "$shared" = 1 ] && export TENTACLE_VAULT=keychain
[ "$fresh" = 1 ] && { echo "→ profil d'essai effacé : écran de connexion, rien de prérempli."; set -- --fresh; }
if [ "$debug" = 1 ]; then
  export TENTACLE_BENCH_PORT="$port" RUST_LOG="${RUST_LOG:-info}"
  echo "→ débogage : canal de banc sur 127.0.0.1:$port (apps/desktop/bench/CANAL.md ; apps/desktop/bench/ask.py $port '{\"op\":\"state\"}')"
fi
[ "$no_glass" = 1 ] && { echo "→ verre coupé (TENTACLE_LIQUID_GLASS=off)."; export TENTACLE_LIQUID_GLASS=off; }
if [ "$shared" = 1 ]; then echo "→ profil de l'APP INSTALLÉE (partagé) : $profile"; else echo "→ profil d'essai : $profile"; fi
# Linux : la chaîne du fork (`packaging/linux/deps.sh` : libmpv avec le contexte `wlhostvk`, son
# FFmpeg, sa libplacebo), que l'app charge d'elle-même ; ses bibliothèques n'ont pas de RUNPATH,
# d'où LD_LIBRARY_PATH (au lancement seulement). Sans elle : la libmpv du système, sans vidéo.
if [ "$(uname -s)" = "Linux" ]; then
  chain="$HOME/.cache/tentacle-desktop/deps/linux-$(uname -m)/prefix/lib"
  if [ -f "$chain/libmpv.so.2" ]; then
    export LD_LIBRARY_PATH="$chain${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  else
    echo "avis : chaîne de lecture Linux absente ($chain) — pas de vidéo ; elle se construit par apps/desktop/packaging/linux/deps.sh." >&2
  fi
fi
if [ "$windows" = 1 ]; then
  echo "→ ouverture (Ctrl-C ou Alt+F4 pour quitter ; le journal est dit ci-dessous)…"
  # Un exécutable Windows reçoit un chemin Windows (C:\…), jamais un chemin de Git Bash.
  exec "$bin" "--user-data=$(cygpath -w "$profile")" "$@"
fi
echo "→ ouverture (Ctrl-C ou ⌘Q pour quitter ; le journal est dit ci-dessous)…"
exec "$bin" "--user-data=$profile" "$@"
