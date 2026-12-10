# À essayer — le PiP redimensionnable (3 déc. 2026)

Le PiP se redimensionne à la souris sur les trois systèmes. **Linux (KDE Wayland) est éprouvé** (banc
`TENTACLE_PLAYER_BENCH=pip`, 24 cas, et une vraie souris dans un KWin virtuel). **macOS et Windows ne
l'ont jamais été** : le code est écrit d'après les sources de GPUI et d'AppKit / Win32, compilé en
croisé quand la chaîne existe — cette fiche dit ce qu'il faut y essayer.

Une règle commune (`tentacle-gpui-player/src/pip/resize.rs`, `rules.rs`) : le bord tiré mène, le
ratio de l'image suit, la vidéo fait de **256 × 144** à **60 % de l'écran** (flottant) ou **45 % de la
fenêtre de l'app** (ancré), en largeur et en hauteur ; le coin d'en face ne bouge pas. La largeur
choisie est retenue sur l'appareil (clé `tentacle_pip_video_width`, celle du bureau d'avant) : le PiP
suivant, même après relance, s'ouvre à cette taille.

## Ce qui empêchait de redimensionner

| Système | Cause | Correctif |
|---|---|---|
| Linux | superposition `layer-shell` : ni bordure ni redimensionnement du compositeur ; la molette seule, 7 % par cran, rien pour la signaler | poignée à nous : les deux bords d'en face du coin tenu et leur coin ; molette à 10 % |
| macOS | GPUI ne pose le masque `Resizable` que sur une fenêtre à barre de titre ; le masque ajouté ensuite (3 déc.) n'offrait toujours aucun bord (vague 4K) | poignée à nous, comme Linux : les deux bords d'en face du coin tenu (4 déc.) |
| Windows | l'appui sur la bande de 6 DIP passait par GPUI, qui le remettait à la vue ; elle lançait le glisser de la fenêtre, dont `ReleaseCapture` annulait le redimensionnement : la fenêtre se DÉPLAÇAIT ; puis (1.50.0, retour de Damien) une bande de 6 DIP et des coins de 6 × 6, difficiles à saisir | l'appui sur un bord va droit au système ; la garde `WM_SIZING` applique la règle commune ; depuis la 1.51.0, une bande de 8 DIP et des coins de 28 DIP le long des bords (`pip/win_grips.rs`) ; ancrée, seuls les bords d'en face du coin tenu |

## macOS — ANCRÉ dans la fenêtre (4 déc. 2026, vague 4K : K-8, K-9, K-10)

Ce qui a changé, et pourquoi (« le PiP ne reste pas attaché à l'app ; je ne peux pas le
redimensionner ») :

- **Il ne restait pas attaché** : la fenêtre PiP SUIVAIT la fenêtre de l'app par les avis d'AppKit
  (`NSWindowDidMoveNotification`), qui n'arrivent qu'aux pauses et à la fin d'un déplacement — elle
  traînait puis sautait ; et la bande de titre invisible de sa fenêtre laissait AppKit l'emporter,
  par son haut, hors de l'application. Désormais : une **fenêtre FILLE** de la fenêtre de l'app
  (le serveur de fenêtres la déplace avec elle), dans la **zone de la page** (sous les feux), à une
  place que la main choisit et qui est retenue (`tentacle_pip_docked_spot`, la clé de Linux) ; la
  bande de titre est à l'app (`app_owns_titlebar_drag`).
- **Il ne se redimensionnait pas** : le masque `Resizable` posé par la file de la fenêtre ne
  prenait pas (fenêtre GPUI de genre `PopUp`, style « Titled » sans barre : aucun bord offert,
  constaté au banc). La poignée est désormais À NOUS, comme sous Linux (`pip/view_hand.rs`) : les
  deux bords d'en face du coin tenu, et leur coin, au curseur de redimensionnement ; le coin libre
  s'éclaire au survol.
