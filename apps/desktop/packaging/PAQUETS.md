# Les paquets du bureau Rust — un format par canal (session `paquet`, 15/11/2026)

Tout se construit SUR CE MAC. Rust compile toujours sur le Mac (la VM colima de 6 Go ne tient pas
la compilation de l'app) ; pour Windows et Linux, seuls l'éditeur de liens, les fichiers C et
pkg-config passent par un conteneur, sur les mêmes chemins (`cross/tool.sh`). La CI construira la
même chose sur ses runners (macOS, Windows en MSVC, Linux), sans conteneur.

| Canal | Commande | Sortie | Archive du flux | Taille |
|---|---|---|---|---|
| macOS Apple Silicon, hors boutique | `macos/package.sh` | `dist/bureau/Tentacle.app` + `.zip` | `macos-arm64` | 57 Mio, zip 26 Mio |
| Mac Intel, hors boutique | `TENTACLE_ARCH=x86_64 macos/package.sh` | `dist/bureau-x86_64/` | `macos-x86_64` | 56 Mio, zip 26 Mio |
| Windows x64, dossier par utilisateur | `windows/package.sh` | `dist/bureau-windows/Tentacle/` + `.zip` | `windows-x86_64-zip` | 134 Mio, zip 56 Mio (dont libmpv-2.dll : 96 Mio) |
| Windows, Microsoft Store | `TENTACLE_WINDOWS_FORMAT=msix windows/package.sh` | `dist/bureau-windows-msix/msix/` (pour `makeappx`) | — (la boutique) | — |
| Linux arm64, AppImage | `linux/package.sh` | `dist/bureau-linux-aarch64/AppDir` + `.tar.gz` | `linux-arm64-appimage` | 55 Mio, archive 25 Mio |
| Linux x86_64, AppImage | `TENTACLE_LINUX_ARCH=x86_64 linux/package.sh` (image x86_64 à fournir) | idem | `linux-x86_64-appimage` | non construit |

(`dist/` = `~/.cache/tentacle-coeur/dist/`.)

## Les chaînes de lecture — LGPL, minimales, les mêmes sources partout

| | macOS arm64 | Mac Intel | Linux | Windows |
|---|---|---|---|---|
| Script | `apps/desktop-cef/scripts/deps/paquet-deps.sh` (coquille) | `macos/deps/mac-x86_64.sh` | `linux/deps.sh` (dans le conteneur) | aucun : la DLL de mpv-winbuild (coquille) |
| Rendu | Vulkan → MoltenVK (HDR) | OpenGL (SDR) | Vulkan `wlhostvk` (Wayland), OpenGL (X11) | D3D11 |
| Décodage matériel | VideoToolbox | VideoToolbox | VA-API, Vulkan | D3D11VA (DLL) |
| Taille | 23 Mio | 20 Mio | 25 Mio | **96 Mio** — prochain chantier : une DLL minimale (mingw, mêmes composants) |

## Ce qui est prouvé, et ce qui ne l'est pas

| | Construit | Lié | Lancé | Lecture |
|---|---|---|---|---|
| macOS arm64 | oui | oui | paquet agent, arrière-plan | film du banc lu |
| Mac Intel | oui (croisé) | oui | sous Rosetta seulement | film du banc lu (image non vue : écran verrouillé) |
| Windows x64 | oui (croisé, `-gnu`) | **oui** (mingw-w64, conteneur) | **jamais** (ni Windows ni Wine) | non |
| Linux arm64 | oui (croisé) | oui (conteneur Fedora 44) | **oui** : conteneur, sway sans écran, Mesa logiciel | film du banc lu |
| Linux x86_64 | non | non | non | non |

## À faire par la CI (proposition, aucun workflow touché)

- **AppImage** : `appimagetool AppDir Tentacle-linux-<arch>.AppImage` (l'outil et son runtime ne sont
  pas sur ce Mac), sur la distribution la plus ANCIENNE visée (la glibc de la construction est le
  plancher) — le conteneur de ce Mac est Fedora 44 (glibc 2.43) : bon pour l'essai, pas pour livrer.
- **MSIX** : `makeappx pack /d msix /p Tentacle.msix` puis la soumission (Partner Center), comme la coquille.
- **Signatures** : Developer ID et notarisation (macOS), Authenticode (Windows) — l'assistant de
  mise à jour EXIGE que la nouvelle copie soit signée par le même éditeur que l'app en cours.
- **Windows en MSVC** : sur le runner Windows, `--target x86_64-pc-windows-msvc` (sans conteneur).
