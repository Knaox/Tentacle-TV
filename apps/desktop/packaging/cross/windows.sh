#!/usr/bin/env bash
# Le bureau vers WINDOWS depuis Linux ou macOS : types, clippy, un vrai `.exe` (cible `x86_64-pc-windows-gnu`, liée par
# mingw-w64). Éprouvé le 25/12/2026 dans un conteneur Ubuntu 24.04. Ce n'est PAS le paquet du Store (MSVC, `desktop.yml`) :
# c'est de quoi ne jamais envoyer à la CI un code Windows qui ne compile pas, et l'essayer sous Wine.
#
#   packaging/cross/windows.sh check --workspace
#   packaging/cross/windows.sh clippy --workspace --all-targets -- -D warnings
#   packaging/cross/windows.sh exe [fonctions]      # target/…/fast/tentacle-gpui.exe (nuanceurs compilés au lancement)
#
# Une fois : `apt install gcc-mingw-w64-x86-64-posix g++-mingw-w64-x86-64-posix`, `rustup target add x86_64-pc-windows-gnu`.
# Sous Wine : `GPUI_DISABLE_DIRECT_COMPOSITION=1` (Wine n'a pas DirectComposition, donc ni vidéo ni PiP), et le dossier du
# dépôt au MÊME chemin (les nuanceurs s'y lisent).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
desktop="$(cd "$here/../.." && pwd)"
target=x86_64-pc-windows-gnu
prefix=x86_64-w64-mingw32
command -v "$prefix-gcc-posix" >/dev/null || { echo "mingw-w64 (fils POSIX) absent : voir l'en-tête de $0" >&2; exit 2; }
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$prefix-gcc-posix"
export CC_x86_64_pc_windows_gnu="$prefix-gcc-posix" CXX_x86_64_pc_windows_gnu="$prefix-g++-posix" AR_x86_64_pc_windows_gnu="$prefix-ar"
cd "$desktop"
command="${1:-check}"; shift || true
if [ "$command" = exe ]; then
  # `fxc.exe` ne se lance pas d'ici : la crate de GPUI garde ses assertions, et compile alors ses nuanceurs elle-même.
  exec cargo build --target "$target" --locked --profile fast -p tentacle-gpui --features "${1:-bench}" \
    --config 'profile.fast.package.gpui-pre-windows.debug-assertions=true'
fi
exec cargo "$command" --target "$target" --locked "$@"
