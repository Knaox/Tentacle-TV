# shellcheck shell=bash
# CE QUE PORTE UN PAQUET DU BUREAU (H-11) — sourcé par `run.sh` et les scripts de paquet.
#
# La connexion DIRECTE à Jellyfin se décide à la COMPILATION, dans le moteur (fonction
# `jellyfin-direct`, `core/…/session/direct_gate.rs`) : ÉTEINTE d'office ; `TENTACLE_JELLYFIN_DIRECT=1`
# l'allume (la CI la pose d'après l'entrée `jellyfin_direct` de `desktop.yml`). Chaque paquet écrit
# ce qu'il porte dans `build-info.json`, d'après le BINAIRE lui-même (`tentacle-gpui --build-info`) :
# le pré-vol d'une reprise (`promote`) le relit et refuse un binaire testé qui ne dit pas la valeur
# demandée (`.github/scripts/lib/desktop-build-info.mjs`).
#
# Le binaire dit aussi son NUMÉRO DE BUILD (`TENTACLE_PACKAGE_BUILD`, compilé) et le canal de ses mises
# à jour (`null` : moteur éteint) : recopiés tels quels — le cran dev de `desktop.yml` refuse de publier
# sur le flux `dev` un paquet d'un autre build ou d'un autre canal (`lib/desktop-feed-dev.mjs`).

# 1 ou 0 ; toute autre valeur arrête le script (une faute de frappe n'allume rien en silence).
jellyfin_direct_wanted() {
  case "${TENTACLE_JELLYFIN_DIRECT:-0}" in
    1 | true) echo 1 ;;
    0 | false | "") echo 0 ;;
    *) echo "TENTACLE_JELLYFIN_DIRECT : 1 (allumée) ou 0 (éteinte), pas « ${TENTACLE_JELLYFIN_DIRECT} »" >&2; return 2 ;;
  esac
}

# Les options de cargo qui vont avec (rien, ou `--features jellyfin-direct`).
jellyfin_direct_cargo_features() {
  local wanted
  wanted="$(jellyfin_direct_wanted)" || return 2
  [[ "$wanted" == 1 ]] && echo "--features jellyfin-direct"
  return 0
}

# Ce que le binaire dit de lui (`--build-info`), comparé à ce qui était demandé ; écrit le fichier.
#   build_info_write <binaire> <fichier> <version>
# Un binaire d'une AUTRE architecture que la machine (Intel construit sur Apple Silicon) ne se lance
# pas : la valeur demandée est alors écrite, avec `"verified": false`.
build_info_write() {
  local bin="$1" out="$2" version="$3" wanted said verified=true value build channel
  wanted="$(jellyfin_direct_wanted)" || return 2
  if said="$("$bin" --build-info 2>/dev/null)"; then
    case "$said" in
      *'"jellyfinDirect":true'*) value=1 ;;
      *'"jellyfinDirect":false'*) value=0 ;;
      *) echo "build-info : réponse illisible du binaire ($said)" >&2; return 3 ;;
    esac
    if [[ "$value" != "$wanted" ]]; then
      echo "build-info : le binaire porte jellyfinDirect=$value, $wanted était demandé — arrêt." >&2
      return 3
    fi
  else
    verified=false
    echo "avis : $bin ne se lance pas sur cette machine — build-info.json écrit d'après la demande." >&2
  fi
  local flag=false
  [[ "$wanted" == 1 ]] && flag=true
  # Ce que le binaire dit de son build et de son canal (absents : un binaire muet, ou d'avant).
  build="$(printf '%s' "${said:-}" | sed -n 's/.*"build":\([0-9][0-9]*\).*/\1/p')"
  channel="$(printf '%s' "${said:-}" | sed -n 's/.*"updateChannel":\("[a-z]*"\).*/\1/p')"
  mkdir -p "$(dirname "$out")"
  printf '{"schema":1,"jellyfinDirect":%s,"version":"%s","verified":%s,"build":%s,"updateChannel":%s}\n' \
    "$flag" "$version" "$verified" "${build:-0}" "${channel:-null}" >"$out"
  echo "build-info : $(cat "$out")"
}
