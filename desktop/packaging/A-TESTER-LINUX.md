# À tester sous Linux (X11 et Wayland) — Tentacle, bureau Rust

Ce qui a été vérifié ici (session `plateformes`, 15/11) — et rien d'autre :

- **compilation croisée** du bureau entier pour `x86_64-unknown-linux-gnu` (`cargo clippy -p
  tentacle-desktop --all-targets -- -D warnings`) : aucun avertissement. **Jamais lié** pour x86_64 ;
- **ÉPREUVE EN CONTENEUR** (Fedora 44 **arm64** sous colima, sans GPU — Mesa logiciel —, sway sans
  écran) des fichiers Linux du bureau, inclus TELS QUELS dans un petit banc hors dépôt (le bureau
  entier ne se construit pas dans la VM : `tentacle-core` y dépasse la mémoire) — détail plus bas ;
- les **règles pures** éprouvées sur le Mac (`cargo test -p tentacle-desktop`) : choix de la session
  graphique (`platform/linux_session.rs`), boutons du PiP (`pip/linux_controls.rs`), placement du PiP.

| Ligne de Damien | État |
|---|---|
| Construit | x86_64 : compilé en croisé ; l'app entière : **jamais liée** sous Linux |
| Lancé (X11, Wayland) | **non éprouvé** (l'app entière) |
| Vidéo | **prouvée en conteneur, hors de l'app** : sous-surface Wayland `wlhostvk` sous une fenêtre transparente (sway) ; image peinte par l'API OpenGL ET logicielle (libmpv de Fedora et du fork) — dans l'app : non éprouvée |
| HDR | **non éprouvé** (aucun écran HDR ; Wayland + libmpv du fork seulement : espaces de couleur de la WSI Vulkan) |
| PiP | **prouvé en conteneur, hors de l'app** : la même sous-surface passe dans la fenêtre PiP puis revient, lecture continue ; boutons et gestes non éprouvés (aucun pointeur) |
| Mise à jour | voir `A-TESTER-MISE-A-JOUR.md` (assistant prouvé en conteneur ; l'app jamais) |

## Construire et lancer

Fedora 42+ :

```bash
sudo dnf install gcc pkgconf-pkg-config openssl-devel wayland-devel libxkbcommon fontconfig mesa-vulkan-drivers mpv-libs
```

Ubuntu 24.04 / Debian 13 :

```bash
sudo apt install build-essential pkg-config libssl-dev libwayland-dev libxkbcommon0 fontconfig mesa-vulkan-drivers libmpv2
```

Puis, à la racine du dépôt (Rust par `rustup` : la chaîne exacte s'installe seule) :

```bash
pnpm install --frozen-lockfile --ignore-scripts && sh ui/tools/gen-styles.sh
```

```bash
cargo build --release -p tentacle-desktop --locked
```

```bash
./target/release/tentacle-desktop --user-data=/tmp/tentacle-rust
```

- La feuille de styles (`ui/styles/dist/tentacle.css`, `gen-styles.sh`) n'est pas dans le dépôt : sans
  elle, l'app s'ouvre sans aucun style.
- `--user-data=…` : un profil à part. Sans lui : `~/.local/share/com.tentacle.media` (ou
  `$XDG_DATA_HOME/…` s'il est absolu), CELUI d'Electron et de la coquille CEF.
- **libmpv** : celle de la distribution suffit pour lire (image PEINTE par l'interface, SDR). Pour la
  sous-surface Wayland, le HDR et le PiP, il faut la libmpv du FORK (correctifs de la coquille, dont
  `0004` : le contexte `wlhostvk`) — construite par `pnpm dev:cef` sous Linux, puis :
  `TENTACLE_LIBMPV=~/.cache/tentacle-cef/deps/mpv/<empreinte>/lib/libmpv.so.2 ./target/release/tentacle-desktop …`.
  Le journal dit lequel est pris : `[vidéo] libmpv sans le contexte wlhostvk … image peinte, SDR`.
- Journal de la vidéo : `TENTACLE_VIDEO_TRACE=1`. Son coupé : `--mute`.

## Session graphique (décidée avant la fenêtre)

`platform/linux_session.rs` — la règle de la coquille et d'Electron, même fichier
(`session-graphique.json` du dossier de données, champ `session`), même variable
(`TENTACLE_LINUX_SESSION=auto|wayland|x11`). Le journal du lancement dit : `[session] bureau=… choix=… montage=…`.

| # | Geste | Attendu |
|---|---|---|
| 1 | Session GNOME Wayland, lancer | `[session] bureau=wayland choix=auto montage=wayland` ; page nette, à la bonne taille (HiDPI 200 % compris) |
| 2 | GNOME en échelle fractionnaire (125 %, 150 %) | page nette, clics au bon endroit |
| 3 | KDE Plasma 6 Wayland | idem ; aucune bordure noire autour de la page |
| 4 | `TENTACLE_LINUX_SESSION=x11` sous Wayland | `montage=x11` : la fenêtre sous XWayland, page affichée |
| 5 | Session X11 (X.Org) | `bureau=x11 … montage=x11` |
| 6 | `{ "session": "x11" }` écrit à la main dans `session-graphique.json`, relancer | `choix=x11` (le réglage dans l'app n'existe pas encore : demandé à `coquille`) |
| 7 | `x11` demandé SANS XWayland (sway `xwayland disable`) | Wayland quand même, plutôt qu'aucune fenêtre (la coquille s'y arrêtait) |
| 8 | Redimensionner vite, agrandir, plein écran du lecteur puis sortie | la page suit, aucun trou durable |
| 9 | Deux écrans d'échelles différentes, glisser la fenêtre | la page se redessine nette |
| 10 | Clavier AZERTY, IME (ibus) sous Wayland et X11 | caractères justes ; composition (winit) |
| 11 | Un lien externe | `xdg-open` |
| 12 | Second lancement sur le même profil | la première fenêtre revient, le second sort |

## Vidéo

- **Wayland + libmpv du fork** : la sortie de mpv dans une SOUS-SURFACE placée SOUS la surface de la
  fenêtre (désynchronisée, sans saisie, `wp_viewport`), par `--gpu-context=wlhostvk`. La fenêtre est
  transparente sous Wayland (sans quoi la sous-surface disparaît).
- **X11, ou libmpv de la distribution** (`TENTACLE_VIDEO_RENDER_API=1` le force sous Wayland) : l'API de
  rendu LOGICIELLE de libmpv, chaque image copiée dans une texture et PEINTE dans la place vidéo par
  l'interface. SDR, une copie par image. ⚠️ La coquille prenait ici l'API de rendu OPENGL (moins de
  copies) : écart connu, à reprendre si le processeur chauffe.

| # | Geste | Attendu |
|---|---|---|
| 13 | Wayland, fork, GPU Intel/AMD (Mesa ≥ 25) : lire un film | l'image SOUS les commandes ; aucune seconde fenêtre « mpv » (prouvé en conteneur hors de l'app, Mesa logiciel) |
| 14 | Même chose sur NVIDIA | idem |
| 15 | Wayland, libmpv de la DISTRIBUTION | l'image peinte dans la page (journal : « image peinte, SDR ») ; jamais une fenêtre mpv à part |
| 16 | X11 : lire un film | image peinte dans la fenêtre, SDR |
| 17 | `TENTACLE_VIDEO_TRACE=1` | `hwdec-current` non vide (VA-API, NVDEC) — sauf image peinte : copie |
| 18 | Redimensionner, plein écran, sortie | la vidéo suit, aucun décalage au retour |
| 19 | Changer de piste audio ou de sous-titres | pas d'image figée |

## HDR (Wayland + libmpv du fork)

Rien à basculer sous Linux (le compositeur alloue l'espace surface par surface ; X11 n'a rien) : le
verdict est le COUPLE `video-params` / `video-target-params` (journal de la vidéo).

| # | Geste | Attendu |
|---|---|---|
| 20 | Film HDR10, écran HDR, HDR allumé (GNOME 48+, KDE 6), Mesa ≥ 25.1 | sortie `pq/bt.2020` : image HDR réelle |
| 21 | Même film, HDR éteint dans le bureau | sortie SDR, adaptation propre (pas délavée) |
| 22 | Écran laissé en HDR, film SDR | image normale |
| 23 | X11 ou image peinte, film HDR | adapté en SDR ; `video-target-params` vide : verdict nul, jamais un faux « non » |

## Image dans l'image (Wayland seulement)

Une fenêtre `xdg_toplevel` à nous, sans décoration, fond noir ; la MÊME `wl_surface` de mpv y change de
parent puis revient. Sa PLACE est celle du compositeur (un client Wayland ne place pas ses fenêtres) :
ancré ou flottant ne changent que sa taille. X11 (et image peinte) : « Image dans l'image » absent.

| # | Geste | Attendu |
|---|---|---|
| 24 | GNOME : pendant un film, « Image dans l'image » | une petite fenêtre avec la vidéo ; la lecture ne s'interrompt pas ; noter sa place (mutter) |
| 25 | KDE Plasma 6 | idem ; noter la place et le maintien au premier plan (KWin) |
| 26 | Survoler le PiP | trois boutons : revenir (haut gauche), lecture/pause (centre), fermer (haut droite) ; partis quand le pointeur sort |
| 27 | Chaque bouton | revenir au lecteur / pause puis reprise / fermer la vidéo |
| 28 | Tirer le corps | la fenêtre se déplace ; un double appui revient au lecteur |
| 29 | Tirer un bord (6 points DANS la fenêtre) | elle se redimensionne ; la hauteur suit la largeur (rapport de l'image) |
| 30 | Film HDR10, écran HDR | l'image reste HDR dans le PiP |
| 31 | Fermer le PiP par le compositeur (Alt+F4, menu) | la vidéo se ferme, la fiche reste |
| 32 | `TENTACLE_LIBMPV` = libmpv de la distribution | aucun PiP proposé (image peinte) |

## Système

| # | Geste | Attendu |
|---|---|---|
| 33 | Lecture d'un film → `systemd-inhibit --list` | « Tentacle TV … idle » ; plus rien hors lecture |
| 34 | Sans `systemd-inhibit` | aucun blocage, rien ne casse |
| 35 | Une notification de l'app (fin d'un transfert, nouveautés), GNOME puis KDE | la notification du bureau « Tentacle TV », sans son (libnotify chargée à l'exécution) |
| 36 | Machine sans libnotify | aucune notification, rien ne casse |

## Limites connues (écrites, pas encore faites)

- **MPRIS** (« À l'écoute », touches média) : pas porté sur le bureau Rust.
- Réglages « Session graphique » et F11 : demandés à `coquille`.
- PiP Wayland : pas de curseur posé par le PiP (celui du compositeur) ; un double appui sur un BOUTON
  compte comme deux.
- X11 : vidéo peinte par copie logicielle (la coquille : API de rendu OpenGL).

## Ce qui a tourné en conteneur (15/11, 3 h)

Banc hors dépôt : `~/.cache/tentacle-coeur/proofs/plateformes/` (`banc.sh` ; `harness/` inclut par
`#[path]` `video/mpv/`, `video/linux_egl.rs`, `video/surface/linux_wayland.rs` et `pip/` du bureau —
seuls le contrat `VideoSurface` et deux types sont recopiés). Image `tentacle-cef-linux:f44` (celle du
banc de la coquille), libmpv de Fedora (`mpv-libs` 0.41) et libmpv du FORK (cache de la coquille,
`linux-3ab8827e`). Mire `av://lavfi:testsrc2` : ni décodeur, ni réseau.

```
[banc] libmpv sait wlhostvk : false        ← libmpv de Fedora (+ « … image peinte, SDR »)
[banc] OPENGL : 57600 pixels allumés sur 57600 en 525 ms     (EGL hors écran, llvmpipe)
[banc] LOGICIEL : 57600 pixels allumés sur 57600 en 51 ms
[banc] libmpv sait wlhostvk : true         ← libmpv du fork
[banc] OPENGL : 57600 pixels allumés sur 57600 en 127 ms
[banc] LOGICIEL : 57600 pixels allumés sur 57600 en 49 ms
sway sans écran, libmpv du fork, TENTACLE_MPV_GPU_SW=1 (lavapipe) :
[banc] vo=gpu-next gpu-context=wlhostvk sortie=1280x720 surface(px)=(800, 390) temps=3.64
[banc] PiP : taille (640.0, 360.0)          ← sway range le PiP en mosaïque
[banc] vo=gpu-next gpu-context=wlhostvk sortie=1280x720 surface(px)=(360, 203) temps=6.92
[banc] vo=gpu-next gpu-context=wlhostvk sortie=1280x720 surface(px)=(800, 390) temps=9.64
```

Captures (`grim`, relues puis effacées) : (1) la mire SOUS la fenêtre, visible là où elle est
transparente, sous la bande opaque ; (2) la mire DANS la fenêtre PiP, la fenêtre principale sans image ;
(3) la mire revenue sous la fenêtre. Le temps avance sans coupure : une seule instance de mpv, aucune
nouvelle sortie.

Non éprouvé en conteneur : l'app entière (le moteur ne se compile pas dans la VM de 6 Go), X11 (la
vidéo peinte n'est prouvée que hors écran), les boutons et gestes du PiP (pas de pointeur), mutter et
KWin, le HDR, le décodage matériel.
