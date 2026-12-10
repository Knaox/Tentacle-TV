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

## Construire et lancer

Le plus simple : l'artefact `tentacle-tv-msix` d'un run Windows de `desktop.yml` (le paquet du Store,
`libmpv-2.dll` comprise), comme au geste W-3 plus bas. Construit sur ce PC (Git Bash, à la racine du
dépôt, prérequis plus haut) :

```bash
TENTACLE_WINDOWS_FORMAT=zip bash apps/desktop/packaging/windows/package.sh
```

puis, dans PowerShell :

```powershell
& "$env:USERPROFILE\.cache\tentacle-desktop\dist\windows-x64\Tentacle\Tentacle.exe" --user-data=$env:TEMP\tentacle-rust
```

- `--user-data=…` : un profil à part. Sans lui, l'app prend `%APPDATA%\com.tentacle.media`, CELUI
  d'Electron (même base du hors ligne, mêmes pochettes) — essaie d'abord à part.
- Le paquet est une application **fenêtrée** (06/12) : aucune console ne s'ouvre à côté. Le journal
  s'écrit dans `<profil>\logs\tentacle-gpui.log` (ici `$env:TEMP\tentacle-rust\logs\tentacle-gpui.log`,
  repris à chaque lancement), au niveau de `$env:RUST_LOG` (`warn` d'office, `info` pour plus) ; le
  suivre en direct : `Get-Content -Wait <ce fichier>`. **Si quelque chose casse, envoie ce fichier.**
  Une compilation de débogage (`cargo build`, sans `--release`) garde sa console.

## Socle : fenêtre, page, saisie

| # | Geste | Attendu |
|---|---|---|
| 1 | Lancer | une fenêtre « Tentacle » de 1280×800 (au moins 900×600), la page de connexion stylée ; aucune ligne `[compositeur] … impossible` au journal |
| 2 | Affichage à 125 % puis 150 % | texte net, même taille qu'Electron |
| 3 | Glisser la fenêtre vers un écran d'une autre échelle | la page se remet à l'échelle de cet écran |
| 4 | Redimensionner en tirant un bord, lentement puis vite | la page suit ; bords noirs au pire, jamais blancs ni transparents |
| 5 | Agrandir, restaurer | la page remplit la fenêtre à chaque fois |
| 6 | Se connecter (serveur Tentacle, puis Jellyfin direct) | la session tient ; quitter et relancer : toujours connecté (coffre : le fichier `tentacle-vault.json` du profil ; le Gestionnaire d'identifiants n'est pas encore porté) |
| 7 | Taper dans la recherche (AZERTY) : `é è ç à`, `^` puis `e`, AltGr+0 (`@`) | les bons caractères |
| 8 | Ctrl+A / C / V / X dans un champ, Entrée sur la connexion | comme dans Electron |
| 9 | Molette d'un cran, pavé tactile à deux doigts | défilement continu |
| 10 | Un lien externe (Crédits) | le navigateur par défaut (`explorer.exe <url>`) |
| 11 | Lancer une seconde fois (même profil) | la première fenêtre revient devant, la seconde sort |
| 12 | F11 | **pas encore** : le plein écran se demande par le bouton du lecteur (demande écrite à `coquille`) |
| 12a | L'app ouverte (bureau à 100 %, puis 150 %) : son bouton de la barre des tâches, puis Alt+Tab | la mascotte AVEC son chapeau, comme l'icône épinglée et la tuile du Store (1.51.0 : l'`.ico` de l'exécutable et les visuels `targetsize-16` à `24` du paquet) |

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
| 18a | En lecture, pointeur immobile sur l'image, attendre que les commandes s'effacent (3 s) | le pointeur disparaît avec elles, et revient au premier mouvement avec les commandes (1.51.0, `stage/cursor.rs`) ; pointeur sur une autre fenêtre : il reste |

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

## Profil d'Electron repris (axe `win-profil`, 06/12)

Electron ne vivait sous Windows que par le paquet MSIX du Microsoft Store (famille
`DamienROUGE.Tentacle_nc896ct3kqbem`) et rangeait tout dans `%APPDATA%\com.tentacle.media`, que Windows range
en réalité dans `%LOCALAPPDATA%\Packages\DamienROUGE.Tentacle_nc896ct3kqbem\LocalCache\Roaming\com.tentacle.media`.
Le bureau Rust est le MÊME paquet : mis à jour par le Store, il ouvre le même dossier et reprend, une seule fois,
ce que savait Electron — session (sans reconnexion), compte et profil de la Famille en cours, réglages, préférences
de pistes, nouveautés vues, dossier des titres gardés — comme sous macOS (`profile_import/`). Electron n'a jamais
rien chiffré pour l'app (pas de `safeStorage`) : rien à déchiffrer. Ses fichiers sont LUS, jamais modifiés.
Éprouvé sur le Mac : faux profil Windows (`profile_import/windows_tests.rs`), compilation croisée de la reprise
(clippy `-D warnings`). **Jamais lancé sous Windows.**

⚠️ Un `Tentacle.exe` lancé HORS du paquet (zip, `cargo build`, MSIX décompressé) écrit sans `--user-data=` dans le
VRAI `%APPDATA%\com.tentacle.media`, que le paquet du Store verrait ensuite par-dessus le sien : hors du paquet,
toujours `--user-data=`.

Avant (une fois) : Tentacle TV **1.42 du Microsoft Store** (Electron), connecté. Note ce qu'il montre : le serveur,
le compte, le profil de la Famille en cours (avatar en haut), la langue, une préférence de pistes (Réglages ›
Lecture), un titre gardé hors ligne. Puis **quitte-le** (zone de notification › Quitter) :
`Get-Process "Tentacle TV" -ErrorAction SilentlyContinue` ne doit rien rendre.

### Essai A — sur une COPIE du profil (sans risque, avant toute livraison Windows)

```powershell
$pkg = "$env:LOCALAPPDATA\Packages\DamienROUGE.Tentacle_nc896ct3kqbem\LocalCache\Roaming\com.tentacle.media"
$copie = "$env:TEMP\tentacle-reprise\com.tentacle.media"
```

| # | Geste | Attendu |
|---|---|---|
| W-1 | `Test-Path "$pkg\Local Storage\leveldb"`, puis `Test-Path "$env:APPDATA\com.tentacle.media"` | `True`, puis `False` le plus souvent (`True` : un reste de l'app Tauri d'avant — dis-le : la copie ci-dessous n'en prend alors qu'une part) |
| W-2 | `robocopy $pkg $copie /E /XD Cache "Code Cache" GPUCache DawnGraphiteCache DawnWebGPUCache` | la copie, `downloads\` compris (sa taille : `"{0:N1} Go" -f ((Get-ChildItem $pkg -Recurse -File \| Measure-Object Length -Sum).Sum/1GB)`) |
| W-3 | Le bureau Rust, dans `$rust` : l'artefact `tentacle-tv-msix` d'un run Windows de `desktop.yml` (`Copy-Item TentacleTV.msix t.zip; Expand-Archive t.zip .\tentacle-rust; $rust = ".\tentacle-rust"`), ou construit sur ce PC (prérequis plus haut ; Git Bash à la racine du dépôt : `TENTACLE_WINDOWS_FORMAT=zip bash apps/desktop/packaging/windows/package.sh`, puis `$rust = "$env:USERPROFILE\.cache\tentacle-desktop\dist\windows-x64\Tentacle"`) | `$rust` contient `Tentacle.exe`, `libmpv-2.dll`, `build-info.json` |
| W-4 | `$env:RUST_LOG="info"; & "$rust\Tentacle.exe" --user-data=$copie` | le journal (`$copie\logs\tentacle-gpui.log`) dit `[reprise] profil repris : {… "electron":"read" … "session":"electron" … "failed":0 …}` ; l'app s'ouvre sur l'accueil, **sans écran de connexion** |
| W-5 | Regarder | même serveur, même compte, **même profil de la Famille** en cours ; la langue, les préférences de pistes et les réglages d'Electron ; les nouveautés de la 1.50 une fois (Electron avait vu la 1.42) |
| W-6 | Hors ligne | les titres gardés dans Electron sont listés et se lisent réseau coupé (un dossier des médias choisi ailleurs dans Electron reste le même) |
| W-7 | Quitter, relancer la commande de W-4 | toujours connecté ; aucune nouvelle ligne `[reprise]` (une seule fois) |
| W-8 | `(Get-Content "$copie\tentacle-store.json" \| ConvertFrom-Json).tentacle_profile_import` | le marqueur de la reprise (aucun secret) ; le jeton n'est PAS dans ce fichier, il est dans `tentacle-vault.json` à côté |
| W-9 | `Remove-Item -Recurse -Force "$env:TEMP\tentacle-reprise"` (et `.\tentacle-rust`, `t.zip` s'ils viennent de l'artefact) | le PC comme avant ; Electron n'a pas été touché |

### Essai B — le vrai chemin, à la première livraison Windows (le Store)

Electron 1.42 du Store installé et connecté, l'état noté comme plus haut. Le Store le met à jour vers le bureau Rust
(comment la version arrive : section de l'axe `win-maj`). Ouvrir Tentacle TV depuis le menu Démarrer.

| # | Geste | Attendu |
|---|---|---|
| W-10 | Premier lancement | comme W-4 à W-6 : accueil sans connexion, même compte, même profil de la Famille, mêmes réglages, titres gardés présents |
| W-11 | `Get-ChildItem $pkg` | `tentacle-store.json`, `tentacle-vault.json`, `tentacle-core.db` APPARUS à côté de `Local Storage`, `Local State` et `tentacle-local.db` d'Electron, toujours là ; `backups\` si la base du hors ligne a changé de palier ; le marqueur se lit comme en W-8 avec `$pkg` |
| W-12 | Quitter, relancer | toujours connecté, rien de repris deux fois |

Si quelque chose manque : le marqueur (W-8), et `$pkg\logs\tentacle-gpui.log` (lignes `[reprise]`).
