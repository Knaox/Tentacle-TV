# shellcheck shell=bash
# Les PARCOURS du banc des mises à jour sous Linux (sourcé par `linux.sh`). Chacun part d'une
# installation neuve du build N et dit, contrôle par contrôle, ce qui est tenu.
label_n="$version+$n"
label_next="$version+$((n + 1))"
previous_copy() { [[ -e "$install/.$appimage_name.previous" ]]; }
helper_said() { grep -q "$1" "$profile/update/helper.log"; }
app_said() { grep -q "$1" "$logs/app.log"; }
view_all() { [[ "$(view "$1")|$(view "$2")|$(view "$3")" == "$4" ]]; } # <champ> <champ> <champ> <a|b|c>

scenario_nominal() {
  begin nominal
  publish "$((n + 1))" "$bench/dist-$((n + 1))/$appimage_name"
  app_start
  check "l'app $label_n lit le flux et trouve $label_next" wait_view 30 version "$label_next"
  check "la copie se prépare, puis l'avis PARAÎT (une normale)" wait_view 60 prompt propose
  check "le bouton pose et relance (install, copie prête, niveau normal)" view_all action phase level "install|ready|normal"
  sleep 1; shot avis
  act '{"kind":"shown"}'
  # La décision de la CI refuse de republier ce build, ou un plus ancien, par-dessus le flux servi.
  publish "$n" "$bench/dist-$n/$appimage_name" >"$logs/refus-ci.txt" 2>&1 || true
  check "la CI refuserait de republier le build $n par-dessus $((n + 1))" grep -q "ne dépasse pas celui en service" "$logs/refus-ci.txt"
  act '{"kind":"install","route":"/about"}'
  check "« Mettre à jour » : l'assistant échange les copies ($label_next en place)" wait_until 40 "échange" helper_said "$label_next en place"
  check "l'AppImage installée EST celle du build $((n + 1))" installed_is "$(sha_next)"
  check "l'app se relance seule, en $label_next" wait_view 40 current "$label_next"
  pgrep -af -- "--user-data=$profile" >"$logs/relance.txt" || true
  check "relancée avec SES options, sur l'écran d'avant, sans argument en trop" grep -q -- "usr/bin/tentacle --background --user-data=$profile --resume-route=/about\$" "$logs/relance.txt"
  check "pendant l'essai, l'ancienne copie attend à côté" previous_copy
  check "à jour : plus rien à proposer" wait_view 20 check upToDate
  check "10 s plus tard : en bonne santé" wait_until 40 "bonne santé" grep -q '"healthy": true' "$profile/update/probation.json"
  check "l'assistant efface l'ancienne copie et rend la main" wait_until 20 "fin de l'assistant" helper_said "en bonne santé : ancienne copie effacée"
  check "rien ne traîne à côté de l'app" no_leftover
  shot apres
  finish
}

scenario_click() {
  begin click
  publish "$((n + 1))" "$bench/dist-$((n + 1))/$appimage_name"
  app_start
  check "l'avis paraît" wait_view 60 prompt propose
  sleep 2
  click_update
  # Copie prête : la pose est immédiate. L'avis MONTRE d'abord l'installation (l'anneau dans le
  # bouton, « Installation de… ») — capturée au vol, avant la relance.
  shot installation
  check "l'avis annonce l'installation avant de poser la copie" app_said "installation annoncée"
  check "un clic sur « Mettre à jour » : l'assistant échange les copies" wait_until 40 "échange" helper_said "$label_next en place"
  check "l'app revient seule en $label_next" wait_view 40 current "$label_next"
  pgrep -af -- "--user-data=$profile" >"$logs/relance.txt" || true
  check "sur l'écran où l'on était (la connexion)" grep -q -- "--resume-route=/login" "$logs/relance.txt"
  # Le journal de l'app RELANCÉE est celui de l'assistant (`relaunched.log`), pas `app.log`.
  check "au retour, « Mise à jour installée » est annoncée" wait_until 20 "l'annonce" grep -q "« Mise à jour installée » annoncée" "$profile/update/relaunched.log"
  sleep 1; shot installee
  check "l'appareil retient le paquet lancé ($label_next)" grep -q "tentacle_app_last_run[^,}]*$version+$((n + 1))" "$profile/tentacle-store.json"
  check "elle tient : ancienne copie effacée" wait_until 40 "ancienne copie effacée" no_leftover
  # « À propos » : la version dit son build, la section « Mises à jour » son état (pour l'œil).
  python3 "$root/apps/desktop/bench/ask.py" "$bench_port" '{"op":"go","route":"/about"}' >/dev/null 2>&1 || true
  sleep 12; shot apropos
  finish
}

