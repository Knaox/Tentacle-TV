# À tester sous Linux — Tentacle TV, bureau GPUI (paquets `.deb`, AppImage, AppDir)

Le bureau est l'app Rust/GPUI de `apps/desktop/` ; ses paquets Linux portent leur chaîne de lecture
(`PAQUETS.md`). Cette fiche dit ce qui a été PROUVÉ ici (3 déc. 2026, axe `paquet`), puis ce qu'un
humain doit encore voir de ses yeux.

## Ce qui a été prouvé, et comment

Paquets 1.50.0 construits comme la CI (3 déc.) : l'app dans Ubuntu 22.04, la chaîne dans Ubuntu 24.04 (images
épinglées) — depuis le 6 déc., la chaîne aussi dans Ubuntu 22.04 (matrice plus bas). Chaque distribution : une image NEUVE (podman), sans GPU.

| Distribution (glibc) | `.deb` | AppImage | AppDir (`.tar.gz`) |
|---|---|---|---|
| Ubuntu 24.04 (2.39, Wayland 1.22) | s'installe sans les `Recommends` · liens complets · `/login` | liens complets · `/login` | liens complets · `/login` |
| Debian 13 (2.41) | s'installe · liens complets · `/login` | liens complets · `/login` | liens complets · `/login` |
| Fedora 43 (2.42) | — | liens complets · `/login` | liens complets · `/login` |
| Fedora 44 (2.43) | — | liens complets · `/login` | liens complets · `/login` |
| Arch (2.44, OpenSSL 4) | — | liens complets (OpenSSL 3 de secours) · `/login` | idem |
| Hôte : Bazzite / Fedora 45, KDE Wayland, NVIDIA | — | montée par FUSE · `/login` · la mire lue (voir plus bas) | — |

**Matrice du 6 déc. 2026, plancher abaissé (X11 et Wayland, `linux/distro-matrix.sh`)** — la chaîne de lecture
construite dans Ubuntu 22.04 (`linux/chain.sh`), posée dans l'AppImage dev 1.50.0 (build 1540900, exécutable de la
CI) et son `.deb` (`deb.sh` dans Ubuntu 22.04), images neuves sans GPU ni FUSE ; `/login` : l'écran de connexion vu
à la capture. `objdump -T` du paquet : GLIBC_2.35, GLIBCXX_3.4.29 au plus.

| Distribution (glibc) | AppImage X11 | AppImage Wayland | `.deb` (Depends seuls) X11 / Wayland |
|---|---|---|---|
| Ubuntu 22.04 (2.35), Debian 12 (2.36) | fenêtre en vie, **capture NOIRE** (voir plus bas) | `/login` | s'installe · capture noire · `/login` |
| Ubuntu 24.04 (2.39), 25.10 (2.42) | `/login` | `/login` | s'installe · `/login` · `/login` |
| Debian 13 (2.41) | `/login` | `/login` | s'installe · `/login` · `/login` |
| Fedora 43 (2.42), 44 (2.43) | `/login` | `/login` | — |
| Arch (2.44, OpenSSL 4) | `/login` (OpenSSL 3 de secours) | `/login` | — |
| openSUSE Tumbleweed (2.44) | `/login` | `/login` | — |

**La lecture sur Ubuntu 22.04** (conteneur neuf, `.deb` installé par ses seuls `Depends`, sway sans écran sous
`nobody`, Mesa 23.2 logiciel) : la mire H.264 1080p de `/dev/lecture` jouée par la libmpv du paquet, par le chemin
peint (`TENTACLE_VIDEO_RENDER_API=1` : contexte EGL de mpv, peint par GPUI — celui de X11) — vue à la capture,
445 images rendues / 435 peintes, 1 perdue au départ. Sous Xvfb, le même diagnostic (24 i/s, 0 perdue) avec une
capture noire.

