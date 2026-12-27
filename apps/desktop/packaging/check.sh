#!/usr/bin/env bash
# Le contrôle du RUST du dépôt (`pnpm check:desktop`, `quality.yml`, crochet `pre-push`) : ce que
# le coordinateur du chantier rejoue à chaque intégration (`vague4g/controle.sh`), sans la parité
# TypeScript du moteur, qui vit encore avec `packages/core` dans le clone (`core/tools/check.sh`).
#
#   apps/desktop/packaging/check.sh            tout
#   apps/desktop/packaging/check.sh --core     le moteur, la façade et la mise à jour seulement (espace racine)
#   apps/desktop/packaging/check.sh --desktop  le bureau seulement (espace `apps/desktop/`)
#   apps/desktop/packaging/check.sh --part <morceau>…  des morceaux : ce que la CI joue sur autant de machines
#
# LES MORCEAUX (27/12) : `core-lint`, `core-tests`, `core-tests-order`, `desktop-lint`, `desktop-tests` — leur suite est
# exactement le contrôle entier — et `updater`, que seul le Mac de la CI demande (le moteur s'y juge sous Linux, la mise à
# jour a du code propre à macOS). À la suite sur une machine, l'heure ; chacun sur la sienne, le plus long des cinq.
# La liste que joue la CI vient de `.github/scripts/lib/rust-scope.mjs` (`checkParts`), tenue égale à celle d'ici par un essai.
#
# Bureau : fmt, zones (`gpui-deps-check.mjs`), porte du moteur (`engine-door-check.mjs`), thème
# (`gen-theme.py --check`), clippy avec et sans `bench`, le binaire seul, les essais. Moteur : fmt,
# clippy, essais du moteur, de son habit natif, de la façade (`tentacle-client`) et de la mise à
# jour ; aucune trace d'extension ; la même porte.
# Le dossier de compilation vit hors du dépôt (`core/tools/env.sh`, ou CARGO_TARGET_DIR).
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$root"
scope="${1:-all}"
case "$scope" in
  all) parts="core-lint core-tests core-tests-order desktop-lint desktop-tests" ;;
  --core) parts="core-lint core-tests core-tests-order" ;;
  --desktop) parts="desktop-lint desktop-tests" ;;
  --part)
    shift; parts="$*"
    [[ -n "$parts" ]] || { echo "check.sh --part : lequel ?" >&2; exit 2; }
    for part in "$@"; do
      case "$part" in
        core-lint | core-tests | core-tests-order | desktop-lint | desktop-tests | updater) ;;
        *) echo "check.sh --part : morceau inconnu « $part »" >&2; exit 2 ;;
      esac
    done ;;
  # Une faute de frappe ne contrôlait RIEN et finissait par « contrôle passé ».
  *) echo "check.sh : all, --core, --desktop ou --part <morceau>…, pas « $scope »" >&2; exit 2 ;;
esac
plays() { case " $parts " in *" $1 "*) return 0 ;; *) return 1 ;; esac; }
# Les types TypeScript que `cargo test` écrit (ts-rs) : hors du dépôt tant que `packages/core` n'y
# est pas (ils y entreront avec lui, vague 4.5).
export TS_RS_EXPORT_DIR="${TS_RS_EXPORT_DIR:-${CARGO_TARGET_DIR:-$HOME/.cache/tentacle-desktop/target}/ts-bindings}"
[[ -n "${CARGO_TARGET_DIR:-}" ]] || export CARGO_TARGET_DIR="$HOME/.cache/tentacle-desktop/target"
# Les DEUX espaces cargo (la racine : le moteur ; `apps/desktop/` : le bureau) ne partagent JAMAIS un
# dossier : chacun compile le moteur sous les MÊMES noms d'artefacts, mais pas à l'identique (chemin
# relatif d'un côté, absolu de l'autre) — au passage suivant, les deux se mêlaient (« multiple
# different versions of crate `tentacle_core` », vécu le 29/11 ; et la CI garde ce dossier en cache).
# Le bureau garde le dossier de `run.sh`, le moteur prend un sous-dossier (le clone fait de même).
desktop_target="$CARGO_TARGET_DIR"
engine_target="$CARGO_TARGET_DIR/engine"
heavy() { if [[ -x core/tools/heavy.sh && -z "${CI:-}" ]]; then core/tools/heavy.sh "$@"; else "$@"; fi; }
# Sous Windows, `python3` est souvent l'alias VIDE du Microsoft Store (il ne fait que renvoyer à la
# boutique) : on prend le premier qui s'exécute vraiment, en UTF-8 (sinon la page de code du système).
python=python3
python3 -c "" >/dev/null 2>&1 || python=python
export PYTHONUTF8=1
step() { printf '\n== %s\n' "$1"; }
# LA PORTE (vague 5.0) : le mobile n'aura que les intentions JSON. Ce que le bureau obtient du moteur
# autrement est une liste fermée, chaque ligne avec son intention ou sa raison — jouée aux deux
# portées : un chemin de côté naît dans le bureau, une intention disparaît dans le moteur.
door_guard() {
  step "porte du moteur"
  node --test --test-reporter=dot apps/desktop/tools/engine-door-check.test.mjs apps/desktop/tools/engine-door-justify.test.mjs
  node apps/desktop/tools/engine-door-check.mjs
}

