#!/usr/bin/env bash
# LES MISES À JOUR DU BUREAU, DE BOUT EN BOUT, SOUS LINUX — banc LOCAL et rejouable.
#
# Deux paquets de la MÊME version et de builds N et N+1 (`linux/package.sh`, tel quel), compilés sur
# le canal `dev` face à un flux en BOUCLE LOCALE signé par une clé de TEST ; l'app N installée dans
# un dossier jetable, lancée dans un KWin VIRTUEL (rien ne paraît ni ne s'entend sur la session) :
#
#   nominal   l'avis paraît → « Mettre à jour » → échange → relance en N+1 → essai → ancienne copie effacée
#   click     le même, par un VRAI clic sur le bouton de l'avis (canal de banc) : l'installation est
#             MONTRÉE avant la pose, « Mise à jour installée » est annoncée au retour, le paquet lancé
#             est retenu sur l'appareil (captures `installation`, `installee`, `apropos`)
#   corrupt   archive servie corrompue : refusée, rien ne change, on réessaiera
#   same      flux au MÊME build : rien          lower   flux à un build INFÉRIEUR : rien
#   dies      le build suivant meurt au démarrage : retour à N, « annulée », plus jamais proposé
#   quit      copie prête, app QUITTÉE sans cliquer : posée à la fermeture, N+1 au lancement suivant
#   connected (à demander : `run connected`) le clic, dans une session CONNECTÉE (_PROFILE=<profil>)
#   delay     (à demander) les secondes du lancement à l'avis à l'écran, et à la copie prête
#   mandatory (à demander, MIRE=<vidéo>) une obligatoire en pleine lecture : la lecture se ferme,
#             seul l'écran obligatoire reste, puis la pose sort par la porte de l'app
#
#   CARGO_TARGET_DIR=<le tien> bash apps/desktop/packaging/update-bench/linux.sh all     (build + tous)
#   … linux.sh build | run [parcours…]
#   … linux.sh demo     POUR VOIR, de ses yeux : installe N dans un dossier jetable, sert N+1 en boucle
#                       locale et dit la commande qui ouvre l'app sur la VRAIE session (Ctrl-C pour finir)
#
# `build` passe par `linux/package.sh` SUR LE POSTE : il lui faut gcc et patchelf. Sur un système
# immuable qui ne les a pas (Bazzite), construire les deux paquets dans un conteneur avec les variables
# de `build_one`, vers <banc>/dist-<N> et dist-<N+1>, puis `run` (qui ne construit rien).
#
# Réglages : TENTACLE_UPDATE_BENCH (dossier du banc, défaut ~/.cache/tentacle-test/update-e2e),
# _PORT (flux, 5781), _CHANNEL_PORT (canal de banc, 5780), _SOCKET (wl-tcs-maj-banc), _BUILD (N, 1000),
# _LTO=1 (la LTO complète de la livraison : ~30 min par paquet ; sans elle, le lien prend des secondes),
# TENTACLE_APPIMAGE_RUNTIME (amorce d'AppImage, si `appimagetool` manque : `appimagetool-bench.sh`).
# Journaux et captures : <banc>/logs/<parcours>/, bilan : <banc>/logs/results.txt. Code 1 si un contrôle
# échoue. Le banc n'efface rien : <banc>/run/ grossit d'un dossier par parcours joué (clones).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../../.." && pwd)"
[[ "$(uname -s)" == Linux ]] || { echo "à lancer sur Linux" >&2; exit 2; }
[[ -n "${CARGO_TARGET_DIR:-}" ]] || { echo "CARGO_TARGET_DIR : ton dossier de compilation (jamais celui d'une autre session)" >&2; exit 2; }
bench="${TENTACLE_UPDATE_BENCH:-$HOME/.cache/tentacle-test/update-e2e}"
port="${TENTACLE_UPDATE_BENCH_PORT:-5781}"
bench_port="${TENTACLE_UPDATE_BENCH_CHANNEL_PORT:-5780}"
sock="${TENTACLE_UPDATE_BENCH_SOCKET:-wl-tcs-maj-banc}"
n="${TENTACLE_UPDATE_BENCH_BUILD:-1000}"
arch="$(uname -m)"
version="$(sed -n 's/.*"desktop": *"\([0-9.]*\)".*/\1/p' "$root/versions.json")"
appimage_name="Tentacle_TV-$version-$arch.AppImage"
base="http://127.0.0.1:$port"
mkdir -p "$bench"/{keys,bin,logs,run}
results="$bench/logs/results.txt"
logs="$bench/logs"
# shellcheck source=lib.sh
. "$here/lib.sh"
pubkey="$(node "$here/feed.mjs" key "$bench/keys")"