- **Deux icônes** : ancrée, le bouton montre une image qui SORT d'un cadre ouvert (« Détacher sur
  le bureau ») ; détachée, une image DANS un cadre fermé (« Ranger dans l'application »).

Éprouvé au banc (`TENTACLE_PLAYER_BENCH=pip`, épreuve `pip_mac.rs`, gestes passés par la vue avec un
pointeur d'écran factice) — jamais à la main sur l'écran. À regarder :

| Geste | Attendu |
|---|---|
| Réduire (bouton PiP, touche I) | l'image part du lecteur et se pose en bas à droite de la PAGE (sous la barre des feux), dans la fenêtre |
| Déplacer la fenêtre de l'app par sa barre | la carte part AVEC elle, sans retard ni saut (Mission Control, glisser rapide compris) |
| Redimensionner la fenêtre de l'app | la carte reste dans la page, à sa place (dans son coin si elle y était) ; trop grande (45 % au plus), elle rétrécit, et regrandit avec la fenêtre |
| Appuyer sur l'image (pas sur un bouton) et bouger | la carte suit la main, librement, et s'arrête à 20 points du bord de la page — jamais dehors |
| Relâcher, puis réduire plus tard / relancer l'app | la carte reparaît à la place choisie |
| Survoler un bord : celui d'en face du coin le plus proche | curseur de redimensionnement, le coin libre s'éclaire |
| Tirer ce bord ou ce coin | la carte grandit vers le milieu, le coin tenu immobile, au ratio de l'image ; 45 % de la page au plus, 256 × 144 au moins |
| Molette sur l'image | 10 % par cran |
| Double clic sur l'image, en HAUT compris | « revenir au lecteur » (plus d'agrandissement de fenêtre) |
| Bouton en haut à droite (image qui sort du cadre) | détache : au-dessus des autres fenêtres, sur tous les bureaux ; elle se glisse par l'image et ses bords se tirent aussi (60 % de l'écran au plus) |
| Bouton (image dans le cadre) | range dans l'application, à la place retenue |
| Réduire la fenêtre de l'app dans le Dock | la carte part avec elle et revient avec elle |
| Mettre la fenêtre de l'app en plein écran PENDANT le PiP | **jamais essayé** : la carte devrait suivre (fenêtre fille) — sinon le dire |
| Un menu de l'app sous la carte | la carte reste au-dessus de la page (une fenêtre fille), les menus de l'app au-dessus d'elle |

À surveiller dans le journal : « RefCell already borrowed » (défaut E-1).

## Windows — la transition et les bords (10 déc. 2026, 1.51.0)

Retour de Damien sur la 1.50.0 (paquet du Store) : l'entrée en PiP et le retour saccadaient, et la fenêtre PiP
se redimensionnait mal. Cause : la FENÊTRE se déplaçait et changeait de taille image par image (`SetWindowPos`
toutes les 16 ms) ; à chaque pas GPUI refaisait sa chaîne d'échange, mpv la sienne, et l'image n'avait pas la taille
de la fenêtre. Désormais, comme sous Linux, c'est l'IMAGE qui vole : la fenêtre PiP se pose d'un coup, la couche
DirectComposition passe dans une fenêtre d'envol et le compositeur l'anime lui-même (`video/pip_win_flight.rs`,
`surface/windows_flight.rs`, règles `pip/win_flight.rs`) ; la couche garde l'échelle du tampon présenté jusqu'au
suivant (`surface/windows_pose.rs`). Tant que l'image est dans la fenêtre PiP, mpv GARDE la taille du lecteur :
la couche se pose à l'échelle (filtrée) d'un tampon qui ne change pas — sinon, mpv changeant de tampon sur son
fil, l'image paraissait une ou deux images à la mauvaise échelle (mesuré : 33 à 80 ms). Un bord tiré : l'image
suit la fenêtre dans le message même.

Mesuré sur la VM (écran 1920 × 1080 à 30 Hz, banc `TENTACLE_PLAYER_BENCH=pip`, Desktop Duplication pour les
images à l'écran) : l'entrée passe de 9 à 12 images sur 17 à 18 rafraîchissements (trou de 136 à 340 ms, image à
une autre taille que son tampon 350 à 450 ms) à une image par rafraîchissement dès le départ de l'envol et 0 ms
d'image à la mauvaise taille ; de même pour un cran de molette et le retour. Les prises des bords et un bord tiré sont éprouvés
par messages (`player_bench/pip_win_hand.rs`), PAS encore à la vraie souris — c'est ce qu'il reste à regarder :

| Geste | Attendu |
|---|---|
| Réduire (bouton PiP) | l'image glisse du lecteur à son coin, sans saut ni image écrasée ; la fenêtre PiP n'apparaît qu'à l'arrivée |
| Revenir au lecteur | l'image regagne sa place et la page du lecteur paraît dessous, sans éclair noir |
| Survoler le bord gauche ou le haut (ancrée) | flèches du système sur 8 DIP ; le coin haut-gauche sur 28 DIP le long de chaque bord |
| Survoler un bord, flottante | les quatre bords et les quatre coins |
| Tirer un bord ou un coin | l'image suit la main sans retard ni bandes ; nette au lâcher |
| Molette | 10 % par cran, l'image glisse |

## Windows — le reste (non éprouvé)

**Vague 4K (4 déc.) — ce qui change, ce qui reste.** Les deux icônes (K-9) sont là (vue commune), et la bande de
titre de la fenêtre PiP est déclarée à l'app (`app_owns_titlebar_drag`, sans effet connu sous Windows). Le reste
de K-8 et K-10 n'est PAS fait pour Windows : aucun poste ni chaîne croisée ici (`x86_64-w64-mingw32-dlltool`
manque pour la cible GNU ; voir le rapport de l'axe pour la cible MSVC). Ce qu'il faudrait, sur le modèle de macOS :

1. **Rester DANS la page** : ancrée, la fenêtre est POSSÉDÉE par la principale (toujours devant elle, part avec
   elle) et suit ses changements par `observe_window_bounds` (`stage/pip.rs`) — un déplacement passe par la
   boucle modale de Windows : vérifier qu'elle suit SANS retard (sinon : `WM_WINDOWPOSCHANGED` de la principale
   sous-classée, comme `windows_hooks.rs` le fait pour la PiP).