# Dans une SESSION CONNECTÉE (hors de la liste par défaut) : TENTACLE_UPDATE_BENCH_PROFILE=<profil>, ouvert
# avec le coffre en fichier. Le profil n'est ni copié ni lu ; il garde un dossier `update/` après coup.
scenario_connected() {
  [[ -n "${TENTACLE_UPDATE_BENCH_PROFILE:-}" ]] || { echo "connected : TENTACLE_UPDATE_BENCH_PROFILE=<profil connecté>" >&2; return 0; }
  begin connected
  publish "$((n + 1))" "$bench/dist-$((n + 1))/$appimage_name"
  app_start
  check "l'avis paraît dans l'app connectée" wait_view 60 prompt propose
  sleep 3
  check "l'app est bien connectée (pas l'écran de connexion)" test "$(bench_route)" != /login
  python3 "$root/apps/desktop/bench/ask.py" "$bench_port" '{"op":"go","route":"/about"}' '{"op":"waitCalm"}' >"$logs/go.txt" 2>&1 || true
  sleep 1; shot avis
  click_update
  check "un clic sur « Mettre à jour » : l'AppImage installée devient le build $((n + 1))" wait_until 40 "échange" installed_is "$(sha_next)"
  check "l'app revient seule en $label_next" wait_view 40 current "$label_next"
  sleep 4
  echo "    adresse après la relance : $(bench_route)"
  check "sur la page où l'on était, session gardée (/about)" test "$(bench_route)" = /about
  shot apres
  check "elle tient : ancienne copie effacée" wait_until 40 "ancienne copie effacée" no_leftover
  finish
}

scenario_corrupt() {
  begin corrupt
  publish "$((n + 1))" "$bench/dist-$((n + 1))/$appimage_name" --corrupt
  app_start
  check "l'app trouve $label_next" wait_view 30 version "$label_next"
  check "l'archive corrompue est REFUSÉE (empreinte)" wait_until 40 "refus" app_said "\[update\] échec : checksum"
  check "aucun avis, aucun blocage, on réessaiera" view_all prompt retrying phase "none|true|failed"
  sleep 7
  echo "    refus comptés : $(grep -c "échec : checksum" "$logs/app.log")"
  check "elle est redemandée plus tard, et refusée encore" test "$(grep -c "échec : checksum" "$logs/app.log")" -ge 2
  check "l'app installée n'a pas bougé (build $n)" installed_is "$(sha_n)"
  check "aucune copie préparée à côté de l'app" no_leftover
  check "aucune archive gardée" test ! -e "$profile/update/download.part"
  finish
}

# Un flux au MÊME build, ou à un build INFÉRIEUR : rien — ni avis, ni téléchargement.
nothing_for() { # <parcours> <build du flux>
  begin "$1"
  publish "$2" "$bench/dist-$n/$appimage_name"
  app_start
  check "le flux (build $2) est lu, l'app $label_n se dit à jour" wait_view 30 check upToDate
  check "rien de proposé (code up-to-date, aucune version, aucun avis)" view_all code version prompt "up-to-date||none"
  sleep 3
  grep -c "AppImage" "$logs/http.log" >"$logs/archive-demandee.txt" || true
  check "l'archive n'a JAMAIS été demandée" test "$(cat "$logs/archive-demandee.txt")" = 0
  check "le flux, lui, a bien été lu" grep -q "GET /dev.json" "$logs/http.log"
  check "l'app installée n'a pas bougé" installed_is "$(sha_n)"
  check "rien à côté de l'app" no_leftover
  finish
}
scenario_same() { nothing_for same "$n"; }
scenario_lower() { nothing_for lower "$((n - 1))"; }

scenario_dies() {
  begin dies
  # Un « build N+2 » qui passe tous les contrôles (empreinte signée, exécutable) et meurt aussitôt.
  printf '#!/bin/sh\necho "banc : ce build meurt au démarrage" >&2\nexit 3\n' >"$run/mort.AppImage"
  local dead="$version+$((n + 2))"
  publish "$((n + 2))" "$run/mort.AppImage"
  app_start
  check "l'avis paraît pour $dead" wait_view 60 prompt propose
  act '{"kind":"install","route":"/"}'
  check "l'assistant pose $dead" wait_until 40 "échange" helper_said "$dead en place"
  check "il meurt au démarrage : RETOUR ARRIÈRE" wait_until 30 "retour arrière" helper_said "revenu à l'ancienne copie ($dead abandonnée)"
  check "l'app installée est de nouveau le build $n" installed_is "$(sha_n)"
  check "l'app $label_n revient seule et dit « Mise à jour annulée »" wait_view 40 rolledBack "$dead"
  check "ce build n'est plus jamais proposé (code rolled-back)" wait_view 20 code rolled-back
  sleep 3
  check "rien n'est préparé de nouveau" no_leftover
  act '{"kind":"dismissRollback"}'
  # Le build SUIVANT, lui, est proposé : la mémoire retient une sortie avec son build.
  sleep 1.2
  publish "$((n + 3))" "$bench/dist-$((n + 1))/$appimage_name"
  act '{"kind":"check"}'
  check "le build d'après ($version+$((n + 3))) est proposé" wait_view 60 version "$version+$((n + 3))"
  finish
}