# ── Les deux paquets : même version, builds N et N+1, flux local et clé de test COMPILÉS ──
build_one() { # <build>
  local dist="$bench/dist-$1"
  if ! command -v appimagetool >/dev/null 2>&1; then
    : "${TENTACLE_APPIMAGE_RUNTIME:=$(find "$HOME/.cache/electron-builder" -name runtime-x64 2>/dev/null | head -n 1)}"
    [[ -f "${TENTACLE_APPIMAGE_RUNTIME:-}" ]] || { echo "ni appimagetool, ni amorce (TENTACLE_APPIMAGE_RUNTIME)" >&2; exit 2; }
    export TENTACLE_APPIMAGE_RUNTIME
    printf '#!/bin/sh\nexec bash "%s" "$@"\n' "$here/appimagetool-bench.sh" >"$bench/bin/appimagetool"
    chmod +x "$bench/bin/appimagetool"
    PATH="$bench/bin:$PATH"
  fi
  local fast=(CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16)
  [[ "${TENTACLE_UPDATE_BENCH_LTO:-0}" == 1 ]] && fast=()
  echo "== paquet $version build $1 → $dist"
  env -u TENTACLE_UPDATE_PUBLIC_KEYS -u TENTACLE_UPDATE_MANAGED_BY -u TENTACLE_UPDATE_LISTING "${fast[@]}" \
    TENTACLE_DIST="$dist" TENTACLE_PACKAGE_VERSION="$version" TENTACLE_PACKAGE_BUILD="$1" \
    TENTACLE_UPDATE_FEED="$base/dev.json" TENTACLE_UPDATE_TEST_PUBKEY="$pubkey" TENTACLE_UPDATE_CHANNEL=dev \
    bash "$root/apps/desktop/packaging/linux/package.sh" >"$bench/logs/package-$1.log" 2>&1 \
    || { tail -n 30 "$bench/logs/package-$1.log"; echo "le paquet $1 ne s'est pas construit" >&2; exit 1; }
  grep -q "\"build\":$1,\"updateChannel\":\"dev\"" "$dist/build-info.json" \
    || { echo "le paquet $1 ne dit pas son build ni son canal : $(cat "$dist/build-info.json")" >&2; exit 1; }
  [[ -f "$dist/$appimage_name" ]] || { echo "pas d'AppImage dans $dist" >&2; exit 1; }
  echo "   $(cat "$dist/build-info.json") — $(du -h "$dist/$appimage_name" | cut -f1)"
}

publish() { # <build> <AppImage> [--corrupt] [--level mandatory]
  node "$here/feed.mjs" publish --pem "$bench/keys/test.pem" --www "$run/www" --base "$base" \
    --version "$version" --build "$1" --appimage "$2" "${@:3}" | sed 's/^/    /'
}

# ── Un parcours : une installation neuve de N, un profil neuf, un flux neuf (dossier neuf) ──
begin() { # <parcours>
  name="$1"
  run="$(mktemp -d "$bench/run/$name.XXXXXX")"
  logs="$bench/logs/$name"
  install="$run/install"; profile="$run/profile"; bench_vault=memory
  if [[ "$name" == connected ]]; then
    # Une session connectée : son profil, son coffre en fichier ; ce qu'un passage d'avant y a écrit ne compte pas.
    profile="$TENTACLE_UPDATE_BENCH_PROFILE"; bench_vault=file
    mkdir -p "$profile/update"
    echo '{}' >"$profile/update/view.json"
  fi
  mkdir -p "$install" "$profile/update" "$run/www" "$logs"
  : >"$logs/app.log"
  cp --reflink=auto "$bench/dist-$n/$appimage_name" "$install/$appimage_name"
  echo; echo "── $name ($run)" | tee -a "$results"
  serve_start "$run/www"
}

finish() {
  app_stop; serve_stop
  cp "$profile/update/"{helper.log,relaunched.log,probation.json,view.json} "$logs/" 2>/dev/null || true
  ls -la "$install" >"$logs/install.txt"
}

sha_n() { sha_of "$bench/dist-$n/$appimage_name"; }
sha_next() { sha_of "$bench/dist-$((n + 1))/$appimage_name"; }
installed_is() { [[ "$(sha_of "$install/$appimage_name")" == "$1" ]]; }
# Ni copie préparée, ni ancienne copie à côté de l'app.
no_leftover() { [[ -z "$(find "$install" -mindepth 1 -not -name "$appimage_name")" ]]; }

# shellcheck source=scenarios.sh
. "$here/scenarios.sh"

run_all() {
  : >"$results"
  kwin_start
  trap 'app_stop 2>/dev/null; serve_stop; kwin_stop' EXIT
  local wanted=("$@") one
  [[ ${#wanted[@]} -gt 0 ]] || wanted=(nominal click corrupt same lower dies quit)
  for one in "${wanted[@]}"; do "scenario_$one"; done
  echo; echo "bilan : $ok contrôle(s) tenu(s), $failed en échec — $results" | tee -a "$results"
  [[ "$failed" -eq 0 ]]
}

# Pour VOIR la mise à jour sur sa propre session : rien n'est lancé ici, la commande est dite.
demo() {
  begin demo
  publish "$((n + 1))" "$bench/dist-$((n + 1))/$appimage_name"
  trap 'serve_stop' EXIT
  cat <<SAY

Le flux local sert $version build $((n + 1)) sur $base/dev.json. Dans un AUTRE terminal, ouvre l'app $label_n :

  "$install/$appimage_name" --user-data="$profile"

Une dizaine de secondes après l'ouverture, l'avis « Mise à jour prête » paraît en bas à droite :
« Mettre à jour » ferme l'app et la rouvre seule en $label_next. Journal de l'assistant :
$profile/update/helper.log — Ctrl-C ici arrête le flux.
SAY
  wait "$(cat "$bench/http.pid")"
}

case "${1:-all}" in
  demo) demo ;;
  build) build_one "$n"; build_one "$((n + 1))" ;;
  run) shift; run_all "$@" ;;
  all) build_one "$n"; build_one "$((n + 1))"; run_all ;;
  *) sed -n '2,30p' "$0"; exit 64 ;;
esac