2. **Place libre retenue** : appliquer `pip/docked.rs` (`origin`, `clamp`, `spot_of`, clé
   `tentacle_pip_docked_spot`) dans `windows_window.rs` (`retarget`, `follow_main`, `settle_after_resize`), à la
   place de `corner_placement` ; la zone = la zone cliente de la principale (`client_on_screen`).
3. **Porter la carte** : `view_input.rs` › `on_surface_down` — ancrée, un appui qui bouge enverrait
   `PipSignal::Carry` (comme `view_hand.rs` sous macOS, pointeur d'écran par `GetCursorPos`), au lieu de rien.
4. **Bords** : la garde `WM_SIZING` tient déjà ratio et bornes (`resize::pulled_box`) ; ancrée, garder la carte
   dans la zone cliente (`docked::resized`) — aujourd'hui elle peut grandir hors de l'app jusqu'à 45 %.

Jusque-là, sous Windows : ancrée = le coin bas-droit de l'app, immobile ; détachée = libre, au-dessus de tout.

| Geste | Attendu |
|---|---|
| Survoler un bord (8 DIP) ou un coin (28 DIP) | flèches de redimensionnement du système |
| Tirer un bord latéral | la largeur mène, la hauteur suit ; le bord d'en face ne bouge pas |
| Tirer le haut ou le bas | la hauteur mène |
| Tirer un coin | la plus grande des deux demandes mène : la fenêtre rejoint la main sur un axe, sans saut |
| Tirer très loin / vers l'intérieur | 60 % de la zone de travail (flottant), 45 % de la fenêtre (ancré) ; 256 × 144 |
| Appuyer sur un bord SANS bouger | rien — la fenêtre ne part pas en déplacement |
| Double clic sur un bord | rien (ni « revenir au lecteur », ni agrandissement) |
| Tirer l'image, PiP détaché | la fenêtre se déplace ; la largeur retenue ne change pas (un déplacement n'est pas un choix de taille) |
| Molette | 10 % par cran |
| Fermer, relancer, rouvrir un PiP | la taille choisie est reprise |
| Écran à 150 % | les bornes sont celles de l'écran en points (pas le double) |

## Linux

