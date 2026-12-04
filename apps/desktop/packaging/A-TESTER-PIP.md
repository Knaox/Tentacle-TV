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
| macOS | GPUI ne pose le masque `Resizable` que sur une fenêtre à barre de titre ; la nôtre n'en a pas : AppKit n'offrait AUCUN bord | masque ajouté à l'adoption ; AppKit tient ratio et bornes |
| Windows | l'appui sur la bande de 6 DIP passait par GPUI, qui le remettait à la vue ; elle lançait le glisser de la fenêtre, dont `ReleaseCapture` annulait le redimensionnement : la fenêtre se DÉPLAÇAIT | l'appui sur un bord va droit au système ; la garde `WM_SIZING` applique la règle commune |

## macOS (non éprouvé)

Lancer une lecture, réduire (bouton PiP ou touche I).

| Geste | Attendu |
|---|---|
| Survoler un bord ou un coin de la fenêtre PiP | le curseur de redimensionnement du système paraît |
| Tirer le coin haut-gauche (PiP ancré, en bas à droite de l'app) | la fenêtre grandit vers le haut et la gauche, le coin bas-droit ne bouge pas, l'image garde son ratio, pas de bande noire durable |
| Tirer très loin | s'arrête à 45 % de la fenêtre de l'app (ancré) ; à 60 % de l'écran une fois détaché |
| Tirer vers l'intérieur | s'arrête à 256 × 144 (les boutons tiennent encore) |
| Lâcher | la fenêtre se cale au ratio exact (un ajustement de quelques points au plus) ; ancrée, elle regagne son coin de l'app |
| Molette sur le PiP | 10 % par cran (pavé tactile : continu) |
| Tirer l'IMAGE (pas un bord), PiP détaché | la fenêtre se déplace, comme avant |
| Double clic en haut de la fenêtre | « revenir au lecteur » — PAS un zoom de fenêtre (le masque `Resizable` est nouveau) |
| Fermer le PiP, relancer l'app, rouvrir un PiP | il s'ouvre à la taille choisie |
| « Revenir au lecteur » après un redimensionnement | l'animation de retour va jusqu'à l'image du lecteur (plus grande que la borne : la borne ne doit pas la retenir) |
| Épingler / détacher après un redimensionnement | la taille passe dans les bornes du nouveau mode, sans saut de place |

À surveiller dans le journal : « RefCell already borrowed » (défaut E-1) — le masque est posé par la
file de la fenêtre, hors de toute mise à jour de GPUI ; s'il apparaît au premier PiP, le dire.

## Windows (non éprouvé, non compilé ici)

| Geste | Attendu |
|---|---|
| Survoler un bord (6 DIP) ou un coin | flèches de redimensionnement du système |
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
