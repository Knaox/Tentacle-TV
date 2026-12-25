# Le canal de banc du bureau GPUI — contrat

Piloter et relire l'app **sans passer devant l'utilisateur**. Ouvert par la variable d'environnement
`TENTACLE_BENCH_PORT=<port>` SEULEMENT, sur `127.0.0.1`. Une requête JSON par ligne, une réponse JSON par ligne
(`{"ok": true, …}` ou `{"ok": false, "error": "<code>"}`).

```bash
apps/desktop/bench/launch.sh 5710 ~/…/session.json TENTACLE_THEME=light     # paquet agent, arrière-plan, profil jetable
apps/desktop/bench/ask.py 5710 '{"op":"waitCalm"}' '{"op":"shot","path":"/tmp/x/a.png"}' '{"op":"quit"}'
```

| `op` | Champs | Fait |
|---|---|---|
| `state` | — | `route`, `routes` (motifs posés), `theme`, `lang`, `inFlight`, `imagesLoading`, `transition`, `scrollTop`, `window` (`width`, `height`, `scale`, `fullscreen`, `maximized` : l'état que GPUI tient de la fenêtre), `active`, `modal` (une modale ouverte), `modalShown` (une modale MONTRÉE : une modale d'une page attend, suspendue, sous une scène plein cadre), `navMenu` (`account`, `editor`, `connectivity` ou `null` : le menu ouvert de la colonne), `pagesAlive` (hôtes de page vivants), `images` (le cache : `entries`, `decodedMb`, `cpuMb`, `inUseMb`, `encodedMb`, `loads`, `imgLoads`, `evictions`) |
| `navTimes` | — | la dernière navigation, en ms depuis l'appui : `born` (la page naît), `data`, `reveal` (la page quittée a commencé de partir : l'arrivée se VOIT), `gone`, `whole` (ses données et ses images à l'écran sont là), `content` et `mainImage` (ce que la page dit d'elle), `frameCpuMs` (le processeur du fil de l'interface, image par image, depuis la naissance) |
| `poke` | — | réveille la page courante comme une réponse du moteur (`cx.notify()`), SANS souris ; `state.pageRenders` compte les rendus de l'hôte de page — une vue en cache qui ne suit plus sa page ne bouge pas |
| `waitCalm` | `ms` (8000) | attend ni demande au moteur, ni image, ni transition, 300 ms de suite ; `timeout` sinon |
| `go` | `route` | `route::navigate` (une adresse du web : `/library/abc?sort=name`) |
| `back` | — | l'adresse d'avant ; `ok: false` s'il n'y en a pas |
| `pointer` | `x`, `y` ou `find` ; `pressed` | déplace le pointeur (survol) ; `"pressed": true` : bouton gauche tenu (un glisser) |
| `leave` | — | le pointeur SORT de la fenêtre (vers une autre fenêtre, vers le PiP), sans dernier mouvement : un `MouseExited` à la dernière place vue, comme quand la main part vite. `state.pointer` dit ensuite où GPUI croit le pointeur |
| `front` | `on` | l'app passe derrière une autre (`false`) ou revient devant (`true`), par le chemin de la vraie activation : une fenêtre de banc n'est jamais active, elle se croit devant jusqu'à cet ordre |
| `down` / `up` | `x`, `y` ou `find` | appui / relâché du bouton gauche, seuls (le début et la fin d'un GLISSER) |
| `click` | `x`, `y` ou `find` ; `count` (1) ; `button` (`right`, `back`, `forward`) | clic gauche (2 = double clic), droit, ou l'un des boutons de côté de la souris (le retour) |
| `wheel` | `x`, `y` ou `find` ; `dx`, `dy` ; `notch` ; `phase` | molette en points (`dy` négatif : vers le bas). Par défaut un déplacement PRÉCIS (pavé tactile ; `"phase": "started"` \| `"ended"` borne un geste, deux crans à plus de 28 ms font deux gestes) ; `"notch": true` : un cran de SOURIS (en lignes, sans verrou d'axe). Maj + molette = un `dx` (la plateforme la rend horizontale) |
| `key` | `key` | `cmd-k`, `shift-tab`, `enter`, `escape`, `a`… (une touche nommée n'insère aucun caractère) |
| `type` | `text` | frappe caractère par caractère dans le champ qui a le focus |
| `find` | `name` (préfixe) | les repères posés : `marks: [{ name, x, y, width, height }]` |
| `shot` | `path` | PNG du rendu de la fenêtre, **relu du GPU sans écran** (`Window::render_to_image`) — macOS seulement : GPUI 0.3.11 n'a pas cette relecture sous Linux ni sous Windows (`capture_failed`) ; sous Linux, capturer l'écran d'un KWin virtuel (`spectacle`, ci-dessous) |
| `theme` | `mode` : `light` \| `dark` | bascule en direct |
| `skin` | `theme` : un thème prêt (`ink`, `lagoon`, `abyss`, `moss`, `gold`, `ember`, `cherry`, `silver`) ou un code (`mue-298-68-330-150-77`), `mode` : `keep` \| `blend` \| `take`, `film` : un code ou `null`, `from` : l'adresse d'une image (`file://` comprise) — tous facultatifs | les couleurs, comme les réglages les posent ; rend `theme`, `mode`, `film`, `moving`, `page`, `key` ; un code faux : `bad_request`, rien ne change |
| `skinTrace` | — | le coût du dernier `skin` : `done`, `frames`, `wallMs` et `cpuMs` (`median`, `p95`, `max` par image ; le processeur du fil de l'interface) |
| `play` | `steps` : `[{ "do", "frames", … }]` | joue un PARCOURS dans l'app, un évènement par image de l'écran, et le mesure (`frames`). `wheel` : `x`, `y`, `dx`, `dy` à chaque image (`coast` : l'élan d'un pavé tactile, qui s'éteint ; `notch` : une souris ; `every` : une image sur n) · `move` : le pointeur de `x`, `y` à `x1`, `y1` (`pressed` : bouton tenu) · `ask` : une `request` du canal, une fois · `wait` : rien. `frames.playing` dit quand il finit |
| `frames` | `start`, `stop`, `raw`, `hz` (120) | le coût de chaque image depuis `start` (ou `play`) : `cpuMs` (le fil de l'interface, d'une image à la suivante, évènements compris), `minstr` (millions d'instructions du processus), `wallMs` ; `wakes` : qui a demandé ces images (la ligne de code), et pourquoi une vue portée s'est reconstruite ; sous macOS et Linux `screen` : `gpuMs` (la carte graphique ; sous macOS, page et couches du verre), `shownMs` (entre deux arrivées à l'écran), `missed` (images manquées à `hz`), `waitedMs` (attente d'une image libre), sous Linux `encodedMs` (l'écriture de l'image par le fil de l'interface). `raw` : chaque valeur. Le parcours d'une minute, prêt à lancer : `bench/fluide.py <port>` |
| `census` | `ask` | recense la prochaine page dessinée, puis la rend : primitives, lots, et `painted` — combien de fois l'écran est peint, par sorte (`invisible` : à l'opacité nulle) |
| `ribbon` | `item`, `picture`, `sheets` (les adresses des planches de vignettes), `columns`, `rows`, `count` | le ruban de CE titre à la planche `/dev/mue`, et la lecture de son film entier |
| `ribbonTrace` | — | `done`, `ms`, `read` (y avait-il à lire ?) de la dernière lecture |
| `lang` | `lang` : `fr` \| `en` | bascule en direct |
| `resize` | `width`, `height` | la fenêtre change de taille, en points |
| `quit` | — | ferme l'app |

Codes de refus (liste fermée) : `bad_json`, `bad_request`, `no_window`, `not_found`, `no_capture`, `capture_failed`,
`timeout`, `closed`.

- **Coordonnées** : en points, repère de la fenêtre (origine en haut à gauche, bandeau des feux compris).
- **Fenêtre visée** : la page, sauf `"window": <n>` sur n'importe quelle requête — la n-ième fenêtre de l'app dans l'ordre de leur création (`1` : le PiP détaché ou ancré de macOS). Ses repères se lisent par `find` comme ceux de la page.
- **Pendant un défilement**, un repère garde la place de sa dernière construction : ce qui défile se rejoue sans se
  refaire (`kit/src/carry.rs`). Deux dixièmes de seconde après, il est juste (`waitCalm` suffit).
- **Repères** : un élément se rend trouvable par `div().relative().children(bench::probe("zone.nom"))` ; les boutons du
  kit (`Button`, `IconButton`) le sont par leur identifiant. Inerte hors d'un banc.
- **`shot`** exige un binaire construit avec la fonction `bench` (`--features bench`) ; sans elle : `no_capture`. Les
  feux de la fenêtre (AppKit) et la VIDÉO (une couche sous la fenêtre) n'entrent pas dans la capture : la vidéo se
  prouve par sa trace (`video-params`, `video-target-params`, images affichées).
- **Écran verrouillé** (`ioreg -n Root -d1 | grep -c CGSSessionScreenIsLocked` = 1) : rien ne se dessine — ne rien conclure.
- **Autres variables de banc** : `TENTACLE_BENCH_SESSION` (session posée avant le moteur), `TENTACLE_DATA_DIR` ou
  `--user-data=`, `TENTACLE_VAULT=memory`, `TENTACLE_BACKGROUND=1` ou `--background`, `TENTACLE_ROUTE` (adresse
  d'ouverture), `TENTACLE_THEME`, `TENTACLE_LANG`, `TENTACLE_WINDOW=<largeur>x<hauteur>` (la taille de la
  fenêtre en points, 960 × 600 au moins ; défaut 1440 × 900), `TENTACLE_OPENING` (l'ouverture du lancement, tue sur un
  banc : `1`, à sa vitesse ; `8`, huit fois plus lente ; `@1160,1600`, figée, une touche mène au suivant puis la joue),
  `TENTACLE_REDUCE_MOTION=1` ou `0` (mouvement réduit, ou les animations, quoi que dise le système),
  `TENTACLE_POWER_MODE=low` ou `normal` (économie d'énergie sur batterie, ou non), `DBUS_SYSTEM_BUS_ADDRESS` (Linux : un bus à
  soi, avec un faux service d'énergie ; sans lui, un banc ne demande jamais le mode performances à la machine).
- **La cadence** : GPUI bride une fenêtre inactive à 30 images par seconde. `TENTACLE_BENCH_FULL_RATE=1` lève la bride : la
  fenêtre de banc, toujours en arrière-plan, dessine à la cadence de l'écran (120 Hz), comme au premier plan. ⚠️ Son
  processeur reste celui d'une app en arrière-plan sur un Mac au calme (2 GHz au lieu de 3,4 à 4).
- **`TENTACLE_BENCH_RATE=full`** (binaire `bench`) : la fenêtre d'arrière-plan à la cadence de l'écran (120 Hz), comme au
  premier plan. D'office GPUI bride une fenêtre inactive à 30 images par seconde : une attente comptée en images y dure
  quatre fois trop. ⚠️ Son processeur reste celui d'une app en arrière-plan sur un Mac au calme (2 GHz au lieu de 3,4 à 4).
- **`TENTACLE_BENCH_H2C=1`** : les images en HTTP/2 sans TLS, vers un mandataire local — ce que fait un serveur derrière HTTPS.
- Une panique de l'app SORT (code 101) : jamais de dialogue de plantage au premier plan.

## Plusieurs bancs à la fois

Une fenêtre de banc est poussée hors de l'écran : seul un COIN en reste visible, sans quoi GPUI ne la
dessine plus (`shot` blanc). Chaque port a son coin (`background_corner`, `shell/src/main_window.rs`) — la
dizaine du port est la session, l'unité le lancement (trois au plus par session : `…0`, `…1`, `…2`) —
et aucun coin n'en contient un autre : deux bancs de sessions différentes ne se masquent jamais. Deux
lancements au MÊME port se masquent : un port par lancement.


## Le menu de débogage dans un banc

`TENTACLE_DEBUG_MENU=1` pose le menu (bouton DEBUG, F9) dans un banc comme dans `run.sh`. Ses repères :
`dbg-launch`, `dbg-tab-actions`, `dbg-tab-diagnostic`, `dbg-pin`, `dbg-copy`, `dbg-close`, une ligne d'action
`dbg-row-<id>` et ses choix `dbg-choice-<id>-<choix>`, le badge de la vidéo `dbg-badge`. Une LETTRE lance son
action, panneau ouvert et focalisé (`{"op":"key","key":"f9"}` puis `{"op":"key","key":"p"}`).

- **« Copier »** (`dbg-copy`) écrit AUSSI le rapport dans `<temp>/tentacle-debug/diagnostic.txt` : un clic de banc
  n'a pas de numéro de série Wayland, le presse-papiers ne le reçoit pas.
- **Jouer une mire sans serveur** : `TENTACLE_DEBUG_FILE=<fichier>` puis `{"op":"go","route":"/dev/lecture"}` (ou
  la lettre `o`) — la page d'essai du lecteur (même cœur de mpv, même surface), publique (`/dev/*`), muette. Le
  verdict « Lecture » du diagnostic et le badge s'y lisent ; `dev-player-leave` (ou Échap, page focalisée) en sort.
- **Voir sous Linux** : pas de `shot` ; l'app dans un KWin VIRTUEL (`kwin_wayland --virtual`), puis `spectacle -b -n
  -f -o x.png` lancé dans cette session — la vidéo (une sous-surface) y est. Un écran virtuel est en SDR : le
  verdict d'une mire HDR y dit « NON — transmis, mais l'écran est en SDR », ce qui est vrai.

## La colonne et le retour

Chaque ligne de la colonne a son repère (`find` avec `"name":"nav-"`) : `nav-brand`, `nav-collapse` (replier),
`nav-search`, `nav-tab-home`, `nav-tab-recommendations`, `nav-tab-lib-<id>`, `nav-tab-watchlist`,
`nav-tab-favorites`, `nav-customize`, `nav-octave`, `nav-downloads`, `nav-wt`, `nav-bell`, `nav-avatar`. Ils
survivent aux navigations (la colonne aussi). Le bouton de retour : `nav-back`, absent quand il n'y a nulle part où
revenir. Menu ouvert, ses lignes ont le leur (`nav-account-…`) ; refermé, ils s'en vont.

## Limites connues

- Après `go`, la page QUITTÉE se redessine pendant sa sortie : `find` peut encore rendre ses repères (cartes,
  rangées). Filtrer par le préfixe de la page visée, ou lire `state.route` d'abord.
- Un `click` joué moins d'une seconde après l'arrivée d'une page peut tomber pendant son entrée (rien ne se passe) :
  `waitCalm`, un `pointer` au même endroit, puis `click`.
- Les lignes d'un menu de la colonne n'ont leur repère que menu OUVERT (`state.navMenu`).


## Un glisser

GPUI ne pose la cible d'un dépôt (`on_drop`, `drag_over`) qu'à l'image suivant le départ du glisser :
`down`, des `pointer` avec `"pressed": true` espacés de quelques dizaines de millisecondes, puis `up`.
`apps/desktop/bench/drag.py <port> x0 y0 x1 y1 [pas]` le joue.

## Le plein écran (`fullscreen.py`, Linux)

`apps/desktop/bench/fullscreen.py <port> [--watch <itemId>]` : F11 prend puis rend le plein écran d'une page (la
fenêtre à sa taille d'avant) ; avec un titre, le lecteur rend à sa sortie le plein écran qu'IL a pris et garde celui
que l'utilisateur avait (`state.window.fullscreen`). L'app dans un KWin virtuel, fenêtre NORMALE et active — sans
`TENTACLE_BACKGROUND` : le raccourci vise la fenêtre qui a le clavier. Une VRAIE touche du compositeur
(`org_kde_kwin_fake_input.keyboard_key`) exige une touche d'amorce : le clavier factice naît à sa première touche,
KWin redonne alors le clavier à la fenêtre (`wl_keyboard.enter`, la touche déjà tenue) et l'app ne reçoit jamais
l'appui.

## Voir la COMPOSITION, image par image (`winrec`, `winspike`)

`shot` relit le GPU : il ne voit ni les verres natifs ni les couches Metal « dessus » telles qu'AppKit les COMPOSE.
Un défaut de composition (un cadre de couche qui arrive une trame avant son image : I-3, I-4, I-5 de la vague 4I)
se voit par ScreenCaptureKit, sur la fenêtre du banc même poussée au coin hors de l'écran :

```bash
swiftc -O apps/desktop/bench/winrec.swift -o /tmp/winrec && swiftc -O apps/desktop/bench/winspike.swift -o /tmp/winspike
WINREC_HALF=1 /tmp/winrec <pid> /tmp/rec 20 0,0,1440,900 &   # chaque trame COMPOSÉE qui change (PNG + times.txt)
apps/desktop/bench/ask.py <port> …                           # la rafale, pendant ce temps
/tmp/winspike /tmp/rec                                       # images transitoires (fantômes d'une ou deux trames)
WINSPIKE_SCALE=1 /tmp/winspike /tmp/rec ref 8 60,425,400,30  # une zone qui ne doit pas changer, contre sa référence
```

Exige l'autorisation « Enregistrement de l'écran » du terminal. Les instants de `times.txt` sont ceux de l'horloge de
l'hôte, comme ceux de `TENTACLE_GLASS_TRACE` : une image fautive se relie à SA ligne de trace (`F`, `D`, `W`, `S`).

## La mémoire sous macOS (`footprint`, `vmmap`)

La colonne « Mémoire » du Moniteur d'activité est l'EMPREINTE (`footprint <pid>`), mémoire de la carte comprise
(mémoire unifiée) : ce que Linux et Windows ne comptent pas au processus y est. `mem_parcours.py` et `mem_session.py`
la relèvent étape par étape ; `vmmap <pid>` dit QUELLES surfaces (`IOSurface … 2880x1800 … 'CAMetalLayer'`).

- **Lire les postes** : « IOSurface » = les images des couches Metal (la page, les couches « dessus » du verre, la
  couche vidéo) ; « IOAccelerator (graphics) » = les textures (atlas, images) ; « IOAccelerator » sans « graphics » =
  le tas de mimalloc (il étiquette ses pages 100) ; « app-specific tag 1 » = les grands blocs (`big_alloc.rs`) ;
  « MALLOC_* » = le tas du système (mpv, FFmpeg, AppKit) ; « Owned physical footprint (unmapped) (graphics) » = la
  mémoire que le pilote graphique tient pour le processus sans la lui montrer — les images décodées par
  VideoToolbox (23,7 Mo par image 4K) et ~50 Mo dès qu'une fenêtre se REDESSINE, rendus 1 à 2 s après sa dernière image.
- **Une page qui se redessine sans fin** (un curseur qui clignote, un aperçu animé) coûte donc ~70 Mo tant qu'elle est
  affichée : `state.pageRenders` relevé deux fois à 5 s d'écart le dit (0 au repos).
- **Sous pression mémoire** (beaucoup de sessions, `vm_stat` : pages dans le compresseur), une page compressée compte
  dans l'empreinte, et une page libérée APRÈS avoir été compressée y reste comptée (`MALLOC_SMALL (empty)` « swapped »)
  : un relevé « après une lecture » pris sur un Mac chargé est un majorant.
- **Témoins** (un avant / après sur le MÊME binaire) : `TENTACLE_DRAWABLE_REST=off` (la réserve d'images des couches
  n'est pas rendue au repos ; `=trace` le dit), `TENTACLE_SAME_PAGE=off` (une page identique se redessine ; `=trace`
  compte) — `vendor/README.md`, retouches n° 3 et 4 ; `TENTACLE_SYSTEM_HEAP=default` (le tas du système d'office :
  mpv et FFmpeg gardent les pages de leurs blocs libérés — `tentacle-gpui/src/system_heap.rs`). Un banc lancé
  directement se relance une fois avec `MallocSpaceEfficient=1` (`ps eww <pid>` la montre) ; l'app empaquetée la
  reçoit de LaunchServices.
- **L'image COMPOSÉE** d'une fenêtre de banc (verres natifs compris), sans autorisation de plus que la capture d'écran :
  `screencapture -x -o -l <numéro de fenêtre>` ; deux captures se comparent par `compare -metric AE` (ImageMagick).
- Un port par banc ET une dizaine par session (`background_corner`) : les ports `…2` à `…9` d'une même dizaine
  tombent au même coin, deux fenêtres s'y recouvrent et celle du dessous ne se redessine plus.

## La mémoire sous Linux, sans écran (`mem_linux.sh`)

Les bancs `mem_*` d'avant lisent `footprint` et `vmmap` (macOS). Sous Linux :

```bash
export CARGO_TARGET_DIR=…                                  # le binaire de `pnpm dev:desktop` (sans `bench`)
apps/desktop/bench/mem_linux.sh 5730 <profil> <dossier>     # KWin virtuel, app, parcours, arrêt
python3 apps/desktop/bench/mem_linux.py <pid>               # un relevé, ventilé par poste
```

- `mem_linux.sh` ouvre un KWin VIRTUEL à lui (rien sur la session de l'utilisateur, ni fenêtre ni son), y lance
  l'app sur `<profil>` (jetable : l'écran de connexion ; une session de banc : l'accueil — jamais un profil de
  l'utilisateur, refusé), joue `mem_linux_parcours.py` (repos 60 s, accueil défilé puis remonté, cinq pages) et
  écrit `<dossier>/releve.tsv`. `MEM_SCREEN` (3840x2160) et `MEM_SCALE` (2) : l'écran simulé — les images se
  décodent à l'échelle de l'écran, une mesure à l'échelle 1 pèse quatre fois moins d'images.
- Les colonnes : **PSS** (la colonne « Mémoire » du Moniteur système de Plasma), RSS, privé, **anonyme** et
  **swap** (ce que le code alloue : le nombre stable — le PSS porte les pages de fichiers, binaire et pilote
  graphique, que le noyau reprend sous pression et que deux instances se partagent), VRAM (`nvidia-smi pmon`).
- Une machine qui compile à côté swappe : lire l'anonyme AVEC le swap. Deux instances du même fichier binaire en
  même temps se partagent son PSS : une copie du binaire par instance mesurée.
- **Le PSS dépend des AUTRES bancs** (03/12, soir) : il divise chaque page de fichier par le nombre de processus
  qui la mappent, et les bibliothèques du pilote graphique pèsent ~100 Mo résidents par instance. Le même accueil
  lu à 220 Mo seul tombait à 148 dès qu'un autre banc `tentacle-gpui` tournait — d'où un « 138 Mo » du matin que
  l'utilisateur, seul sur son poste, lisait bien plus haut. Un avant / après se compare en **RSS et anonyme** (ils
  ne dépendent pas des voisins) ; le PSS, seulement entre deux relevés pris sans autre instance.
- `TENTACLE_CODE_RELEASE=off` : le code des bibliothèques et du binaire reste résident (`code_pages.rs`) — le
  témoin d'une mesure ; `=trace` : chaque rendu est dit au journal (`[mémoire] code rendu : 46 Mo (fichiers
  résidents 73 → 30 Mo)`). Un relevé pris juste après un rendu est flatteur : le code qui sert revient dans la
  minute (28 → 58 Mo à l'accueil). `TENTACLE_WINDOW=1920x1036` : la fenêtre agrandie d'un écran 3840 × 2160 à
  l'échelle 2.
- Un `pointer` du canal ne fait PAS naître l'aperçu d'une carte (mini-carte, bande-annonce) : il faut la vraie
  souris du compositeur — dans un KWin virtuel lancé avec `KWIN_WAYLAND_NO_PERMISSION_CHECKS=1`, un client
  `org_kde_kwin_fake_input` qui RESTE vivant le temps du survol (le périphérique part avec lui).
- Le plancher du cadre : `cargo build --profile fast -p tentacle-gpui --example blank_window` (une fenêtre GPUI
  vide), puis `TENTACLE_GPUI_BIN=…/examples/blank_window mem_linux.sh <port> <profil> <dossier> -- python3 apps/desktop/bench/mem_linux.py`.

## La mémoire au défilement (`mem_defile.py`) et qui tient le tas (`heap_trace.py`)

`mem_linux.sh` mesure un écran au repos ; `mem_defile.py`, une app qu'on parcourt, d'une version à l'autre :

```bash
python3 apps/desktop/bench/mem_defile.py <port> <pid> <dossier> parcours repos     # l'app tourne, canal ouvert
SOURIS="fakeinput -" python3 apps/desktop/bench/mem_defile.py … parcours            # une main : les cartes se survolent
python3 apps/desktop/bench/mem_defile.py <port> <pid> <dossier> tours extension octave
```

- **`tenu` = anonyme + ÉCHANGE**, la colonne qui se compare. Sur une machine chargée, le noyau pousse d'un coup 40 à
  50 Mo d'anonyme en échange : l'anonyme seul « redescend » sans que rien ne soit rendu.
- **La taille du catalogue compte plus que tout** : 120 films ne montraient aucun écart entre deux versions, 2 500 si.
  La couleur range une bibliothèque ENTIÈRE dès son ouverture (`library/rest.rs`) : toutes ses cartes naissent.
- **Une vraie souris**, ou l'on ne mesure pas ce que vit l'utilisateur : une carte survolée prépare sa fiche (son décor,
  son logo), sa bande-annonce, ses couleurs. Le même accueil défilé : 107 Mo par le canal, 157 à la main.
- **Jamais aux premiers lancements d'un binaire** (un nouveau chemin suffit) : le pilote NVIDIA y compile ses shaders, 15 Mo
  de plus du début à la fin, au premier et parfois au deuxième. Le lancer pour rien tant que l'étape `départ` baisse.
- **Qui tient le tas** : un binaire `bench` lancé avec `TENTACLE_HEAP_TRACE=<dossier>` (`tentacle-gpui/src/heap_trace.rs`)
  écrit à chaque `touch <dossier>/ask` les blocs vivants par pile d'appels et les pages de mimalloc ; `TAS=<dossier>`
  le demande au bout de chaque étape. `heap_trace.py <dossier> <rang>` les nomme ; `--against <rang>` : ce qui a
  grossi ; `--pages` : ce que le tas garde pour rien. Le binaire doit garder ses noms : le profil `fast` les retire au
  lien (`strip`) ; un `cc` placé devant dans le `PATH`, qui ôte `-Wl,--strip-all`, évite de tout recompiler.
- **Témoins** : `TENTACLE_IMAGE_GHOST=off` (les images peintes gardent leur copie), `TENTACLE_RECLAIM=soft` (les fils de
  fond ramassent sans forcer), `TENTACLE_IMAGE_ENCODED_MB`, `TENTACLE_IMAGE_CACHE_MB` ; binaire `bench` :
  `TENTACLE_BIG_KB` (à partir de quelle taille un bloc va droit au système).
