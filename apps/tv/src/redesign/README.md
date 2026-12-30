# La refonte de l'UI TV — mode d'emploi des vues

Des VUES, rien que des vues : des props en entrée, des callbacks en sortie.
L'app les branche dans `src/redesignWiring/` ; le banc (`apps/tv/harness/ui-bench`)
les monte sur un instantané réel du compte de test Knaoxtest.

## Interdits (le lint les refuse)

`@tentacle-tv/api-client`, `@react-navigation/*`, `react-native-video`, le
stockage, et toute logique de focus : `TVFocusGuideView`, `nextFocus*`,
`hasTVPreferredFocus`, `autoFocus`, `trapFocus*`, `destinations`,
`useTVEventHandler`, `BackHandler`. Aucun import relatif ne sort de
`redesign/` (seule exception : `brand/BrandMark.tsx`, qui trace le logo de
`brand/`). Pas de `UserData` lu dans une vue : l'intégration résout.

## La direction : « Mue TV » (30/12/2026)

La référence est l'artefact de Damien (`.claude/mue-tv/`, hors dépôt) :
1920 × 1080, donc 1 px = 1 point ; ses cotes, tailles et couleurs sont exactes.

- **Trois règles.** BLANC = le focus. Le DÉGRADÉ violet → rose = lire et
  mesurer. La COULEUR DU FILM = le décor. Rien d'autre n'est blanc plein, rien
  d'autre ne porte le dégradé.
- **La peau** (`skin/`) : cinq nombres donnent toutes les couleurs. Une page
  consacrée à un titre porte la sienne (`skinOfArtwork`, tirée du BlurHash), la
  barre et les volets restent au THÈME du profil, le lecteur au graphite, les
  pannes au thème à demi-voix. Les clartés sont fixes : le contraste tient quels
  que soient le film et le thème (`packages/theme/src/tvSkin`, testé).
- **Le thème change sans relance** : `BRAND_SKIN` et `NEUTRAL_SKIN` sont des
  repères que `SkinProvider` et `useSkinColors` résolvent d'après le profil
  (`lib/themeSetting.ts`) et « Quand un film est à l'écran » (`wornSkin`). Donc
  aucune couleur de peau dans une feuille de style écrite une fois, ni
  `skinColors()` dans une vue : les jetons n'en portent plus, et `skin/skin` ne
  l'exporte pas. Une étiquette posée sur la page d'un film, mais qui parle au nom
  de l'app, prend `useSkinColors(BRAND_SKIN)`.
- **Le focus** : un cadre blanc à 5 points autour d'une image (`FocusFrame`) ;
  un aplat blanc et un texte sombre pour un bouton, une pastille, une ligne ; la
  pilule de lecture garde son dégradé et prend le cadre. Le blanc et son texte
  se posent d'un coup ; seule l'échelle s'anime.
- **L'échelle** : 1,03 à 1,07 sur Apple TV, et l'image visée se penche dans le sens
  du geste (`motion/tilt`) ; RIEN ne grossit sur Android TV (`focusScale()`). Les voisines ne pâlissent plus.
- **Aucune ombre, aucun halo.** Les surfaces se distinguent par leur clarté
  (`bg`, `bg1`, `bg2`). Un seul voile sur l'image de fond (`SceneArt`).
- **Deux polices** : Figtree pour ce qui se lit, Bricolage condensée pour les
  titres. La famille est la graisse : jamais de `fontWeight` à côté. Le dessin des
  titres suit leur corps (axe optique) : `display` dès 70, `displayMid` de 38 à 70,
  `displayHeading` pour un titre de rangée (42), `displayText` en dessous.
- **Très grand** : rien sous 20 points, texte courant 28, titre de rangée 42, de
  page 116, d'une scène jusqu'à 200.
- **Aucun logo dans l'interface** (choix du 2026-10-02) : la mascotte vit dans
  les illustrations (`BrandMark`) — démarrage, jumelage, vides et pannes.
- **Plein cadre** : l'image va bord à bord ; texte et focalisables dans la marge
  de sécurité (`TV_STAGE.safe`), le contenu à `TV_STAGE.contentLeft` (168).