# En CI, deux compilations du moteur ne se croisent pas : à elles deux, elles frôlent la mémoire de la machine (le poste, lui, a
# `heavy.sh`). Sous Linux seulement — `flock` —, là où la CI joue le moteur ; le bureau n'en compile qu'une.
case "$parts" in
  core-*) if [[ -n "${CI:-}" ]] && command -v flock >/dev/null; then export RUSTC_WRAPPER="$root/core/tools/rustc-engine-lock.sh"; fi ;;
esac

if plays core-lint; then
  export CARGO_TARGET_DIR="$engine_target"
  step "moteur : traces d'extension"; node apps/desktop/tools/extension-traces-check.mjs
  door_guard
  step "moteur : format"
  cargo fmt -p tentacle-core -p tentacle-core-native -p tentacle-core-wasm -p tentacle-client -p tentacle-updater --check
  step "moteur : clippy"
  heavy cargo clippy -p tentacle-core -p tentacle-core-native -p tentacle-core-wasm -p tentacle-client \
    -p tentacle-updater --all-targets --locked -- -D warnings
fi
if plays core-tests; then
  export CARGO_TARGET_DIR="$engine_target"
  step "moteur : essais"
  # Sauf l'essai qui relit les locales TypeScript de `packages/shared` (`pair_entry.rs`) : elles sont
  # celles du clone, et le dépôt officiel n'a pas encore leurs retouches (vague 4.5) ; il tourne au clone.
  heavy cargo test -p tentacle-core -p tentacle-core-native -p tentacle-core-wasm -p tentacle-client \
    -p tentacle-updater --locked -- --skip les_cles_existent_dans_les_locales
fi
if plays core-tests-order; then
  export CARGO_TARGET_DIR="$engine_target"
  step "moteur : essais (ordre des clés)"
  # L'ordre des clés d'un objet JSON relu : les deux réglages de serde_json (`core/tools/check.sh`).
  heavy cargo test -p tentacle-core --features serde_json/preserve_order --locked -- --skip les_cles_existent_dans_les_locales
fi
if plays updater; then
  export CARGO_TARGET_DIR="$engine_target"
  step "mise à jour : clippy et essais"
  heavy cargo clippy -p tentacle-updater --all-targets --locked -- -D warnings
  heavy cargo test -p tentacle-updater --locked
fi
if plays desktop-lint; then
  export CARGO_TARGET_DIR="$desktop_target"
  cd "$root/apps/desktop"
  step "bureau : format"; cargo fmt --all --check
  step "bureau : zones"; node tools/gpui-deps-check.mjs
  # Déjà jouée par `core-lint` quand il est du passage ; en CI, ce morceau est seul sur sa machine.
  if ! plays core-lint; then (cd "$root" && door_guard); fi
  step "bureau : thème"; "$python" tools/gen-theme.py --check
  # Toute clé de texte demandée existe en français et en anglais (M-22 : une clé absente s'affiche brute).
  step "bureau : textes"; node tools/i18n-keys-check.mjs
  # Un Mac Intel (ceux de la CI) juge le code d'APPLE SILICON, celui qu'on livre d'abord : clippy n'exécute rien, il le peut.
  lint_target=(--locked)
  if [[ "$(uname -s)-$(uname -m)" == Darwin-x86_64 ]]; then lint_target+=(--target aarch64-apple-darwin); fi
  step "bureau : clippy (bench)"
  heavy cargo clippy --workspace --all-targets "${lint_target[@]}" --features tentacle-gpui/bench -- -D warnings
  step "bureau : clippy"; heavy cargo clippy --workspace --all-targets "${lint_target[@]}" -- -D warnings
  # Le binaire de `run.sh` se construit SEUL : les fonctions des essais des autres crates n'y sont
  # pas unifiées (16/11 : `render_to_image` passait l'espace de travail et cassait run.sh).
  step "bureau : binaire seul"; heavy cargo check -p tentacle-gpui "${lint_target[@]}"
fi
if plays desktop-tests; then
  export CARGO_TARGET_DIR="$desktop_target"
  cd "$root/apps/desktop"
  # Le profil de développement optimise les DÉPENDANCES (GPUI saccade sans), et le moteur en est une pour cet espace : il se
  # compilait deux à trois fois plus longtemps, pour des essais qui durent quelques secondes. Eux seuls s'en passent.
  engine_plain=()
  for crate in tentacle-core tentacle-core-native tentacle-client tentacle-updater; do
    engine_plain+=(--config "profile.dev.package.$crate.opt-level=0")
  done
  step "bureau : essais"; heavy cargo test --workspace --locked "${engine_plain[@]}"
fi
echo "Rust : contrôle passé ($parts)."