- **KDE Plasma (Wayland)** : éprouvé au banc. Depuis le 4 déc. 2026 le PiP est **ANCRÉ dans la
  fenêtre de l'application** par défaut (une carte qu'on porte où l'on veut, qui suit la fenêtre) ;
  le bouton d'ancrage de la carte le **détache** (la superposition `layer-shell` d'avant, dans un
  coin de l'écran, au-dessus des autres fenêtres) et l'épingle de nouveau. Rejouer : `player_bench`
  avec `TENTACLE_PLAYER_BENCH=pip` dans un KWin virtuel (`TENTACLE_PIP_MODE=floating` : la
  superposition ; `TENTACLE_PIP_WINDOW=maximized|fullscreen` : la fenêtre du banc ;
  `TENTACLE_PIP_FLIGHT_MS=3000` pour photographier l'envol — `spectacle` dans le KWin virtuel).

### Le PiP ancré dans la fenêtre (4 déc. 2026) — à regarder sur l'écran réel

Éprouvé au banc (KWin virtuel 3840 × 2160 à l'échelle 2, 60 Hz, animations du compositeur coupées),
jamais vu sur un écran réel. L'image est une sous-surface de la fenêtre de l'application, ses
commandes un popup (`xdg_popup`) par-dessus : deux surfaces FILLES, que le compositeur déplace avec
la fenêtre (`pip/linux_docked.rs`, `video/pip_docked.rs`).

| Geste | Attendu |
|---|---|
| Réduire, fenêtre FLOTTANTE (ni agrandie ni plein écran) | l'image rejoint le coin bas-droit DE LA FENÊTRE (plus celui de l'écran), d'où qu'elle soit posée ; elle part de sa vraie place dans le lecteur |
| Déplacer la fenêtre par sa barre de titre | la carte part avec elle, sans retard ni saut |
| Redimensionner la fenêtre, l'agrandir, F11 | la carte reste à sa place (dans son coin si elle y était), toujours DANS la fenêtre ; trop grande pour une petite fenêtre (45 % au plus), elle rétrécit, et retrouve sa largeur quand la fenêtre regrandit |
| Appuyer sur l'image et bouger | la carte suit la main, librement, et s'arrête à la marge de la fenêtre (elle n'en sort jamais, même en tirant très loin) ; l'image et son cadre restent ensemble |
| Lâcher, réduire de nouveau plus tard, relancer l'app | la carte reparaît à la place choisie (réglage de l'appareil `tentacle_pip_docked_spot`) |
| Survol, boutons, double clic, molette, bords tirés | comme avant : commandes au survol, double clic = revenir au lecteur, un cran = 10 %, les deux bords d'en face du coin le plus proche se tirent |
| Cliquer ailleurs dans l'app, y taper au clavier | rien n'est volé : la carte ne prend ni le clavier ni les clics hors d'elle ; Espace met en pause depuis l'app |
| Bouton d'ancrage (en haut à droite de la carte) | détache : la superposition dans un coin de l'écran, au-dessus des autres fenêtres ; de nouveau : retour dans la fenêtre. Sur place, sans animation |
| Un menu, une fenêtre modale de l'app sous la carte | la carte reste par-dessus (comme la fenêtre PiP ancrée de macOS et de Windows) |
| Réduire la fenêtre dans la barre des tâches, changer de bureau | la carte suit la fenêtre (cachée avec elle), le son continue |
| Animations de KDE allumées (« popups en fondu ») | le cadre et les boutons peuvent paraître en fondu ; l'IMAGE, elle, ne doit ni clignoter ni s'estomper (elle n'est pas dans le popup) |

### Le mouvement d'entrée et de retour (3 déc. 2026, soir) — à regarder sur l'écran réel

Éprouvé au banc (KWin virtuel 3840 × 2160 à l'échelle 2, 60 Hz), jamais vu sur un écran réel ni à
240 Hz. C'est l'IMAGE qui vole (`pip/flight.rs`) : ancrée, dans la fenêtre de l'application ;
flottante, vers la superposition, qui ne bouge pas.

| Geste | Attendu |
|---|---|
| Réduire (ancrée : fenêtre flottante, agrandie ou plein écran) | l'image part de sa place dans le lecteur et rejoint sa carte (280 ms), puis le cadre et les commandes paraissent autour ; la page d'avant est déjà revenue dessous, sans clignement |
| Réduire depuis le PLEIN ÉCRAN | la fenêtre quitte le plein écran (comme avant), l'image finit dans le coin de la fenêtre revenue |
| Détachée (flottante), fenêtre de l'app FLOTTANTE | la place de la fenêtre n'est pas connue (Wayland) : l'image se pose dans son coin d'écran en rétrécissant (× 1,4) |
| « Revenir au lecteur » | l'inverse (220 ms) : le cadre s'efface, l'image regagne le lecteur, qui la reprend sans clignement |
| Film plus large que la fenêtre (bandes noires, un 2,39:1) | les bandes volent avec l'image, puis disparaissent 40 à 80 ms après l'arrivée — à l'image du film qui suit le changement de taille de mpv (`video/pip_swap.rs`) ; l'image ne doit JAMAIS paraître écrasée ni étirée, ni à l'arrivée ni à la fin du retour — sinon le dire (au banc : une image de 16,7 ms au plus, dans une minorité de cas) |
| Un cran de molette | la taille glisse (120 ms) au lieu de sauter |
| Tirer un coin avec une souris rapide | la carte suit la main sans à-coup ni rebond |
| L'app pendant que le PiP est ouvert | aussi fluide qu'avant de réduire ; Espace met en pause depuis l'app |
| Redimensionner la fenêtre de l'app pendant une lecture | la vidéo ne dépasse jamais de son cadre, même une image |
| Mouvement réduit (réglage du système) | aucun envol : la carte paraît, l'image y est |
- **GNOME** : pas de `zwlr_layer_shell_v1` — pas de PiP du tout (`Player::supports_pip` dit non, réduire
  ne fait rien). Non testable sur le poste, inchangé par ce chantier.
- **X11** : pas de vidéo du bureau (Wayland seulement), donc pas de PiP.