scenario_quit() {
  begin quit
  publish "$((n + 1))" "$bench/dist-$((n + 1))/$appimage_name"
  app_start
  check "la copie est prête, l'avis paraît" wait_view 60 prompt propose
  # On ne clique pas : l'app est QUITTÉE proprement (canal de banc), la copie se pose sans bruit.
  python3 "$root/apps/desktop/bench/ask.py" "$bench_port" '{"op":"quit"}' >"$logs/quit.txt" 2>&1 || true
  check "l'app quitte" wait_until 20 "app arrêtée" app_gone
  check "l'assistant pose $label_next à la fermeture" wait_until 30 "échange" helper_said "$label_next en place"
  sleep 2
  check "sans relancer l'app" app_gone
  check "l'AppImage installée est celle du build $((n + 1))" installed_is "$(sha_next)"
  app_start
  check "au lancement suivant : $label_next" wait_view 40 current "$label_next"
  check "elle tient : ancienne copie effacée" wait_until 40 "ancienne copie effacée" no_leftover
  finish
}

# ── Retours du 05/12 ──
# Les secondes depuis `t0` (un instant de `date +%s.%N`).
since() { python3 -c 'import sys, time; print(f"{time.time() - float(sys.argv[1]):.1f}")' "$1"; }

# DÉLAI : du lancement à l'avis à l'écran (« la pop-up apparaît trop longtemps après l'ouverture »).
scenario_delay() {
  begin delay
  publish "$((n + 1))" "$bench/dist-$((n + 1))/$appimage_name"
  local t0 notice ready
  t0="$(date +%s.%N)"
  app_start
  check "l'avis paraît" wait_view 90 prompt propose
  notice="$(since "$t0")"
  shot avis-delai
  check "la copie finit d'être prête" wait_view 90 phase ready
  ready="$(since "$t0")"
  echo "  mesure  avis à l'écran : ${notice} s après le lancement ; copie prête : ${ready} s (code au premier avis : voir view.json)" | tee -a "$results"
  finish
}

# Les fils de mpv de l'app du parcours (0 : aucun cœur ne joue).
mpv_threads() {
  local pid count=0
  for pid in $(app_pids); do
    count=$((count + $(cat /proc/"$pid"/task/*/comm 2>/dev/null | grep -ciE '^(mpv|vo|ao|demux|dec|lavc)' || true)))
  done
  echo "$count"
}
mpv_plays() { [[ "$(mpv_threads)" -gt 0 ]]; }
mpv_stopped() { [[ "$(mpv_threads)" -eq 0 ]]; }
route_is_not() { local here; here="$(bench_route)"; [[ -n "$here" && "$here" != "$1" ]]; }

# OBLIGATOIRE EN PLEINE LECTURE : la lecture se ferme proprement, seul l'écran obligatoire reste, puis la
# pose passe par la porte de sortie (`exit.rs`) et l'app revient en N+1. La mire `/dev/lecture` (le vrai
# lecteur, hors de la scène) : sans compte, c'est la seule lecture d'un paquet. `MIRE=<fichier vidéo>`.
scenario_mandatory() {
  begin mandatory
  TENTACLE_DEBUG_MENU=1 TENTACLE_DEBUG_FILE="${MIRE:?MIRE : un fichier video}" app_start
  check "l'app répond au canal de banc" wait_until 40 "canal de banc" route_is_not "/dev/lecture"
  python3 "$root/apps/desktop/bench/ask.py" "$bench_port" '{"op":"go","route":"/dev/lecture"}' >"$logs/go.txt" 2>&1 || true
  check "la mire joue (fils de mpv)" wait_until 30 "fils de mpv" mpv_plays
  echo "    fils de mpv en lecture : $(mpv_threads)" | tee -a "$results"
  sleep 2; shot lecture
  publish "$((n + 1))" "$bench/dist-$((n + 1))/$appimage_name" --level mandatory
  act '{"kind":"check"}'
  check "l'écran OBLIGATOIRE paraît" wait_view 60 prompt block
  check "la lecture est fermée par la mise à jour (journal)" wait_until 10 "journal" app_said "lecture fermée avant la mise à jour"
  check "la page de la lecture est quittée" wait_until 10 "route" route_is_not "/dev/lecture"
  check "plus aucun fil de mpv : le son et l'image sont arrêtés" wait_until 15 "fils de mpv" mpv_stopped
  echo "    route sous l'écran obligatoire : $(bench_route) ; fils de mpv : $(mpv_threads)" | tee -a "$results"
  sleep 1; shot obligatoire
  check "la copie se prépare sous l'écran" wait_view 90 phase ready
  act '{"kind":"install","route":"/"}'
  check "la pose sort par la porte de sortie de l'app" wait_until 30 "pose" app_said "pose de .* et relance"
  check "l'assistant échange les copies" wait_until 40 "échange" helper_said "$label_next en place"
  check "l'app revient seule en $label_next" wait_view 40 current "$label_next"
  finish
}
