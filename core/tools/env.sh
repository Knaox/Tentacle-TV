# À SOURCER (`. core/tools/env.sh`) avant toute commande cargo du cœur.
#
# « Projet - local » est synchronisé : le dossier de compilation ne vit JAMAIS
# dans le dépôt. Chaque dossier de travail (le clone, chaque worktree de
# session) a le sien sous ~/.cache/tentacle-coeur/target/, pour que deux
# sessions ne se disputent ni le verrou de cargo ni leurs objets.
_core_root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/tentacle-coeur/target/$(basename "$_core_root")}"

# Windows (Git Bash, VM du 17/11) : le cargo de rustup n'est pas toujours dans le PATH d'un shell
# lancé par un outil, et « python3 » n'y est que le raccourci du Microsoft Store — la cale de
# `core/tools/windows-bin` passe au vrai Python. Rien ne change sur macOS ni sous Linux.
case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*)
    PATH="$HOME/.cargo/bin:$_core_root/core/tools/windows-bin:$PATH"
    export PATH
    ;;
esac
unset _core_root

# Le SQLite du wasm est du C, archivé par l'outil `ar`. Celui de macOS ne sait
# archiver que du Mach-O : il rend une archive VIDE, et le lien échoue sur
# « undefined symbol: sqlite3_… ». On donne donc celui de LLVM, livré avec la
# chaîne Rust (composant `llvm-tools`).
_core_llvm_ar="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/llvm-ar"
if [ -x "$_core_llvm_ar" ]; then
  export AR_wasm32_unknown_unknown="$_core_llvm_ar"
fi
unset _core_llvm_ar

# Windows : le compilateur C du SQLite du wasm. MSVC ne vise pas le wasm ; le `clang` de LLVM
# (archive portable officielle, `refonte/WINDOWS.md`) est désigné pour CETTE cible seulement —
# jamais dans le PATH, les compilations natives gardent MSVC.
case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*)
    for _core_clang in "$HOME"/.local/llvm-*/bin/clang.exe; do
      [ -x "$_core_clang" ] && export CC_wasm32_unknown_unknown="${CC_wasm32_unknown_unknown:-$_core_clang}"
    done
    unset _core_clang
    ;;
esac

# Dix cœurs pour tout le chantier : une compilation n'en prend que quatre, et les
# commandes lourdes passent par la file d'attente commune (`core/tools/heavy.sh`).
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"

# LA CONNEXION DIRECTE À JELLYFIN, compilée dans le moteur (H-11, `tentacle-core/jellyfin-direct`) :
# ÉTEINTE d'office, comme au bureau (`apps/desktop/packaging/build-info.sh`). `TENTACLE_JELLYFIN_DIRECT=1`
# l'allume dans les bibliothèques d'Apple et d'Android ; `$core_features` se passe à cargo.
case "${TENTACLE_JELLYFIN_DIRECT:-0}" in
  1 | true) core_features="--features tentacle-core/jellyfin-direct" ;;
  "" | 0 | false) core_features="" ;;
  *) echo "TENTACLE_JELLYFIN_DIRECT : 1 ou 0, pas « $TENTACLE_JELLYFIN_DIRECT »" >&2; return 2 2>/dev/null || exit 2 ;;
esac

# CE QU'UNE APP N'EMBARQUE PAS (`TENTACLE_CORE_WITHOUT="octave offline admin"`, vide d'office) : son code quitte la bibliothèque,
# la porte ne connaît plus ses questions (`tentacle-core`, `without-…`). La TV n'a aucun des trois.
for _core_part in ${TENTACLE_CORE_WITHOUT:-}; do
  case "$_core_part" in
    octave | offline | admin) core_features="$core_features --features tentacle-core/without-$_core_part" ;;
    *) echo "TENTACLE_CORE_WITHOUT : octave, offline, admin ; pas « $_core_part »" >&2; return 2 2>/dev/null || exit 2 ;;
  esac
done
unset _core_part