**X11 noir sur Ubuntu 22.04 et Debian 12** : sous Xvfb avec le Vulkan LOGICIEL de leur Mesa (lavapipe 22.3 / 23.2),
la fenêtre de GPUI est en vie (l'app rend ses pages, lit la mire) mais rien n'arrive à l'écran — avec l'AppImage CI
d'origine (chaîne 24.04, plancher forcé) aussi : ce n'est pas la chaîne. `vkcube` (fenêtre opaque) s'y dessine ; GPUI
prend un visuel ARGB de profondeur 32. Avec Mesa 24 et après, le même banc dessine. Sur une vraie carte (DRI3), non
vérifié : ligne 15 ci-dessous.

- **« s'installe »** : `apt-get install --no-install-recommends ./tentacle-tv_1.50.0_amd64.deb` dans
  l'image nue — les `Depends` suffisent.
- **« liens complets »** : `ldd` de chaque binaire du paquet, aucun `not found` — sur Fedora et Arch
  après l'installation du SOCLE nommé (plus bas), et de rien d'autre.
- **« `/login` »** : l'app lancée sous un compositeur sans écran (sway, Vulkan logiciel), profil jetable ;
  le canal de banc répond `"route":"/login"`.
- **La libmpv chargée est celle du paquet** : ouverte par le chemin que l'app essaie d'abord
  (`usr/bin/libmpv.so.2`), en liaison IMMÉDIATE ; les 11 bibliothèques de la chaîne viennent du paquet ;
  mpv accepte `gpu-context=wlhostvk`.
- **Pas de lecture en conteneur** : sans GPU, mpv refuse le Vulkan logiciel (le lecteur ne pose pas
  `gpu-sw`, exprès). La lecture est prouvée sur l'hôte.
- **Sur l'hôte** (KWin virtuel, GPU réel, rien à l'écran) : l'AppImage s'ouvre par son montage FUSE ;
  le banc du lecteur, posé DANS l'AppImage extraite, charge la libmpv du paquet par le même chemin que
  l'app et lit la mire (`video-params`, images présentées). **L'app elle-même n'a lu aucun film** : il
  faut une session connectée, que le banc n'a pas.

## Installer

Debian 12, Ubuntu 22.04 et après, Mint 21, Pop!_OS 22.04 :

```bash
sudo apt install ./tentacle-tv_1.50.0_amd64.deb
```

AppImage (Fedora 36+, Arch, openSUSE Tumbleweed… — glibc ≥ 2.35) :

```bash
chmod +x Tentacle_TV-1.50.0-x86_64.AppImage && ./Tentacle_TV-1.50.0-x86_64.AppImage
```

Sans `/dev/fuse` ni `fusermount` (conteneur, certains systèmes immuables) : `APPIMAGE_EXTRACT_AND_RUN=1`
devant la commande. L'AppDir : `tar -xzf Tentacle-linux-x86_64.tar.gz && ./AppDir/AppRun`.

