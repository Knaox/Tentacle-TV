# À tester sur un Mac Intel — bureau Rust (session `paquet`, 15/11/2026)

**Aucun Mac Intel n'a fait tourner ce paquet.** Il a été construit EN CROISÉ sur un Mac Apple
Silicon, puis lancé sous **Rosetta** (le code x86_64, mais le GPU d'Apple derrière une couche
OpenGL traduite en Metal) : ce qui suit est la première vraie épreuve. Une ligne par cas : le
geste, puis l'attendu. L'état réel de chaque ligne au 15/11 est dans le rapport de la session
(« Mac Intel »).

> **01/12/2026 — écran noir du TestFlight 1.50.0 sur Intel.** Le passage du bureau Blitz à GPUI
> n'avait repris que la couche Metal : le Mac Intel demandait à mpv `gpu-next` + `moltenvk`, que sa
> libmpv n'a pas (construite sans Vulkan) — le son partait, l'image restait noire. La couche OpenGL
> est revenue (`tentacle-gpui-player` : `video/surface/macos_gl.rs`, `macos_gl_layer.rs`,
> `video/mpv/render_gl.rs`). Le contrôle du croisé : `cargo clippy -p tentacle-gpui-player
> --target x86_64-apple-darwin -- -D warnings` (le `check.sh` d'un Mac Apple Silicon ne compile
> pas ce chemin).

## Ce qui change sur Intel (et pourquoi)

| | Apple Silicon | Intel |
|---|---|---|
| Vidéo | Vulkan → MoltenVK → Metal, `CAMetalLayer` sous la page, **HDR/EDR** | **API de rendu OpenGL** de libmpv dans une `CAOpenGLLayer` sous la page, **SDR** |
| Décodage | VideoToolbox (`videotoolbox,videotoolbox-copy`) | VideoToolbox sans copie par `CGLTexImageIOSurface2D`, puis la copie — jamais le logiciel sans le dire |
| Bibliothèques | libmpv + FFmpeg LGPL, libplacebo (Vulkan), MoltenVK | libmpv + FFmpeg LGPL, libplacebo (OpenGL) — **ni Vulkan ni MoltenVK** |
| PiP | la couche change de fenêtre | la MÊME manœuvre (la couche OpenGL change de fenêtre) |

C'est le choix de l'app Electron pour Intel (`Tentacle-TV/docs/MACOS-FENETRE-VIDEO.md`) : le
« macvk » y chauffait (import sans copie qui échoue, MoltenVK expérimental, bascule des GPU),
pour un HDR qu'aucun écran Intel intégré n'affiche. Ce qu'on perd : le HDR sur un écran externe
HDR branché à un Mac Intel.

## Prérequis

- Un Mac **Intel** sous **macOS 14 (Sonoma) ou plus récent** (le paquet le demande :
  `LSMinimumSystemVersion` 14.0 ; ses bibliothèques visent 14.0).
- Si possible : un MacBook Pro à **deux GPU** (Intel + Radeon), et un Mac à un seul GPU Intel.
- Un serveur Tentacle et un Jellyfin joignables, un film 1080p H.264, un 4K HEVC (10 bits si
  possible), un épisode de série (pour l'épisode suivant), un titre avec sous-titres ASS.

## Le paquet

```bash
TENTACLE_ARCH=x86_64 apps/desktop/packaging/macos/package.sh
```

Sur le Mac Apple Silicon qui construit (la chaîne de lecture se construit une fois, ~20 min :
`apps/desktop/packaging/macos/deps/mac-x86_64.sh`). Le paquet :
`~/.cache/tentacle-desktop/dist/macos-x86_64/Tentacle.app` (et `Tentacle.zip` à côté). Le copier sur
le Mac Intel (AirDrop, clé), le décompresser dans `/Applications`. Signature AD HOC : au premier
lancement, clic droit › Ouvrir (Gatekeeper), ou `xattr -dr com.apple.quarantine /Applications/Tentacle.app`.

Lancer depuis un terminal pour garder le journal :

```bash
/Applications/Tentacle.app/Contents/MacOS/Tentacle 2>&1 | tee ~/Desktop/tentacle-intel.log
```

## Les essais

| # | Geste | Attendu |
|---|---|---|
| 1 | Lancer l'app | La fenêtre s'ouvre (900 × 600 au moins), connexion ou « Qui regarde ? » ; aucune alerte « endommagée » après l'ouverture forcée |
| 2 | Naviguer : accueil, une bibliothèque, défiler | Images, défilement fluide ; `Moniteur d'activité` › Énergie : rien d'anormal au repos |
| 3 | Lire le film 1080p H.264 | L'image paraît en moins de 2 s, nette, dans le bon sens (pas retournée), plein cadre ; le son |
| 4 | Pendant la lecture : `Moniteur d'activité` › CPU de Tentacle | Bas (quelques %) : le décodage est matériel. Un CPU à 100 %+ = décodage logiciel (le dire) |
| 5 | Lire le 4K HEVC 10 bits | L'image paraît ; pas d'écran noir ; couleurs naturelles (SDR, pas délavées) |
| 6 | Commandes du lecteur : pause, avance, pistes audio, sous-titres ASS, vitesse | Tout répond ; les sous-titres s'affichent avec leur style |
| 7 | Redimensionner la fenêtre pendant la lecture, puis plein écran et retour | L'image suit sans se déformer ni rester figée à l'ancienne taille |
| 8 | Mettre en pause, puis redimensionner | L'image en pause est redessinée à la nouvelle taille |
| 9 | PiP (bouton du lecteur), naviguer dans l'app, revenir | La vidéo passe dans la petite fenêtre et continue ; elle revient dans le lecteur |
| 10 | Épisode suivant (fin d'un épisode) | L'épisode suivant démarre dans la même vue |
| 11 | Quitter le lecteur, revenir à l'accueil | La vidéo disparaît ; aucune image figée sous la page |
| 12 | MacBook Pro à deux GPU : `Informations système` › Graphismes, ou l'icône d'énergie | Pendant une lecture, le GPU **intégré** reste actif (pas de bascule forcée sur la Radeon) |
| 13 | Laisser lire 20 min sur batterie | Le Mac ne chauffe pas plus qu'avec QuickTime ou IINA sur le même fichier |
| 14 | Octave : écouter un titre | Le son ; les commandes |
| 15 | Mise à jour (quand un flux et une clé existeront) | L'archive `macos-x86_64` est prise ; l'app se relance dans la nouvelle version |

## Sur un Mac Apple Silicon, par Rosetta (déjà possible ici)

Le paquet Intel s'ouvre aussi sur un Mac Apple Silicon (Rosetta) : il éprouve le CODE d'Intel,
pas son GPU. Un paquet Intel traduit se SAIT traduit (`sysctl.proc_translated`) : à sa mise à jour,
il prend l'archive `macos-arm64` et redevient natif.

## Si quelque chose casse

Envoyer `~/Desktop/tentacle-intel.log`, le modèle du Mac (« À propos de ce Mac ») et sa version de
macOS. Pour la vidéo, le journal de mpv : `TENTACLE_MPV_LOGFILE=~/Desktop/mpv.log` devant la
commande de lancement (si le lecteur le reconnaît), sinon le seul journal ci-dessus.
