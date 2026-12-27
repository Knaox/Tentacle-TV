# `apps/desktop/packaging/` — construire, empaqueter et contrôler le bureau GPUI

Depuis le 29/11/2026, le bureau GPUI est le bureau OFFICIEL de Tentacle TV (`Tentacle-TV`, `pnpm dev:desktop`). Ce dossier
réunit ce qui le fait sortir du dépôt : les paquets par système, la chaîne de lecture (libmpv LGPL), les ressources (icônes,
visuels MSIX, DLL de mpv), le contrôle Rust de la CI et la synchronisation depuis le clone du chantier. Tout ce qui est
produit vit HORS du dépôt (`~/.cache/tentacle-desktop/…`, ou `TENTACLE_DIST` / `CARGO_TARGET_DIR`).

| Fichier | Rôle |
|---|---|
| `package.sh` | `pnpm build:desktop` : le paquet du système hôte (renvoie au script du système) |
| `macos/package.sh` | `Tentacle.app` + zip ; `TENTACLE_ARCH=arm64` (défaut, HDR, MoltenVK), `x86_64` (SDR), `universal` (Mac App Store) ; signature ad hoc, ou de livraison par `TENTACLE_SIGN_IDENTITY` + `TENTACLE_ENTITLEMENTS` + `TENTACLE_PROVISIONING` |
| `macos/universal.sh` | fusion arm64 ⊕ x86_64 (`lipo`), MoltenVK gardé d'un seul côté |
| `macos/entitlements.mas.plist` | droits du Mac App Store (bac à sable, réseau) |
| `macos/embed-dylibs.sh`, `macos/licenses.sh`, `macos/Info.plist.in` | Frameworks, licences, plist (repris du bureau Rust d'avant) |
| `macos/deps/mac-x86_64.sh` | la chaîne de lecture Intel (sans Vulkan) |
| `windows/package.sh` | sur Windows (Git Bash, MSVC) : dossier `Tentacle/` et disposition MSIX (`makeappx pack /d msix`) |
| `windows/AppxManifest.xml.in`, `windows/msix/Assets/`, `windows/mpv/libmpv-2.dll` | identité du Partner Center, visuels (`brand/generate-icons.py`), libmpv LGPL de mpv-winbuild |
| `linux/package.sh` | sur Linux : l'AppDir COMPLET (app + chaîne de lecture + bibliothèques embarquées, RUNPATH `$ORIGIN`), son archive et l'AppImage (appimagetool épinglé). Refuse un paquet sans chaîne |
| `linux/deb.sh` | le `.deb` d'après l'AppDir ; `Depends` tirés du contrôle (`needs.sh`) |
| `linux/chain.sh` | la chaîne de lecture Linux de zéro : sources épinglées par commit, puis `deps.sh` dans une image épinglée (Ubuntu 22.04 ; plancher : glibc 2.35). La CI et tout poste |
| `linux/deps.sh` | le CONTENU de la chaîne (fork mpv + `wlhostvk`, FFmpeg LGPL, libplacebo, dav1d) : options de compilation |
| `linux/system-libs.txt`, `linux/wl-compat.c` | le socle attendu du système et ce qui s'embarque — la seule liste ; la fonction de Wayland 1.23 qui manque à Ubuntu 22.04 et 24.04 |
| `linux/needs.sh`, `linux/AppRun.sh` | le contrôle du socle (écrit `system-needs.txt`) ; le lanceur de l'AppDir (plancher de la glibc dit en clair, secours OpenSSL) |
| `linux/distro-matrix.sh` | la matrice des distributions : chaque distribution en conteneur neuf, l'app en X11 et en Wayland, AppImage et `.deb` (`linux/README.md`) |
| `deps/` | la chaîne macOS : `mpv-build.sh` (`pnpm desktop:deps` : la libmpv de développement, `deps/mpv/b81be4b7`), `paquet-deps.sh` + `paquet-libs.sh` (la chaîne MINIMALE des paquets), correctifs de mpv |
| `icons/` | icônes de l'app (`icon.icns`, `icon.ico`, `icon.png`…), écrites par `brand/generate-icons.py` |
| `update-defaults.env` | flux de mise à jour par défaut (il ne sert que si une clé publique est compilée) |
| `check.sh` | `pnpm check:desktop`, `quality.yml` (morceau par morceau : `--part`), `pre-push` : fmt, zones, thème, clippy, essais — bureau et moteur |
| `official-sync.mjs` (+ `-lib`, `.test`) | recopie un commit du clone dans `Tentacle-TV` (voir son en-tête) |
| `MISE-A-JOUR.md`, `PAQUETS.md`, `CI-PROPOSITION.md`, `A-TESTER-*.md` | les carnets du bureau Rust d'avant : la mise à jour, les paquets, ce que seule une vraie machine dira |

Les icônes, les visuels MSIX et la DLL viennent de la coquille CEF (`apps/desktop-cef/resources/`, archivée le
29/11/2026) : copies À L'OCTET (mêmes empreintes git). La chaîne de lecture garde l'identité git `tentacle-cef` de son
script d'origine : elle entre dans le sha du commit construit (`b81be4b7`) que le lecteur connaît.