**Le socle** — ce que le paquet attend du système (un bureau Wayland l'a déjà ; le `.deb` le tire seul) :

```bash
# Fedora
sudo dnf install libwayland-client libwayland-cursor libwayland-egl libxkbcommon libxkbcommon-x11 libxcb vulkan-loader libglvnd-egl libva libdrm alsa-lib pulseaudio-libs pipewire-libs openssl-libs libcurl fontconfig freetype harfbuzz fribidi
```

```bash
# Arch
sudo pacman -S --needed wayland libxkbcommon libxkbcommon-x11 libxcb vulkan-icd-loader libglvnd libva libdrm alsa-lib libpulse libpipewire curl fontconfig freetype2 harfbuzz fribidi
```

Plus un pilote Vulkan (Mesa ou NVIDIA) : sans lui, l'app ne s'ouvre pas. Ubuntu 22.04 et Debian 12 :
glibc trop ancienne, le paquet le dit et ne se lance pas (`TENTACLE_SKIP_GLIBC_CHECK=1` : l'app sans lecture).

## Savoir ce qui est chargé

```bash
grep -E 'libmpv|libavcodec|libssl' /proc/$(pgrep -x tentacle)/maps | awk '{print $NF}' | sort -u
```

Pendant une lecture : `libmpv.so.2` et `libavcodec.so.63` sous `/opt/tentacle-tv/usr/lib` (ou
`/tmp/.mount_…/usr/lib` pour l'AppImage) — jamais `/usr/lib64/libmpv.so.2`. Le journal de l'app dit
`[lecteur] libmpv sans le contexte wlhostvk…` si une autre libmpv a été prise, et `[lecteur] fenêtre
X11…` sous X11. `tentacle-tv --build-info` : ce que le binaire porte ; `/opt/tentacle-tv/VERSION`.

## À voir de ses yeux (rien de ceci n'a été vu dans l'app installée)

| # | Geste | Attendu |
|---|---|---|
| 1 | Installer le `.deb`, ouvrir depuis le menu | l'icône Tentacle TV dans le menu et la barre des tâches (pas une icône générique) ; l'écran de connexion |
| 2 | Lancer l'AppImage par un double clic | idem |
| 3 | Se connecter, lire un film (KDE Plasma 6 Wayland, NVIDIA) | l'image SOUS les commandes, le son ; la commande de « Savoir ce qui est chargé » montre la libmpv du paquet |
| 4 | Même chose sur AMD ou Intel (Mesa) | idem ; `hwdec` Vulkan ou VA-API (outil de débogage, F9) |
| 5 | GNOME Wayland | lecture ; pas d'image dans l'image (GNOME n'a pas `layer-shell`) |
| 6 | Session X11 | l'app s'ouvre et navigue ; la lecture dit qu'elle n'est pas disponible — c'est ce qui retient `linux/READY` |
| 7 | Film HDR10, écran en HDR (KDE) | sortie PQ / BT.2020 (outil de débogage : le couple source / sortie) |
| 8 | Sous-titres ASS avec polices, puis une langue non latine | affichés (libass du paquet, polices du système) |
| 9 | Un lien externe (aide, mentions) | s'ouvre dans le navigateur (`xdg-open`, bibliothèques du système) |
| 10 | Fermer et rouvrir | la session est gardée (trousseau : `org.freedesktop.secrets` — KWallet ou GNOME Keyring) |
| 11 | Arch (OpenSSL 4), AppImage, lire un film en HTTPS | lecture ; `libssl.so.3` vient de `usr/lib/fallback` |
| 12 | Ubuntu 22.04 (Wayland 1.20) et 24.04 (1.22), `.deb`, lire un film | lecture, aucune erreur de symbole |
| 13 | `sudo apt remove tentacle-tv` | plus d'entrée de menu ni de `/opt/tentacle-tv` ; le profil (`~/.local/share/com.tentacle.media`) reste |
| 14 | Mise à jour | `A-TESTER-MISE-A-JOUR.md` (AppImage : l'assistant ; `.deb` : l'avis) |
| 15 | Ubuntu 22.04 ou Debian 12, session **X11** (Xorg), vraie carte (AMD/Intel : Mesa du système ; NVIDIA) | l'écran de connexion dessiné (sous Xvfb + lavapipe, fenêtre noire) ; une lecture |
| 16 | Ubuntu 22.04, `.deb`, lire un film avec le son | son par PulseAudio / pipewire-pulse (plus de sortie PipeWire native dans mpv) |

## Limites connues

- **X11 : pas de vidéo** (Wayland seulement). X.Org n'aura jamais de HDR.
- **arm64** : aucun paquet (ni runner, ni épingle d'appimagetool).
- **Image dans l'image** : une superposition `layer-shell` (KDE, wlroots) ; absente sous GNOME.
- **Le schéma `tentacle://`** est déclaré par l'entrée de bureau ; ce que l'app en fait à l'ouverture
  n'a pas été éprouvé ici.
- **OpenSSL de secours** : la 3.0.2 d'Ubuntu 22.04, figée à la construction du paquet — elle ne sert que
  là où le système n'a plus de `libssl.so.3`, et ne reçoit de correctifs que par une nouvelle version
  de l'app.
- **AppImage et mise à jour** : tranché le 07/12 — plus aucun canal géré compilé ; `$APPIMAGE` puis le
  fichier `managed-by` des paquets décident à l'exécution, et les crans test et store publient les flux
  signés `beta` et `stable` (`MISE-A-JOUR.md`, « Linux : un binaire, quatre formats »). À voir sur une
  vraie installation : un `.deb` 1.50.0 qui reçoit la 1.51 par `stable.json`.
