# Le paquet Linux du bureau GPUI

| Fichier | Rôle |
|---|---|
| `chain.sh` → `deps.sh` | la chaîne de lecture (libmpv du fork, FFmpeg LGPL, libplacebo, dav1d), de sources et d'une image épinglées |
| `package.sh` | l'AppDir, son archive, l'AppImage ; contrôle par `needs.sh` |
| `needs.sh` | tout ce que demande un binaire du paquet est DANS le paquet ou dans le socle ; écrit `system-needs.txt` |
| `system-libs.txt` | le socle attendu du système et ce qui s'embarque — la seule liste |
| `AppRun.sh` | le lanceur de l'AppDir : plancher de la glibc dit en clair, secours OpenSSL |
| `tree.sh` | l'arbre commun des paquets de gestionnaire : `/opt/tentacle-tv` (+ `tentacle-tv` → `AppRun`, la relance d'Electron), `managed-by`, commandes, entrées de bureau (compat Tauri comprise), icônes, licences |
| `packages.sh` | les trois paquets ci-dessous en même temps (ce que joue la CI) |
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

## La montée depuis Electron 1.42

L'updater d'Electron (`desktop-v1.42.0:apps/desktop-electron/src/main/linux/update.ts`) lit le bloc `linux`
de `updates/store-versions.json`, prend l'archive du format de l'installation, vérifie son SHA-256 et
l'installe : `apt-get install -y`, `dnf install -y` (ou `zypper --non-interactive install
--allow-unsigned-rpm`), `pacman -U --noconfirm`, ou l'AppImage remplacée au chemin `$APPIMAGE` ; puis il
relance `/opt/tentacle-tv/tentacle-tv`. Même nom de paquet (`tentacle-tv`) : c'est une vraie mise à jour.
Ce que les paquets Electron font de leur côté, et que le banc a montré (07/12/2026) :

| Piège | Réponse |
|---|---|
| Leur script d'installation pose `/usr/bin/tentacle-tv` (`update-alternatives`, ou `ln -sf` sans lui) ; leur script de désinstallation, joué par dpkg et rpm APRÈS la pose des nouveaux fichiers, fait `update-alternatives --remove`, qui efface un lien posé là | `/usr/bin/tentacle-tv` est un script (`tree.sh`) ; Debian et Fedora le laissent |
| Sans `update-alternatives` (Tumbleweed sans lui), ce script fait `rm -f /usr/bin/tentacle-tv` : notre fichier part | `%posttrans` du `.rpm` le repose (`usr/share/tentacle/command`) ; dpkg a toujours `update-alternatives` ; pacman ne joue pas le script de l'ancien paquet |
| Le `.rpm` d'Electron (fpm) ne possédait aucun dossier : `resources/`, `locales/` restaient vides sous `/opt/tentacle-tv` | `%posttrans` retire leurs dossiers vides |
| pacman refuse d'écraser un fichier qu'aucun paquet ne possède (le lien d'Electron) | le paquet pacman ne porte pas `/usr/bin/tentacle-tv`, son `.INSTALL` le pose et le retire |

Vérifié dans des conteneurs neufs (Ubuntu 22.04, 24.04, Debian 12, Fedora 44, Tumbleweed, Arch ; AppImage
sur Ubuntu 22.04 et Fedora 44) : la montée par la commande d'Electron, plus aucun fichier d'Electron,
`/opt/tentacle-tv/tentacle-tv --build-info`, entrées de bureau et icônes, `managed-by`, intégrité selon la
base de paquets (`dpkg --verify`, `rpm -V`, `pacman -Qkk`), désinstallation sans reste, puis installation
à neuf. Ce que le conteneur ne montre pas : l'invite `pkexec`, la relance d'une vraie session graphique, et
AppArmor (le profil que posait Electron sur Ubuntu 24.04 ; son script de désinstallation le retire).
