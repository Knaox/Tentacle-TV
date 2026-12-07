# Les paquets du bureau GPUI — un format par canal

Chaque système construit SON paquet (`pnpm build:desktop` → `packaging/package.sh`), hors du dépôt
(`~/.cache/tentacle-desktop/dist/…`) ; la CI (`desktop.yml`) fait de même sur ses runners.

| Canal | Commande | Sortie | Archive du flux |
|---|---|---|---|
| macOS Apple Silicon, hors boutique | `macos/package.sh` | `Tentacle.app` + `.zip` | `macos-arm64` |
| Mac Intel, hors boutique | `TENTACLE_ARCH=x86_64 macos/package.sh` | idem | `macos-x86_64` |
| Windows x64, dossier par utilisateur | `windows/package.sh` | `Tentacle/` + `.zip` | `windows-x86_64-zip` |
| Windows, Microsoft Store | `TENTACLE_WINDOWS_FORMAT=msix windows/package.sh` | disposition MSIX | — (la boutique) |
| Linux x86_64 | `linux/chain.sh` (une fois), `linux/package.sh`, `linux/deb.sh` | AppDir + `.tar.gz`, `.AppImage`, `.deb` | `linux-x86_64-appimage`, `linux-x86_64-deb` |
| Linux arm64 | — | **non construit** (ni épingle d'appimagetool, ni runner) | `linux-arm64-appimage` |

## Linux : un paquet qui porte tout ce qu'il lui faut pour LIRE (3 déc. 2026)

Tailles mesurées (x86_64, 1.50.0) : AppDir 107 Mio (l'app : 78 Mio ; la chaîne et les bibliothèques
embarquées : 29 Mio), AppImage 44 Mio, `.deb` 36 Mio, archive 46 Mio.

```
AppRun                       lance usr/bin/tentacle (`linux/AppRun.sh` : le plancher dit en clair, le secours OpenSSL)
tentacle.desktop  tentacle.png  .DirIcon  VERSION
usr/bin/tentacle             l'app                usr/bin/tentacle-update   l'assistant de mise à jour
usr/bin/libmpv.so.2          → ../lib/libmpv.so.2 : l'app cherche SA libmpv à côté d'elle, AVANT tout autre endroit
usr/lib/                     la chaîne (libmpv du fork + wlhostvk, FFmpeg n9.0.2 LGPL, libplacebo, dav1d),
                             libass, libunibreak, lcms2, uchardet, libbz2, libtentacle-wl-compat.so
usr/lib/fallback/            libssl.so.3, libcrypto.so.3 : seulement si le système n'en a pas
usr/share/applications/, icons/hicolor/{32,64,128,256,512}/apps/, tentacle/build-info.json, tentacle/glibc-floor
usr/share/licenses/          Tentacle (AGPL + exceptions), LGPL 2.1 et 3.0, crates Rust, chain/ (une licence
                             par bibliothèque), SOURCES.txt (commits, image, paquets d'Ubuntu : l'offre des sources)
```

- **Aucun `LD_LIBRARY_PATH`** : chaque bibliothèque de `usr/lib` porte le RUNPATH `$ORIGIN` (`patchelf`).
  Ce que l'app lance (`xdg-open`) garde donc les bibliothèques du système.
- **Le socle, nommé** (`linux/system-libs.txt`, la seule liste) : glibc ≥ 2.35, libgcc, libstdc++ (GLIBCXX ≤ 3.4.30), zlib ;
  Wayland (client, cursor, egl), xkbcommon (+ x11), xcb, le chargeur Vulkan, EGL ; VA-API (libva, -drm,
  -wayland), libdrm ; ALSA, PulseAudio ; libcurl ; fontconfig, FreeType, HarfBuzz, FriBidi.
  `package.sh` ARRÊTE la construction si un binaire du paquet demande autre chose, et écrit
  `system-needs.txt` ; `deb.sh` en tire ses `Depends` (aucun écrit à la main).
- **Chargé par nom à l'exécution**, hors des liens : libmpv (celle du paquet), `libwayland-client.so.0`
  et `libvulkan.so.1` (GPUI), les pilotes Vulkan et VA-API de la machine. Par D-Bus, sans bibliothèque :
  les portails (`org.freedesktop.portal.*` : réglages, ouverture d'adresses, fichiers, veille), le
  trousseau (`org.freedesktop.secrets`), les notifications. Par commande : `xdg-open` (une adresse à
  ouvrir). Polices : embarquées dans l'exécutable (Figtree, Bricolage Grotesque) ; celles du système
  (`/usr/share/fonts`) servent de repli pour les autres écritures.
- **Le plancher : glibc 2.35** (06/12) — Ubuntu 22.04, Debian 12, Mint 21, Pop!_OS 22.04, Fedora 36 et
  après, Arch. La chaîne se construit dans Ubuntu 22.04 (image épinglée) et l'app sur `ubuntu-22.04` :
  une image plus récente remonterait le plancher (les en-têtes d'une glibc 2.38+ redirigent `strtol` et
  `sscanf` vers `__isoc23_*`, un GCC 13 tire `GLIBCXX_3.4.32`) — `chain.sh` refuse tout ce qui dépasse
  GLIBC_2.35 / GLIBCXX_3.4.30. Sous le plancher, `AppRun` le dit en clair et le `.deb` est refusé par apt
  (`libc6 (>= 2.35)`). Ce que 22.04 coûte : meson par pip (épinglé), GCC 12, et **pas de sortie PipeWire
  native** dans mpv (0.3.48 y est trop vieille) — le son passe par PulseAudio, que `pipewire-pulse` sert
  sur toute distribution PipeWire ; libass 0.15.2.
- **Wayland < 1.23 (Ubuntu 22.04 : 1.20, 24.04 : 1.22)** : mpv exige Wayland ≥ 1.23 à la construction, pour UNE
  fonction que le contexte `wlhostvk` n'appelle pas. `linux/wl-compat.c` la fournit au paquet
  (`libtentacle-wl-compat.so`, ajoutée aux NEEDED de libmpv) ; `chain.sh` refuse tout autre symbole
  d'après 1.20.
- **OpenSSL** : celle du SYSTÈME (ses correctifs de sécurité), toujours. Arch est passé à OpenSSL 4
  (`libssl.so.4`) : là seulement, `AppRun` ajoute `usr/lib/fallback` (l'OpenSSL 3.0.2 d'Ubuntu 22.04).
  Jamais dans `usr/lib` : chargée d'office, elle casserait la libcurl d'un système en OpenSSL 3.5.
- **AppImage** : `appimagetool` 1.9.1 et le runtime `20251108`, épinglés par SHA-256 DANS `package.sh`
  (plus de variables du dépôt). Le runtime est statique : aucune libfuse à installer, mais `/dev/fuse`
  et `fusermount` — sinon `APPIMAGE_EXTRACT_AND_RUN=1`.
- **Les paquets de gestionnaire** (`.deb`, `.rpm`, `.pkg.tar.zst`) partagent leur arbre (`linux/tree.sh`) :
  sous `/opt/tentacle-tv`, commande `tentacle-tv`, `tentacle-tv.desktop` (le nom du fichier est
  l'identifiant de la fenêtre ; `Exec` en chemin absolu), l'icône, `x-scheme-handler/tentacle`. Pour la
  montée depuis Electron (même nom de paquet, `tentacle-tv`) : `/opt/tentacle-tv/tentacle-tv` → `AppRun`
  (Electron relance ce chemin après sa mise à jour), `/usr/bin/tentacle-desktop` et `Tentacle TV.desktop`
  (`NoDisplay`) pour l'héritage Tauri, et `/usr/bin/tentacle-tv` en SCRIPT — le script de désinstallation
  d'Electron, joué après le dépôt des nouveaux fichiers, efface par `update-alternatives` un lien posé là.
  `usr/share/tentacle/managed-by` dit le format (`deb`, `rpm`, `pacman`) à l'app. `.deb` : `Recommends` un
  pilote Vulkan, `xdg-utils`, `xdg-desktop-portal`. `.rpm` (`linux/rpm.sh`) : `Requires` par SONAME
  (`libX.so.N()(64bit)`, communs à Fedora et openSUSE) et la glibc par `libc.so.6(GLIBC_2.xx)(64bit)`,
  rien de déduit par rpm, aucun script `brp` (binaires, RUNPATH et `.build-id` intacts). Son `%posttrans` répare
  ce que le `%postun` d'Electron défait après la pose (relevé au banc) : `/usr/bin/tentacle-tv`, effacé là où
  `update-alternatives` manque (`rm -f` ; reposé d'après `usr/share/tentacle/command`), et les dossiers vides d'Electron, qu'il ne possédait pas. `.pkg.tar.zst` (`linux/pacman.sh`) :
  ce qu'écrit `makepkg`, par `bsdtar` seul ; `depend` d'après `linux/system-libs-arch.txt` (une SONAME
  absente arrête la construction) ; `/usr/bin/tentacle-tv` posé par le `.INSTALL`, pas porté par le
  paquet — pacman refuse d'écraser le lien qu'Electron avait posé par script.

### La chaîne de lecture, reproductible (`linux/chain.sh`)

Sources épinglées par COMMIT (un commit git est une empreinte du contenu), image épinglée par
empreinte ; les paquets `-dev` viennent du dépôt courant d'Ubuntu 22.04 (signé), ou d'un instantané daté
si `TENTACLE_APT_SNAPSHOT` le demande :

| | Version | Commit |
|---|---|---|
| dav1d | 1.5.4 | `54706fc6bc0c` |
| glslang (statique) | vulkan-sdk-1.4.357.0 | `168d452a4f46` |
| libplacebo | v7.360.1 (+ ses sous-modules : en-têtes Vulkan 1.4.337, glad, jinja) | `cee9b076f2c6` |
| FFmpeg | n9.0.2, LGPL v3, sans GPL ni nonfree | `946fcce07b6d` |
| mpv | le fork (`andrewrabert/mpv`) + correctifs 0001-0005 du dépôt | `ab0467ff24c2` |
| Wayland (édition de liens seulement) | 1.23.1, wayland-protocols 1.47 | `a9fec8dd6597`, `88223018d1b5` |
| image | `ubuntu:22.04@sha256:b000e69a…18cdb` | |
| meson (pip, `--require-hashes`) | 1.3.2 | roue `0ba4a71f…75c89` |

Les OPTIONS de compilation restent dans `linux/deps.sh` (et `deps/ffmpeg-components.sh`) ; `chain.sh` ne
fait que lui donner des sources et un environnement. Durée mesurée : ~5 min à 8 fils (24.04, 03/12) ; ~2 min 30 à 4 fils en priorité basse sur le poste (22.04, 06/12, sources comprises). L'instantané
n'est pas la règle : `snapshot.ubuntu.com` servait à 60 ko/s le 3 déc. (une construction figée 10 min).
La CI garde le résultat en cache, à la clé de tout ce qui le décide.

## Les chaînes de lecture — LGPL, minimales, les mêmes sources partout

| | macOS arm64 | Mac Intel | Linux | Windows |
|---|---|---|---|---|
| Script | `deps/paquet-deps.sh` | `macos/deps/mac-x86_64.sh` | `linux/chain.sh` → `linux/deps.sh` | aucun : la DLL de mpv-winbuild |
| Rendu | Vulkan → MoltenVK (HDR) | OpenGL (SDR) | Vulkan `wlhostvk` (Wayland) ; X11 : API de rendu OpenGL, peinte par GPUI (SDR) | D3D11 |
| Décodage matériel | VideoToolbox | VideoToolbox | Vulkan, VA-API | D3D11VA (DLL) |

## Ce qui est prouvé, et ce qui ne l'est pas

| | Construit | Lancé | Lecture |
|---|---|---|---|
| macOS arm64 | oui | oui | oui |
| Mac Intel | oui (croisé) | sous Rosetta seulement | jamais sur une vraie machine |
| Windows x64 | oui | **jamais** sur une vraie machine | non |
| Linux x86_64 | oui, comme la CI (app et chaîne : Ubuntu 22.04) | conteneurs propres Ubuntu 22.04, 24.04, 25.10, Debian 12 et 13, Fedora 43 et 44, Arch, Tumbleweed ; l'hôte (Fedora 45, KDE) | voir `A-TESTER-LINUX.md` |
| Linux arm64 | non | non | non |

Le détail Linux (matrice distribution × paquet, ce qui reste à éprouver à la main) : `A-TESTER-LINUX.md`.

## `linux/READY` (Linux au cran store) — POSÉ le 07/12/2026

Décision de Damien (« envoie en prod sur linux »), les quatre conditions ci-dessous étant remplies : X11 (06/12),
le run réel du cran test (07/12), la lecture dans l'app installée (canal dev), la mise à jour de bout en bout (canal
dev, puis la montée Electron 1.42 → 1.50.0 sur les paquets de la CI). Le détail : `linux/READY`. Ce qui était demandé :

1. La vidéo sous **X11** (aujourd'hui : « Wayland seulement », l'app s'ouvre et navigue).
2. Un run **réel** du job `linux` de `desktop.yml` (jamais lancé : validé hors ligne seulement — `actionlint`,
   et les mêmes scripts rejoués ici dans les mêmes images).
3. Une lecture vue par un humain dans l'app INSTALLÉE (`.deb` puis AppImage), session connectée, sur
   NVIDIA et sur AMD ou Intel.
4. La mise à jour de bout en bout sur ce paquet (`A-TESTER-MISE-A-JOUR.md`).
