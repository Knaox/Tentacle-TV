# Le paquet Linux du bureau GPUI

| Fichier | Rôle |
|---|---|
| `chain.sh` → `deps.sh` | la chaîne de lecture (libmpv du fork, FFmpeg LGPL, libplacebo, dav1d), de sources et d'une image épinglées |
| `package.sh` | l'AppDir, son archive, l'AppImage ; contrôle par `needs.sh` |
| `needs.sh` | tout ce que demande un binaire du paquet est DANS le paquet ou dans le socle ; écrit `system-needs.txt` |
| `system-libs.txt` | le socle attendu du système et ce qui s'embarque — la seule liste |
| `AppRun.sh` | le lanceur de l'AppDir : plancher de la glibc dit en clair, secours OpenSSL |
| `tree.sh` | l'arbre commun des paquets de gestionnaire : `/opt/tentacle-tv` (+ `tentacle-tv` → `AppRun`, la relance d'Electron), `managed-by`, commandes, entrées de bureau (compat Tauri comprise), icônes, licences |
| `deb.sh` | le `.deb` d'après l'AppDir (`Depends` tirés de `system-needs.txt`) |
| `rpm.sh` | le `.rpm` (`rpmbuild`, `AutoReqProv: no`, `Requires` par SONAME d'après `system-needs.txt`, glibc par `libc.so.6(GLIBC_2.xx)`, aucun `brp`) |
| `pacman.sh` | le `.pkg.tar.zst` (`.PKGINFO`, `.MTREE`, `.INSTALL`, zstd, par `bsdtar` seul ; `depend` d'après `system-libs-arch.txt`) |
| `system-libs-arch.txt` | le socle nommé par Arch (SONAME → paquet) : une SONAME absente arrête `pacman.sh` |
| `wl-compat.c` | la fonction de Wayland 1.23 qui manque à Ubuntu 22.04 et 24.04 |
| `distro-matrix.sh` | la matrice des distributions (ci-dessous) |

Le détail (contenu du paquet, plancher, OpenSSL) : `../PAQUETS.md` ; ce qui reste à voir de ses yeux : `../A-TESTER-LINUX.md`.

## La matrice des distributions

Chaque distribution dans une image NEUVE (podman), sans GPU, sans écran, sans `/dev/fuse` : l'app ouverte
en **X11** (Xvfb + openbox) et en **Wayland** (sway sans écran : `weston --backend=headless` n'a pas de
`wl_seat`, et GPUI panique sans lui ; le sway d'avant 1.8 — Ubuntu 22.04, Debian 12 — refuse le root : sway et l'app y tournent sous `nobody`), avec le Vulkan logiciel de Mesa (lavapipe), le son coupé
(`TENTACLE_MUTE=1`), un profil et un coffre jetables (`TENTACLE_DATA_DIR`, `TENTACLE_VAULT=memory`).
Rien ne s'affiche sur l'écran du poste, rien ne s'installe sur l'hôte ; seules les images restent.

```bash
gh release download desktop-dev --pattern '*.AppImage' --dir ~/banc
bash apps/desktop/packaging/linux/distro-matrix.sh --make-deb ~/banc/Tentacle_TV-…-x86_64.AppImage ~/banc/matrice
```

- `--make-deb` : fabrique le `.deb` d'après l'AppImage (`needs.sh` + `deb.sh` dans une Debian 13), avec le
  lanceur `AppRun.sh` du DÉPÔT, et l'essaie sur Debian et Ubuntu ; `--deb <fichier>` essaie un `.deb` donné.
- `--only "ubuntu-24.04 archlinux"` : une partie de la liste (`DISTROS` en tête du script) ; `--jobs <n>` :
  conteneurs en parallèle (2 par défaut ; 5 à 8 min par distribution, les paquets se téléchargent à chaque fois).
- Les scripts sont COPIÉS dans `<sortie>/.scripts` au départ : on peut retoucher le dépôt pendant un passage.
- Sur un poste où l'on regarde un film, sous `nice -n 19 ionice -c 3`.

Sortie : `<sortie>/MATRIX.md` (le tableau), et par distribution `result.tsv`, les journaux de l'app
(`app-<épreuve>.log`), les relevés `ldd-*.txt`, les captures `<épreuve>.png`.

| Épreuve | Ce qu'elle dit |
|---|---|
| sans FUSE | ce que voit quelqu'un qui lance l'AppImage sans `/dev/fuse` ni `fusermount` (attendu : le message du runtime, qui propose `--appimage-extract-and-run`) |
| liens (nu) | ce qui manque à l'image NUE — un avis : un bureau a tout cela |
| liens (socle) | après l'installation du socle de `system-libs.txt` (noms de la distribution) : un « not found » ici est un DÉFAUT du paquet |
| plancher | la glibc de la distribution contre `usr/share/tentacle/glibc-floor` |
| message du plancher | sous le plancher : ce que dit `AppRun` (celui du paquet, puis celui du dépôt) |
| entrée de bureau, icônes | `desktop-file-validate`, tailles posées sous `hicolor` |
| x11 sans polices | X11 avec une configuration fontconfig VIDE : seules les polices de l'exécutable |
| x11, wayland | l'app en vie à 30 s, sa fenêtre (classe X11 `tentacle-tv`), la capture de l'écran de connexion ; une capture au centre tout noir passe en AVIS (« capture NOIRE ») : une fenêtre en vie n'est pas une fenêtre dessinée |
| deb : installation | `apt-get install --no-install-recommends ./….deb` dans l'image nue : les `Depends` suffisent-ils |

Une capture se lit à l'œil : l'écran « Bienvenue sur Tentacle TV », texte et logo dessinés. La lecture
vidéo n'est PAS essayée (mpv refuse le Vulkan logiciel) : elle se prouve sur une vraie machine.
