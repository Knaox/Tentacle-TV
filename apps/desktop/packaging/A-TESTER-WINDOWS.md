# À tester sous Windows 10 et 11 — Tentacle, bureau Rust

**Rien n'a encore tourné sous Windows.** Ni machine Windows, ni MSVC, ni Wine ici. Ce qui a été
vérifié depuis le Mac (session `plateformes`, 15/11) :

- **compilation croisée** du bureau entier (`cargo clippy -p tentacle-desktop --all-targets --target
  x86_64-pc-windows-msvc -- -D warnings`) : types, emprunts, appels Win32/DirectComposition/WinRT,
  aucun avertissement — avec clang et les en-têtes mingw-w64 14 pour le C (SQLite, ring). **Jamais
  lié par MSVC, jamais lancé** ;
- les **règles pures** éprouvées sur le Mac (`cargo test -p tentacle-desktop`) : placement et tailles
  du PiP (`pip/rules.rs`), boutons du PiP (`pip/linux_controls.rs`, mêmes places que Windows), règle HDR
  (`video/surface/windows_hdr_rule.rs`).

**06/12 (axe `win-maj`)** : `cargo clippy --workspace --all-targets --locked --target x86_64-pc-windows-msvc
-- -D warnings` du bureau GPUI (depuis `apps/desktop/`), puis `-p tentacle-updater -p tentacle-client -p
tentacle-core` (depuis la racine) : verts, sans un avertissement — **jamais lié**. Recette du Mac, C compris
par clang avec les en-têtes mingw-w64 (copiés de l'image `tentacle-cef-maj-cross:bookworm`,
`/usr/share/mingw-w64/include`) : `CC_x86_64_pc_windows_msvc=clang`, `AR_…=llvm-ar` (llvm-tools de rustup),
`CFLAGS_…="--target=x86_64-pc-windows-msvc -isystem <en-têtes> -D_WIN32_WINNT=0x0A00 -fgnuc-version=12.2
-D__declspec=__declspec -Wno-everything"` ; le C++ de mimalloc et les ressources de gpui (`llvm-rc`) passent
par des relais qui écrivent un fichier vide (rien n'est lié : seul le Rust est vérifié) —
`RC_x86_64_pc_windows_msvc` : un script qui répond « LLVM Resource Converter » à `-V /?` et crée la sortie
`/fo` ; `CXX_x86_64_pc_windows_msvc` : un script qui crée la sortie `-o` d'un `-c` et passe le reste à `clang++`.

Tout le reste est **non éprouvé**. Une ligne par cas : le geste, puis l'attendu.

| Ligne de Damien | État |
|---|---|
| Construit | compilé en croisé (clippy `-D warnings`) ; **jamais lié** |
| Lancé | **non éprouvé** |
| Vidéo (DirectComposition sous la page) | écrite, compilée ; **non éprouvée** |
| HDR (bascule de l'écran, transmission) | écrite, compilée, règle éprouvée ; **non éprouvé** |
| PiP | écrit, compilé ; **non éprouvé** |
| Mise à jour | le paquet du Store, Electron → Rust puis normale et obligatoire : gestes A, B, C de `A-TESTER-MISE-A-JOUR.md` › « le paquet du Microsoft Store, de bout en bout » (06/12) ; **non éprouvé** |

## Prérequis (une fois)

- Windows 10 version 2004 (19041) ou plus récent, ou Windows 11 — **x64**.
- **Visual Studio Build Tools 2022**, charge « Développement Desktop en C++ » (MSVC v143 et SDK Windows) :

  ```powershell
  winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended --passive"
  ```

- **Rust** : `winget install Rustlang.Rustup`. La chaîne exacte (1.99.1) s'installe seule au premier
  `cargo` du dépôt (`rust-toolchain.toml` ; elle télécharge aussi les cibles mobiles et web du fichier :
  ~1 Go, une fois).
- Node 22+, pnpm, Git (ceux du monorepo).
- **Electron (Tentacle TV) fermé** si tu prends son profil (plus bas).

## Construire et lancer (PowerShell, à la racine du dépôt)

```powershell
pnpm install --frozen-lockfile --ignore-scripts
cd ui\styles; ..\..\node_modules\.bin\tailwindcss.cmd -c tailwind.config.ts -i input.css -o dist\tentacle.css --minify; cd ..\..
cargo build --release -p tentacle-desktop --locked
copy apps\desktop-cef\resources\windows\mpv\libmpv-2.dll target\release\
.\target\release\tentacle-desktop.exe --user-data=$env:TEMP\tentacle-rust
```

- La feuille de styles (`ui\styles\dist\tentacle.css`) n'est PAS dans le dépôt : sans la deuxième
  ligne, l'app s'ouvre sans aucun style (la construction le dit par un avertissement).
- `libmpv-2.dll` : celle d'Electron et de la coquille CEF (déjà dans le dépôt, n'importe que des DLL
  du système). Ailleurs : `$env:TENTACLE_LIBMPV="C:\chemin\libmpv-2.dll"`. Sans elle, l'app s'ouvre et
  le lecteur dit « Lecture impossible » (attendu).
- `--user-data=…` : un profil à part. Sans lui, l'app prend `%APPDATA%\com.tentacle.media`, CELUI
  d'Electron (même base du hors ligne, mêmes pochettes) — essaie d'abord à part.
- La console reste ouverte à côté de la fenêtre (exécutable « console ») : c'est voulu pour ces
  essais, elle porte le journal. **Si quelque chose casse, envoie sa sortie.** Pour la vidéo :
  `$env:TENTACLE_VIDEO_TRACE="1"` avant de lancer.
- Son coupé : `--mute`.

## Socle : fenêtre, page, saisie

| # | Geste | Attendu |
|---|---|---|
| 1 | Lancer | une fenêtre « Tentacle » de 1280×800 (au moins 900×600), la page de connexion stylée ; aucune ligne `[compositeur] … impossible` au journal |
| 2 | Affichage à 125 % puis 150 % | texte net, même taille qu'Electron |
| 3 | Glisser la fenêtre vers un écran d'une autre échelle | la page se remet à l'échelle de cet écran |
| 4 | Redimensionner en tirant un bord, lentement puis vite | la page suit ; bords noirs au pire, jamais blancs ni transparents |
| 5 | Agrandir, restaurer | la page remplit la fenêtre à chaque fois |
| 6 | Se connecter (serveur Tentacle, puis Jellyfin direct) | la session tient ; quitter et relancer : toujours connecté (coffre : Gestionnaire d'identifiants, `tv.tentacle.desktop/…`) |
| 7 | Taper dans la recherche (AZERTY) : `é è ç à`, `^` puis `e`, AltGr+0 (`@`) | les bons caractères |
| 8 | Ctrl+A / C / V / X dans un champ, Entrée sur la connexion | comme dans Electron |
| 9 | Molette d'un cran, pavé tactile à deux doigts | défilement continu |
| 10 | Un lien externe (Crédits) | le navigateur par défaut (`explorer.exe <url>`) |
| 11 | Lancer une seconde fois (même profil) | la première fenêtre revient devant, la seconde sort |
| 12 | F11 | **pas encore** : le plein écran se demande par le bouton du lecteur (demande écrite à `coquille`) |

## Vidéo sous la page (DirectComposition)

La fenêtre naît SANS surface de redirection ; notre arbre DirectComposition (un seul périphérique pour
le processus) porte deux visuels : la vidéo (la chaîne d'échange de mpv, `d3d11-output-mode=composition`)
dessous, la page (wgpu) dessus. Là où la page est transparente, on voit la vidéo.

| # | Geste | Attendu |
|---|---|---|
| 13 | Lire un film SDR | l'image SOUS l'interface, les commandes par-dessus, son audible, avance/recul, pause |
| 14 | Redimensionner pendant la lecture | la vidéo suit la place de la page, sans bande ni décalage |
| 15 | Plein écran (bouton du lecteur), puis sortie | entrée et sortie propres, la vidéo remplit l'écran |
| 16 | Fin d'un épisode → suivant | la lecture enchaîne, l'image reparaît |
| 17 | Journal avec `TENTACLE_VIDEO_TRACE=1` | `hwdec-current` non vide (décodage matériel : `d3d11va` le plus souvent) |
| 18 | Quitter le lecteur | la page revient opaque, aucune image figée dessous |

## HDR — la bascule de l'écran (portage de la coquille et d'Electron)

Règle (`windows_hdr_rule.rs`, éprouvée) : la TRANSMISSION HDR (`target-colorspace-hint`) n'est levée que
si un écran EST en HDR, ou vient d'y être basculé. Écran SDR et bascule non permise : mpv adapte le film
en SDR. La bascule est un réglage d'APPAREIL, éteint par défaut ; tant que sa ligne n'est pas dans les
Réglages du bureau Rust, **`$env:TENTACLE_HDR_AUTO="1"`** l'allume.

| # | Geste | Attendu |
|---|---|---|
| 19 | Écran SDR, film HDR10, bascule éteinte | image SDR correcte (adaptée), **jamais quasi noire** ; journal `[hdr] contenu pq, écran SDR` |
| 20 | Écran HDR, HDR de Windows éteint, `TENTACLE_HDR_AUTO=1`, film HDR10 | l'écran passe en HDR (1 à 2 s de noir), image juste ; en quittant le lecteur, l'écran revient en SDR |
| 21 | HDR de Windows DÉJÀ allumé, film HDR10 | aucune bascule ; image HDR juste (ni délavée, ni sombre) ; journal `écran en HDR` |
| 22 | HDR de Windows allumé, film SDR | image SDR normale (pas délavée) |
| 23 | Deux écrans, un seul HDR | seul celui qui sait est basculé, et rendu tel qu'il était |
| 24 | Fermer l'app (croix) pendant un film HDR basculé | **non garanti** : l'écran n'est rendu qu'à la fermeture du LECTEUR (demande écrite à `coquille` pour la fermeture de l'app) |

## Image dans l'image (PiP)

La chaîne de mpv est PRÊTÉE : elle quitte le visuel de la fenêtre principale pour l'arbre de la fenêtre
PiP (même périphérique DirectComposition), puis revient — mpv ne change ni de sortie ni d'espace.

| # | Geste | Attendu |
|---|---|---|
| 25 | Pendant un film, « Image dans l'image » | une fenêtre sans barre de titre, coins arrondis (Windows 11), fond noir, la vidéo la remplit ; la fenêtre principale ne montre plus la vidéo et garde le focus |
| 26 | Le passage en PiP | la lecture continue sans coupure ; écran HDR : l'image reste HDR |
| 27 | Survoler le PiP | trois boutons : revenir (en haut à gauche), lecture/pause (centre), fermer (en haut à droite) ; ils disparaissent quand le pointeur sort |
| 28 | Cliquer chaque bouton | revenir au lecteur / pause puis reprise / fermer la vidéo |
| 29 | Tirer un bord ou un coin (bande de ~6 px DANS la fenêtre) | la fenêtre grandit au rapport de l'image, la vidéo suit, nette |
| 30 | Tirer le corps de la fenêtre | elle suit le pointeur ; un double clic revient au lecteur |
| 31 | PiP « ancré » puis « flottant » | ancré : devant la fenêtre principale, réduit avec elle ; flottant : au-dessus de toutes les fenêtres ; jamais dans la barre des tâches |
| 32 | Glisser le PiP d'un écran à 150 % vers un écran à 100 % | la vidéo reste nette, à la taille de la fenêtre |
| 33 | Épisode suivant pendant le PiP | il se joue dans le PiP |
| 34 | Quitter l'app pendant le PiP | le PiP part avec elle, sans erreur au journal |

## Système

| # | Geste | Attendu |
|---|---|---|
| 35 | Lecture d'un film → `powercfg /requests` | DISPLAY « Tentacle » ; plus rien hors lecture |
| 36 | Touche lecture/pause du clavier pendant un film, puis un morceau d'Octave | pause et reprise ; la carte « lecture en cours » de Windows 11 avec le titre ET la pochette (JPEG et PNG) |
| 37 | Fermer le lecteur | la carte disparaît, la touche revient à l'application précédente |
| 38 | Une notification de l'app (fin d'un transfert, nouveautés) | une bulle de Windows « Tentacle TV », sans son ; l'icône de la zone de notification part dix secondes après |

## Limites connues (écrites, pas encore faites)

- Nom de la session audio dans le mélangeur de volume : pas porté.
- **F11** (plein écran) et l'option « Basculer l'écran en HDR » dans les Réglages : demandés à `coquille`.
- PiP : les bords saisissables sont DANS la fenêtre (6 DIP) et prennent les clics à cet endroit ; les
  boutons n'ont pas de bulle d'aide ; un double clic sur un BOUTON compte comme deux clics.
- `--background` (bancs) n'empêche pas l'activation de la fenêtre à l'ouverture sous Windows.
- Un `IDXGISwapChain` relu exactement pendant une fin de fichier (adresse lue dans mpv, puis gardée) :
  jamais vu, signalé (le même cas que la coquille).