- **N'animer que `transform` et `opacity`.** Aucune boucle infinie. Jamais une vue
  qui rogne en ARRONDI et dont la taille change d'image en image : une
  transformation, sur une vue de taille fixe. Tout se joue
  sur le fil d'interface ; animations réduites, tout est instantané.

## Les briques (à composer, pas à recopier)

| Brique | Rôle |
|---|---|
| `skin/skin` · `SkinProvider` · `artworkSkin` | La peau : `useSkin()` (sans fournisseur : le thème), `useSkinColors(skin)` pour une autre que celle de la page, `skinOfArtwork(blurHash)`, `skinOfPalette(palette)` ; `BRAND_SKIN`, `NEUTRAL_SKIN`, `GRAPHITE_SKIN` ; `alpha()`, `FOCUS_WHITE`, `FOCUS_INK`, `DANGER_INK` |
| `theme/tokens.ts` | `colors` (ce qui ne suit AUCUN thème : le focus, le texte sur une image, les états), `fonts`, `text` (`d0` à `d3`, `body`, `meta`, `small`, `button`, SANS couleur : la dire à chaque usage), `stage` |
| `text/DisplayTitle` | UN titre en condensée, sur une ou plusieurs lignes : le plus grand corps qui tient, sans couper un mot (`steady` : il garde son corps, et prend une ligne de plus). `text.d1`… ne servent que sur une ligne (iOS coupe les accents d'un interligne serré). `fitTitle(titre, max, largeur)` rend la taille seule |
| `list/ListRow` | LA ligne, à la cote de l'artefact (84 points, 100,8 avec une précision) : réglages, listes, choix, profils, saisons (`icon` ou `leading`, `note`, `value`, `checked`, `chevron`, `danger`) |
| `panel/SidePanel` | LE volet, à droite : tout ce qui se pose par-dessus une page. Il dessine (voile, verre, glissement, la page qui recule) et ne rogne rien ; `Modal`, focus piégé et Retour restent à qui le monte. Un `ScrollView` posé directement dedans : ses lignes arrivent l'une après l'autre |
| `scene/SceneArt` | L'image de fond d'une page et son seul voile (`uri`, sinon `posterUri` calée à droite) |
| `state/StatePage` · `StateMascot` | Un vide, une panne, un formulaire du jumelage : le texte à gauche, la mascotte à droite, en pied (`crying`). Son dessin, déjà rogné à l'écran, vient de `brand/screen_mascot.py` |
| `screens/profiles/DuoStage` · `PortraitFrame` | Une page à deux moitiés : le texte à gauche (ses morceaux montent un à un), un portrait plein cadre à droite, qui suit le focus (`layerKey`) |
| `screens/shared/typeset` | `raised()` : React Native arrondit l'interligne au-dessus, et pose le texte un point trop bas ; il remonte, sans changer la hauteur de la ligne |
| `focus/FocusFrame` | Le cadre blanc autour d'une image (`radius`, et `focused` ou `progress`) ; il paraît et part d'un coup |
| `controls/ProgressBar` · `CheckMark` · `KeyHint` | Le pourcentage lu · la coche d'une ligne · « [Maintenir OK] plus d'options » |
| `render/focusScale` | L'agrandissement du focus : `focusScale(1.07)` rend 1 sur Android TV |
| `focus/FocusTarget` | Le seul Pressable : `focusKey`, `onPress`, `onLongPress`, `onFocusChange`, enfant `(focused) => …` |
| `focus/FocusGroup` | Un groupe nommé (`focusKey`) : une View tant que l'intégration ne lui donne pas de conteneur (`focusBinding`) |
| `focus/useFocusProgress` | 0 → 1 au focus (Reanimated), pour les styles animés — le mouvement du focus par défaut, un préréglage ou une durée sinon |
| `motion/PageBody` | LE CORPS d'une page, sans sa barre : la barre le pousse (`pushed`), un volet le fait reculer. `NavRail` se pose après lui |
| `motion/ArrivalPage` · `ArrivalArt` · `useRiseDelay` | La racine d'une page qu'on OUVRE : l'image de la carte s'y envole, et y retourne (`FocusTarget`, prop `flight` ; retour natif : `TentaclePageFlight.m`). `veil` : le voile de l'image, qui vole avec elle |
| `motion/rise` | `RiseGroup`, `Rise` : les morceaux d'un contenu montent l'un après l'autre, sur une seule horloge |
| `motion/tilt` | `TILT_MARK` : l'image se penche quand le focus y arrive (Apple TV, natif) ; `TILT_ALONG_MARK` : ce qui se penche avec elle, à côté de la cible (le cadre d'une carte qui s'ouvre) |
| `focus/FocusAnchor` | Ce qui tient le focus quand une page n'a encore rien à viser (`status:anchor`). Sans aucune cible, le Retour d'Apple TV FERME l'app. Une page à barre le reçoit de son cadre (`PageHold`, dans `RedesignScreen`), une page sans barre de `StatusPanel` ; seul un fond seul sans barre le pose lui-même |
| `motion/motion` | `MOTION_ENABLED` (profil de rendu, `render/renderProfile`), `EASE`, `motionTo(cible, préréglage)` : `focus`, `recede`, `reveal`, `veil`, `panel`, `unfold`, `press`, `ambient`, `hero`, `page`, `settle`, `imageIn`, `chrome` |
| `motion/useMotion` | `useMotion(on, préréglage)` : 0 → 1 lancé dans la tâche du rendu ; `usePresence(shown, préréglage)` : monté le temps de sa sortie |
| `motion/useCrossfade` | Fondu enchaîné sur deux calques (`dissolve` : images opaques ; `blend` : lumières), les changements en rafale regroupés |
| `motion/useSwap` | L'échange d'un contenu unique (sortie, changement invisible, entrée) : le texte du héros |
| `motion/useRowRecede` | `useRowFocus` (l'index focalisé d'une rangée, en valeur partagée) et `useRecede(place)` : les voisines reculent sans qu'aucune carte se redessine |
| `motion/pressProgress` | L'appui (OK enfoncé) tenu par `FocusTarget` : `usePressProgress()`, `pressScale()` |
| `motion/stillness` | `useStill()` : la page est posée sous l'ouverture du démarrage ; rien n'y bouge et ce qui ne se voit pas attend (`motion/useRowsUnderOpening` : ses rangées) |
| `motion/Reveal` | Ce qui paraît après un temps d'arrêt du focus (`delayMs`), en fondu, et s'en va en fondu plus bref |
| `rows/rowStage` | Le montage ÉCHELONNÉ des rangées d'une page (`RowStageProvider`, `useStagedRow` ; tv-core `render/rowStaging`) là où le profil le demande (`stagedRows`, Android TV) : l'écran d'abord, puis une part par image à l'heure ; la rangée qui a le focus passe devant |
| `motion/useStagedMount` | Ce qui ne se voit pas encore, monté APRÈS l'entrée de la page, un rang par image (sections de la fiche : `SectionStage`) |
| `render/renderProfile` | `RENDER` : le profil de rendu de l'appareil (tv-core `render/`), choisi par suffixe (`.ios.ts` Apple TV, `.ts` Android TV) — mouvement, verre natif, montage ; le SEUL aiguillage de plateforme du rendu |
| `render/DropShadow` · `background/ArtworkHalo` | Ne rendent plus rien (aucune ombre, aucun halo) : à retirer de la vue qui les appelle encore |
| `glass/GlassSurface` | La surface posée par-dessus une page : verre natif voilé de la peau (tvOS 26, Liquid Glass demandé), panneau opaque ailleurs ; `clear` : le simple remplissage d'un bouton |
| `glass/glassBacking` | Le fond sous un verre qui flotte : `useNativeGlassBacking(tone)` remplace, sous le verre natif seulement, le fond qu'une vue dessine (strong : aucun, regular 0,1, clear 0,55) |
| `background/AmbientBackdrop` | Le fond d'une page : UN aplat, à la peau de l'œuvre (`palette`), en fondu quand elle change |
| `background/SoftGradient` | Un dégradé linéaire dessiné au huitième puis agrandi par le GPU (`width`, `height` connus) — jamais un `LinearGradient` plein cadre ou de la taille d'une carte : il se peint sur le processeur |
| `controls/PillButton` | La pilule : `brand` (lecture, dégradé), `primary` et `glass` (le même remplissage ; blanche au focus), `progress` pour « Reprendre » |
| `controls/RoundButton` | Le rond (Ma liste, favori, vu, note, nouveau code) : son signe seul, son nom pour VoiceOver ; plein à la couleur vive quand `active` |
| `controls/Chip` | Pastille (filtres, genres, choix), `selected`, `detail`, `trailingIcon` |
| `cards/MediaCard` | Carte `landscape` (16:9) ou `poster` (2:3), marqueurs du modèle partagé ; aucune action sur la carte : l'appui maintenu ouvre le volet |
| `cards/CardFocusFooter` | Sous la légende d'une carte focalisée, en absolu : la raison d'une reco (`CardFocusNote`) puis « Maintenir OK : plus d'options » (`CardHoldHint`) — sur toute carte qui s'ouvre par l'appui maintenu, un temps après le focus |
| `cards/ToggleGlyph` | Le glyphe d'un état (Ma liste, favori, vu), plein ou au trait : pastille des cartes |
| `rating/RatingStars` | Une note en cinq étoiles pleines, la demie à moitié effacée, à la couleur vive (tv-core `rulerStar`) — affichage seul |
| `screens/sheet/RatingRuler` | L'échelle HORIZONTALE de la note (GAUCHE / DROITE, 1 à 10, la valeur visée au centre, « Retirer la note » toujours au bout) : la seule saisie de note — sous les étoiles (`RatingPanel`) |
| `screens/sheet/SheetGestures` | Les gestes de « Maintenir OK », en LIGNES (`ListRow`), dans l'ordre du modèle partagé |
| `screens/search/ResultPoster` | L'affiche nue de 186 × 279 (`.pc`) : l'image et le cadre blanc, rien d'autre ; grise hors de la bibliothèque |
| `cards/CardFrame` | Le cadre et son focus, pour une carte sur mesure ; `glow` (`cardGlowOf`) : au focus, la lumière de l'œuvre autour de la carte au lieu d'une ombre noire — `MediaCard` la pose (`glowTone` : `art`, ou `neutral` pour une carte qui doit rester grise) |
| `rows/MediaRow` | Titre + cartes horizontales, les voisines reculent |
| `hero/heroTypes`, `MetaLine`, `TitleArt` | Le modèle du héros, la ligne de métadonnées, le logo-titre |
| `previewZone/` | La zone d'aperçu en haut des pages (fond, vidéo, texte), les boutons du héros dedans |
| `nav/NavRail` | La barre, repliée ou ouverte ; sur toutes les pages, fiches comprises. `still` : son dessin, où rien ne se vise |
| `brand/PlayGradient` · `BrandGradient` · `BrandPill` | Le dégradé de la lecture (suit la peau) · celui qui mesure (fixe) · la matière de la pilule de lecture |
| `brand/BrandMark` | La mascotte des ILLUSTRATIONS, toujours en couleurs (`brand/logo-color.svg`), `crying` pour une panne — jamais un logo d'interface |
| `screens/shared/StatusPanel` | Chargement, erreur, vide d'un écran entier (sur `StatePage`). Sans bouton, il tient lui-même le focus (`FocusAnchor`) |
| `screens/overlays/OpeningView` | L'ouverture de l'app (Apple TV) : la mascotte arrive, le nom paraît, tout s'efface sur la première page |
| `screens/overlays/NoteStack` · `NoteCard` · `NoticeToast` · `BlockingPage` | Les avis en haut à droite, l'un sous l'autre (messages, jumelage expiré), sans focus · le mot bref au pied de l'écran · la page qui couvre tout tant que la panne dure |
| `screens/overlays/NoteCard` · `BlockingPage` | L'avis en haut à droite, sans focus · la page qui couvre tout tant que la panne dure |
| `icons/Icon` | Les pictogrammes Phosphor (`filled` : l'état posé), sous les noms de l'app ; en ajouter un : `scripts/generate-icons.mjs` |

## Une vue finie

Ses scènes au banc dans tous ses états, une planche 1920 × 1080
(`pnpm --filter @tentacle-tv/tv bench:ui planche <préfixe> --focus`), son
contrat de props commenté avec les hooks qui l'alimenteront, sa tâche de
branchement, son commit.
