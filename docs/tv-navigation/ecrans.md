# Écrans — la navigation propre à chaque écran (Apple TV, chemin refondu)

Relevé de la tâche T7 du lot « Extraction de la navigation Apple TV »
(2026-10-03), fait sur le SHA de référence **84f3cedd0** (le main d'origine,
avant toute extraction). Il dit, écran par écran, ce que la télécommande y
fait AUJOURD'HUI : l'entrée du focus, les voisins particuliers, les gestes, le
clavier système, les bords, le Retour propre à l'écran. C'est le cahier des
charges de l'extraction : après elle, chaque règle ci-dessous reste vraie, à
l'identique — les scénarios dorés (`apps/tv/harness/nav-golden/scenarios/ecrans/`)
citent ses identifiants (`FI-3`, `RE-7`…).

Ce qui n'est PAS ici, parce qu'une autre tâche le porte (arbitrages du
coordinateur, `.claude/nav-lot/STATUS.md`) :

| Couche | Tâche | Ce que les écrans en reçoivent |
|---|---|---|
| Intentions, traduction tvOS, entrée native | T1 | le vocabulaire des gestes |
| Règle des sections, primitive d'entrée de section, guides d'entrée, verrous, `useEntryFocus` | T3 | HAUT / BAS d'une section à l'autre, l'arrivée et le retour sur un écran |
| Pile du Retour (`resolveBack`, `useBackLayer(s)`), rail, croix Retour (`useBackFocus`), suite de fiches (`detailMove`), accessoire et fenêtre des demandes | T4 | Menu, la croix, le rail et ses raccourcis |
| Lecteur | T5 | — |
| Grand panneau, cartes, appui maintenu → quel panneau (`panels/cardHold`), double appui, feuille des saisons, panneau d'un titre absent, `useChoiceEntry` (la règle), surimpressions | T6 | l'appui maintenu sur une carte, l'entrée d'une liste en Modal, la confirmation à double appui |

Vocabulaire : une **clé** (`detail:primary`, `grid:0`…) nomme une cible du
magasin de focus de l'écran ; **réclamer** = `focus.claim(clé)` (le focus y
va, dès que la cible est montée) ; un **groupe** (`FocusGroup`) peut recevoir
un guide (mémoire, entrée, destination) ; une **section** (`FocusSection`)
suit la règle de voisinage de T3.

---

## 0. Une page a toujours une cible

Sans rien de focalisable, un téléviseur n'a plus de focus : les flèches ne mènent
nulle part, et sur Apple TV Menu n'arrive plus à l'écran — UIKit QUITTE l'app, même
sur une page poussée (relevé sur un serveur lent, « Gérer les profils », 2026-12-30).

- **SC-1** Une page qui n'a rien à viser porte une ANCRE invisible (`FocusAnchor`,
  `status:anchor`). `StatusPanel` la pose de lui-même dès qu'il n'a aucun bouton ;
  une page qui attend sans panneau la pose elle-même.
- **SC-2** L'ancre ne demande rien : ni préférence, ni réclamation. La barre ouverte
  et un volet gardent leur focus. C'est l'ENTRÉE de l'écran qui la vise
  (`homeEntryKey`, `forYouEntryKey`, `profilesEntryKey`, `manageEntryKey`,
  `parentalEntryKey` la rendent au lieu de `null`).
- **SC-3** Elle n'est pas du contenu (`holdsArrival`) : l'arrivée reste ouverte, et la
  première vraie cible se réclame.
- **SC-4** Une page AVEC la barre reçoit son ancre de son cadre : `RedesignScreen` la
  pose (`PageHold`) dès que l'écran n'a pas d'entrée (`entryKey` à `null`,
  `entryOrAnchor`) — la fiche, une personne, Ma liste, Favoris, « Mes demandes »,
  « Pour vous », la silhouette d'un écran qui se monte. Aucune page n'a à y penser.
  La barre repliée ne compte PAS : tvOS n'y pose aucun focus tant qu'on n'a pas pressé
  une flèche, et Retour, en premier geste, y fermait l'app.
- **SC-5** L'ancre du cadre passe la main sans détour : elle reste montée tant qu'elle
  porte le focus (`keepsAnchor`), l'entrée se réclame dès que le contenu arrive
  (`anchorHandsOver`), et elle part une fois le focus pris. Si on a ouvert la barre
  entre-temps, le focus y reste.
- La migration de la base (`MigrationRedesign`) est la seule page sans cible, par choix :
  Menu y quitte l'app, il n'y a rien où reculer.

Preuve au banc, focus natif (`--focus=none`) : scènes `focus/sans-cible` et
`focus/pages-a-barre` (chaque page poussée dans une pile native, puis son contenu).

---

## 1. La fiche (`MediaDetail`)

**Fichiers** — câblage `apps/tv/src/redesignWiring/detail/`
(`MediaDetailRedesign`, `useDetailActions`, `useOpenDetail`, modèles) ; vue
`apps/tv/src/redesign/screens/detail/` (`DetailView`, `DetailActions`,
`DetailHeader`, `SeasonTabs`, `EpisodeRail`, `DetailSections`, `Credits`,
`ExtrasRow`, `DetailCardRow`). Une page poussée AVEC la barre depuis « Mue TV »
(30/12) : `useRedesignScreen({ railKey: DETAIL_RAIL_KEY })`, aucune entrée
allumée ; plus de croix. Une collection (BoxSet) n'est pas une fiche : FI-14.

### Entrée et états

- **FI-1** L'entrée (`entryKeyOf`, `MediaDetailRedesign.tsx`) :

  | État | Entrée |
  |---|---|
  | erreur de la fiche | `status:primary` (« Réessayer ») |
  | chargement (`header` ou `actions` absents) | l'ancre du cadre (`status:anchor`, SC-4) |
  | une pilule de lecture | `detail:primary` |
  | sinon une bande-annonce | `detail:trailer` |
  | sinon | `detail:list` (Ma liste) |

  La pilule existe pour un film, un épisode, une série non terminée
  (« Reprendre à 3:18 », « Reprendre l'épisode 3 », « Lecture » tant que l'état
  se résout) ; jamais pour une série terminée (`playLabelOf`).
- **FI-2** L'arrivée et le retour sont ceux de tout écran à barre
  (`useRedesignScreen`, T3) : la préférence de l'entrée pendant l'arrivée ; au
  RETOUR sur la fiche (lecteur, bande-annonce, autre fiche dépilés), la dernière
  clé de contenu encore montée, sinon l'entrée.
- **FI-3** La barre : GAUCHE depuis le bord gauche du contenu y mène (`Accueil`,
  faute d'entrée active), DROITE en revient ; Retour RECULE, barre ouverte ou
  non (`isPushedPage`). HAUT depuis l'en-tête : rien.
- **FI-4** La pilule de lecture qui DISPARAÎT (série qui se révèle terminée,
  apprise après l'arrivée) : si la dernière clé focalisée était
  `detail:primary`, la fiche réclame la nouvelle entrée (`detail:trailer` ou
  `detail:list`).

### Sections et voisins particuliers

Ordre vertical : `detail:header` (l'en-tête, révélé page tout en haut, mode
`start`), puis, présentes ou non, `detail:seasons`, `detail:episodes`,
`detail:extras`, `detail:saga`, `detail:similar` — chaque bloc ancré à
`DETAIL_ANCHOR_TOP` (92, mode `anchor`). Le GÉNÉRIQUE est du texte : il ne prend
jamais le focus et n'a pas de section. Il s'écrit en tête du premier bloc qui le
suit (`detailPlan`) : BAS depuis l'en-tête va à cette rangée, et la page s'ancre
sur le générique, qu'on lit en passant. Rien ne le suit : la scène se tasse, il
se lit sans descendre. HAUT / BAS : la règle commune (T3), plus deux entrées
propres à la fiche — la règle pure de T7, appliquée par la primitive d'entrée de
section de T3 :

- **FI-5** `detail:seasons` entre TOUJOURS par l'onglet de la saison AFFICHÉE :
  `season:<index de selectedSeasonId>` (aucune entrée si la saison affichée
  n'est pas dans la bande). Le focus d'un onglet ne change pas la saison (il
  précharge ses épisodes, `onFocusSeason`) ; seul OK la choisit.
- **FI-6** `detail:episodes` entre par l'épisode À REPRENDRE —
  `episode:<anchorIndex ?? 0>` (aucune entrée sans épisode) — à sa PREMIÈRE
  entrée de la visite : armée à l'arrivée, DÉSARMÉE au premier focus d'une clé
  `episode:*`, RÉARMÉE à chaque changement de `selectedSeasonId` ; ensuite la
  règle commune (au plus proche).
- **FI-7** Les rangées retiennent le focus à leur bout DROIT
  (`trapFocusRight`) ; le gauche mène à la barre (FI-3). Les rangées d'affiches
  sont celles de l'Accueil : la carte focalisée s'ouvre au bord gauche.
  Une vignette ou une pastille passée sous la barre repliée s'efface
  (`PassingCell`, opacité 0,02 : GAUCHE la trouve toujours) ; la bande des
  saisons garde, comme les autres rangées, la cible au retrait (`rowReveal`).
- **FI-8** `anchorIndex` (`useDetailEpisodes`) : l'épisode ouvert (fiche d'un
  épisode), sinon celui de l'état de visionnage d'une série non terminée,
  sinon 0. La saison affichée d'une série : celle de l'épisode à
  reprendre, ATTENDUE (pas de saison provisoire), ou celle de la route
  (`seasonId`, carte regroupée des « Derniers ajouts »). La bande se cale UNE
  fois, à l'arrivée, sur la saison affichée (`SeasonTabs.place`) ; la rangée
  des épisodes s'ouvre calée sur l'ancre (`initialScrollIndex`).
- **FI-9** Les saisons manquantes (`season:<nombre de saisons + i>`, garde
  ouverte, `useSeriesGapTabs`) prolongent la bande : DROITE depuis la dernière
  saison y mène. Sur la fiche d'un ÉPISODE, pas de bande : le nom de sa saison.

### Gestes

- **FI-10** OK et appui maintenu, par cible :

  | Cible | OK | Appui maintenu |
  |---|---|---|
  | `detail:primary` | lecture : l'item ; une série → l'épisode résolu (série terminée : rien ; état encore inconnu : résolu au geste, `useResolvePlayTarget`) — route `Player` | — |
  | `detail:trailer` | bande-annonce locale → `Player` ; YouTube → `Trailer` (`url`, `name`, `itemId`) | — |
  | `detail:list`, `detail:favorite`, `detail:watched` | bascules (`useCardToggles`) | — |
  | `detail:rate` | le grand panneau réduit à la note (T6, `ActionSheetRedesign mode="rate"`) | — |
  | `detail:series` (pastille d'un épisode) | la fiche de la série (`openTitle`) | — |
  | `season:<i>` | choisit la saison | — |
  | `season:<n+i>` (manquante) | VI-2 | — |
  | `episode:<i>` | lecture de l'épisode (`Player`) | panneau de la vignette (T6) |
  | `extra:<i>` | locale → `Player` ; YouTube → `Trailer` | — |
  | `saga:<i>` | le film ouvert : rien (`stay`) ; volet de la bibliothèque → sa fiche ; volet ABSENT → VI-1 (garde ouverte), sinon l'avis « pas dans votre bibliothèque » | absent, garde ouverte : panneau du titre absent (T6) ; sinon le panneau d'affiche (T6) |
  | `similar:<i>` | la fiche | le panneau d'affiche (T6) |
  | `status:primary` | `refetch` | — |

  Quel panneau ouvre l'appui maintenu : la règle de T6 (`panels/cardHold`) ;
  cette colonne sert à vérifier qu'elle couvre la fiche à l'identique.
- **FI-11** Toute fiche ou personne ouverte d'ICI passe par la suite de fiches
  (`useOpenDetail` → `detailMove`, T4) : même page → `stay` ; la page juste
  dessous → `back` ; une saison ou un épisode de la série courante → `push` ;
  sinon → `replace` (une fiche ouverte depuis une fiche la REMPLACE).
- **FI-12** Raccourcis : AUCUN au SHA de référence — ni Lecture/Pause, ni
  appui maintenu sur les boutons de l'en-tête. (Le seul raccourci
  Lecture/Pause hors lecteur est celui de la feuille des saisons, T6.)

### Retour

- **FI-13** Page poussée : la portée recule (`BackScope`, T4) — aucune couche
  propre à la fiche. Une feuille ouverte (panneau, saisons, note) a sa couche
  « menu » (T6) ; refermée, le focus revient à ce qui l'avait ouverte
  (restauration de tvOS après une Modal).
- **FI-14** Une COLLECTION (`CollectionWallRedesign`) : le mur d'un genre, mêmes
  clés (`pill:here`, `pill:sort`, `grid:<i>`), même entrée (`genreEntryKey`) ;
  OK sur `pill:here` ouvre le panneau de la collection elle-même.

Effets du focus qui ne sont pas de la navigation (restent à l'écran) : le
préchargement des épisodes au focus d'un onglet ; la qualité d'une vignette
d'épisode au focus tenu (T6).

---

## 2. La recherche (`Search`)

**Fichiers** — câblage `redesignWiring/search/` (`SearchRedesign`,
`useSystemKeyboard`, `HiddenSearchInput`, `useSearchInput`,
`useSearchResults`, `searchModels`) ; vue `redesign/screens/search/` ;
partagés avec Android TV, NON modifiés : `components/search/useSearchSubmit.ts`,
`components/search/searchBarReturn.ts` ; tv-core `search/`
(`searchSubmitAnswer`, `SEARCH_SUBMIT_WAIT_MS` — importés aussi par webOS —,
`searchPageSections`, l'ordre de la colonne de droite ; webOS garde ses rangées,
`tvSearchSections` et `tvSearchNotice`).

### Entrée et colonnes

- **RE-1** Écran du rail : `useRedesignScreen({ railKey: "Search", entryKey:
  "key:A" })` — l'arrivée va sur la PREMIÈRE TOUCHE du clavier à l'écran, pas
  sur le champ.
- **RE-2** Deux colonnes, chacune un groupe qui MÉMORISE (`AutoFocusGuide`,
  liés au premier rendu) : `search:input` (le champ `search:field`, le clavier
  `key:A`…`key:0`, `key:space`, `key:delete`, `key:clear`) et
  `search:results`. Aller aux résultats mène au premier
  élément à la première visite, puis au dernier visité ; revenir rend la
  dernière touche.
- **RE-3** Résultats, de haut en bas (tv-core `search/searchPage`, 30/12/2026) :
  deux grandes lignes, `top` (toujours un titre) et `person`, puis les rangées
  `titles` (films et séries), `absent`, `collections`, `people` (les autres
  personnes), `episodes`, `facets`. Une section chacune (`section:<clé>`, mode
  `nearest`) ; clés `<rangée>:<i>`. Au repos : `section:recent` (`recent:<i>`)
  et `section:genre` (`genre:<i>`, huit au plus). Sans résultat : une phrase,
  rien à focaliser.
- **RE-3 bis** BAS depuis `top` ou `person` (deux lignes larges comme la
  colonne) : la rangée suivante entre par son DÉBUT — la carte où on
  l'a laissée si la rangée n'a pas changé depuis (les rangées de la recherche
  ne reviennent jamais au début d'elles-mêmes : c'est celle qui se voit),
  sinon `<rangée>:0`. La règle commune visait le centre de la ligne, donc
  une carte du milieu. Une entrée déclarée (`tvEntry`) posée SEULEMENT tant
  que la ligne a le focus (tv-core `search/searchTopExit`, `useSearchTopExit`) :
  HAUT depuis une rangée plus basse reste au plus proche ; HAUT depuis la
  rangée sous la ligne rend la ligne. De `top` à `person` : la règle commune.

### Le clavier système et la dictée

- **RE-4** `search:field` est un BOUTON : OK focalise le vrai champ, hors
  écran (`HiddenSearchInput`, jamais candidat du moteur de focus), ce qui
  monte le clavier plein écran de tvOS et sa dictée (maintenir le micro de la
  Siri Remote). Aucun micro pour l'app, jamais de bouton micro sur tvOS. Ce
  qui est tapé, dicté ou validé revient à la saisie, débattue 150 ms.
- **RE-4 bis** Le micro, sans passer par le champ (31/12/2026). Sur tvOS, un
  appui BREF ouvre la dictée du système par-dessus N'IMPORTE quel écran de
  l'app, qu'on tient ensuite pour parler ; la phrase revient par
  `SearchTentacleIntent` (`ShowInAppSearchResultsIntent`, tvOS 17.2). TENIR le
  micro hors du clavier système appelle Siri : tvOS ne le remet à aucune app.
  Sur Android TV, la touche `key:mic` du clavier à l'écran (l'app écoute), et
  la touche de recherche d'une télécommande qui en a une. Où mène la phrase :
  `voiceQueryStep` (tv-core) — la recherche affichée la prend, un écran où l'on
  regarde l'ouvre, une porte (« Qui regarde ? », code PIN, jumelage, première
  configuration) la fait attendre 60 s au plus. Elle vaut validation : RE-5 bis.
- **RE-5** « Rechercher » (validation) : `searchSubmitAnswer` (tv-core) sur
  `typed`, `debounced`, `current`, `fetching`, `failed`, `sections` →
  `results` / `none` / `pending`. Quand le clavier est PARTI (la barre a repris
  le focus, ou filet de 800 ms après sa fermeture) : `results` → le focus au
  PREMIER résultat — `top`, sinon `<1re rangée>:0` (la rangée « À demander »
  comprise quand elle est seule) ; `pending` → la réponse qui arrive dans les
  3 s (`SEARCH_SUBMIT_WAIT_MS`) y mène encore, tant qu'aucune touche n'a été
  pressée depuis ; `none` ou trop tard → le focus reste où tvOS le rend (la
  barre).
- **RE-5 bis** Une recherche récente CHOISIE vaut validation (événement `pick`,
  sans clavier à attendre) : la requête s'écrit et le focus va au premier
  résultat dès qu'il est là, aux mêmes conditions. Le OK qui l'a choisie, lu
  aussi à la télécommande dans les 250 ms, ne compte pas pour une touche.
- **RE-6** Menu ferme le clavier SANS valider : le focus à la première touche
  `key:A` — sauf si une validation date de moins d'1 s (la fermeture en est
  la suite).

### Retours à la recherche

- **RE-7** Depuis une étagère (Parcourir, ouverte par un résultat personne,
  genre, studio, ou un genre du repos) : `markBrowsing` arme le retour ; à
  chaque `transitionEnd` d'arrivée (non `closing`) pendant 1,5 s, la barre
  `search:field` est réclamée — deux fois, la seconde 400 ms plus tard (tvOS
  rend d'abord sa dernière cible quand le focus est dans le rail).
- **RE-8** « Rechercher » choisi dans le rail : depuis la recherche, la barre
  (les mêmes deux réclamations, `registerSearchBar`) ; depuis Parcourir,
  recule (`returnToSearchBar`, appelé par `useRailActions`, T4).
- **RE-9** Lecteur, fiche dépilés : la dernière clé de contenu
  (`useEntryFocus`, T3).

### Gestes

- **RE-10** OK et appui maintenu, par cible :

  | Cible | OK | Appui maintenu |
  |---|---|---|
  | `key:*` | la lettre, l'espace, effacer, vider | — |
  | `recent:<i>` | remplace la saisie, puis le premier résultat (RE-5 bis) | — |
  | `genre:<i>` (repos) | Parcourir le genre, SANS mémoriser | — |
  | `top` | sa fiche, mémorise | le volet du titre |
  | `person`, `people:<i>`, `facets:<i>` | Parcourir, mémorise | — |
  | `episodes:<i>` | LECTURE (`Player`), mémorise | panneau de la vignette (T6) |
  | `titles` / `collections:<i>` | la fiche (EMPILÉE), mémorise | panneau d'affiche (T6) |
  | `absent:<i>` | série incomplète de la bibliothèque → VI-3 ; titre absent → VI-1 — mémorise | série incomplète → le panneau de LA SÉRIE (titre de la bibliothèque) ; titre absent → panneau du titre absent (T6) |

- **RE-11** « Mémoriser » = la requête débattue (≥ 2 caractères) entre dans
  les recherches récentes, seulement à la SÉLECTION d'un résultat.

### Retour

- **RE-12** Page du rail (T4) : Retour ouvre le rail, puis Réglages, puis
  quitte. Le clavier système ouvert reçoit Menu lui-même (RE-6).

Effet du focus qui n'est pas de la navigation : la lumière du fond suit la
carte focalisée ; revenir sur `top` ou dans la saisie la rend au meilleur
résultat.

---

## 3. Une personne, un genre (`SearchBrowse`)

**Fichiers** — `redesignWiring/browse/PersonRedesign.tsx` et
`redesign/screens/browse/PersonView.tsx` (une personne),
`redesignWiring/browse/GenreRedesign.tsx` (un genre, un studio) ;
tv-core `focus/personFocus.ts`, `focus/genreFocus.ts`.

- **PA-1** Une PERSONNE (« Mue TV », 30/12) : son nom, et une seule rangée de
  ses titres, du plus ancien au plus récent (`oldestFirst`), à cartes qui
  s'ouvrent. Page POUSSÉE avec la barre, sans entrée allumée
  (`PERSON_RAIL_KEY`). Entrée (`personEntryKey`) : `status:primary` (erreur) ·
  `person:0` · `empty:primary` (aucun titre) · rien tant qu'elle se charge — la
  barre garde alors le focus, fermée, et le premier titre le prend à son
  arrivée.
- **PA-2** Rien au-dessus de la rangée : ni croix, ni portrait, ni nom qui
  prendrait le focus. GAUCHE depuis la première carte ouvre la barre ; Retour
  recule, barre ouverte ou non.
- **PA-3** On y vient de la RECHERCHE seulement : le générique d'une fiche est du
  texte, une télécommande n'y a rien à faire.
- **PA-5** OK sur un titre → la fiche, qui REMPLACE la page d'une personne
  (suite de fiches) et s'EMPILE sur celle d'un genre ou d'un studio.

- **PA-4** (« Mue TV », 30/12) Un GENRE ou un studio n'est plus cette page mais
  un MUR (`redesignWiring/browse/GenreRedesign`, GR-8), sans croix Retour : la
  touche suffit. Entrée : `status:primary` (erreur, aucun titre) · `grid:0` ·
  en attendant, `pill:sort` (« Trier »), à qui la première affiche reprend le
  focus si personne n'a bougé (tv-core `focus/genreFocus`). `pill:here` dit ce
  que l'on parcourt : OK n'y fait rien.

---

## 4. Les grilles (bibliothèque, Ma liste, Favoris, Parcourir)

**Fichiers** — `redesignWiring/grid/usePosterGrid.tsx`,
`redesign/screens/library/PosterGrid.tsx`.

- **GR-1** Clés `grid:<i>` ; une SECTION par ligne (`grid:line:<n>`), six
  colonnes.
- **GR-2** Révélation (18/10) : la grille défile SOUS la zone fixe de
  l'aperçu (`BelowZonePage`, tv-core `focus/previewZoneLayout.ts`) ; CHAQUE
  ligne, la première comme la dernière, en mode `anchor` (`BELOW_ZONE_REVEAL`)
  — toujours au même endroit, juste sous la zone, y compris au bout d'une
  remontée maintenue ou d'un glisser vif ; l'en-tête (titre, filtres, Retour)
  en mode `start` (la page remonte tout en haut).
- **GR-3** Bords : la dernière ligne n'a rien sous elle (BAS ne fait rien) ;
  une colonne que la dernière ligne n'atteint pas descend sur sa dernière
  affiche (règle T3) ; à droite d'une ligne, rien ; à gauche, le rail (ponts,
  T4). Aucun piège déclaré.
- **GR-4** Pagination : la page suivante est demandée à TROIS écrans de la fin
  (`onEndReachedThreshold: 3`) ; deux lignes d'avance montées de chaque côté
  (`drawDistance: 1100`), pour que la règle des sections trouve toujours la
  ligne suivante ; pas de barre d'index du défilement rapide
  (`showsScrollIndex: false`).
- **GR-5** OK → la fiche (`useOpenDetail` : remplace sur la page d'une
  personne, s'empile ailleurs) ; appui maintenu → le panneau d'affiche (T6) ;
  focus → la lumière du fond (l'affiche focalisée, sinon la première).
- **GR-6** Aperçu au focus (18/10, remplace la ligne qui tournait du 17/10
  puis la grande carte) : il se joue dans la ZONE FIXE en haut de l'écran,
  jamais dans la grille. Chaque ligne est FIXE (`GridLine`) — ni défilement, ni
  rotation, ni tête collée au rail, ni reprises, rien qui grandit. GAUCHE /
  DROITE ne déplacent que le focus ; aucune ligne n'a à revenir à sa première
  colonne.
- **GR-7** HAUT / BAS gardent la colonne : au focus d'une affiche, les lignes
  voisines déclarent leur entrée (`tvEntry`) à sa colonne — la dernière ligne
  plus courte, par sa dernière affiche (`gridLineEntries`).
- **GR-7 bis** (18/10) La colonne TENUE au défilement accéléré : flèche
  HAUT/BAS tenue, tvOS déplace le focus lui-même, sans guides ni entrées. La
  colonne retenue (celle du dernier pas dans une ligne) est rendue au focus
  arrivé ailleurs, dans SA ligne, dès que la page RALENTIT au bout de sa course
  (sous `GRID_SLOW_SPEED`, si la ligne du focus connu est à l'écran), sinon la
  grille posée — jamais en plein mouvement, sans dépendre de la fin du
  maintien. HAUT tenu jusqu'en haut :
  tvOS traverse les filtres (il peut y rester tant que la flèche est tenue)
  et revient au lâcher, la colonne tient ; une entrée VOULUE depuis les
  filtres — après un pas GAUCHE / DROITE, ou un appui BAS après plus de 1,5 s
  dehors — est au plus proche ; HAUT puis BAS aussitôt rend la colonne (tv-core
  `focus/gridColumnHold`, `platform/tvos/focus/gridColumnHold.ts`, port
  `gridSettlePort`).

- **GR-8** (« Mue TV », 30/12) Le MUR (`PosterWall` : une bibliothèque rangée par
  couleur, un genre) : la tête ne défile pas — les pastilles, ce que l'on vise
  écrit en haut, le spectre —, le mur glisse dessous dans sa fenêtre. Mêmes clés
  (`grid:<i>`, `grid:line:<n>`), mêmes voisins, même colonne tenue ; la ligne
  visée reste à 150 points des bords (`nearest`) au lieu de se poser toujours au
  même endroit. HAUT depuis la première ligne mène aux pastilles.

---

## 5. La bibliothèque (`Library`)

**Fichiers** — `redesignWiring/library/` (`LibraryRedesign`, `useFilterSheets`,
`libraryFilterSheets`, `libraryFilterModel`, `useColorWall`, `useRandomTitle`,
`useLibraryPrefetch`, `gridCatalogParams`) ; vue `redesign/screens/library/` ;
`hooks/useLibraryFilters.ts` (filtres et leur mémoire de session).

### Entrée

- **BI-1** `railKey: "Library_<id>"`, entrée : `status:primary` (erreur) ·
  `pill:group` (chargement) · la première carte de la première rangée,
  `group:<groupe>:0` — ou `grid:0`, rangée par couleur (GR-8) ·
  `empty:primary` (« Tout effacer » des filtres trop serrés).
- **BI-2** Premier chargement : la pastille de tête tient le focus ; les titres
  arrivés, la première carte est réclamée — si le focus est TOUJOURS sur
  `pill:group` et que personne n'a bougé (un focus hors rail sur une autre clé
  annule).

### Groupes et voisins

- **BI-3** (« Mue TV », 30/12) QUATRE pastilles, une section (`filters:pills`,
  révélée en mode `start`) dans le groupe `filters` (pleine largeur, guide qui
  mémorise) : `pill:group` (Ranger par), `pill:filters` (Filtrer), `pill:sort`
  (Trier), `pill:random` (Au hasard). HAUT depuis toute la page y mène. Plus de
  rangée de filtres actifs : la pastille « Filtrer » dit ce que la page retient.
- **BI-3 bis** La première rangée laisse la page en haut (`FIRST_ROW_REVEAL`) :
  le nom de la bibliothèque reste ; les suivantes se posent à l'ancrage.
- **BI-4** `library:empty` : guide d'entrée → `empty:primary` (BAS depuis
  n'importe quelle pastille, même loin au-dessus).

### Gestes

- **BI-5**

  | Geste | Effet | Focus |
  |---|---|---|
  | OK sur `pill:group`, `pill:filters`, `pill:sort` | ouvre son volet (Modal) | BI-7 |
  | OK sur `pill:random` | la fiche d'un titre pas encore vu, dans les filtres de la page | Retour y revient |
  | « Tout effacer » (`empty:primary`) | les filtres tombent ; rangement et tri restent | `pill:group` |

### Les volets (dans une Modal)

- **BI-6** Deux formes. Le volet « Filtrer » : `sheet:row:<critère>` (status,
  favorites, genres, years, rating, platforms), puis `sheet:apply` (« Voir N
  titres ») et `sheet:clear` (« Tout effacer »). Une liste de choix :
  `sheet:option:<i>`, sans pied.
- **BI-7** L'entrée, figée à l'ouverture (`filterSheetEntryKey`) : une liste, ce
  qui est retenu, sinon le premier choix ; « Filtrer », sa première ligne. Seule
  l'entrée est focalisable à l'ouverture (`useChoiceEntry`, règle T6).
- **BI-8** `sheet:footer` : guide d'entrée → `sheet:apply`, BAS depuis la
  dernière ligne.
- **BI-9** OK sur une ligne de « Filtrer » ouvre la liste du critère PAR-DESSUS
  (les lignes dessous se verrouillent), sauf Favoris, qui bascule. OK sur un
  choix l'applique et referme la liste, toujours ; les genres et les plateformes
  se cumulent en la rouvrant (un second appui décoche, « Tous » vide). « Tout
  effacer » ne démonte rien : le focus reste.
- **BI-10** Retour referme le volet du dessus : la liste d'un critère rend sa
  ligne de « Filtrer » ; le dernier volet effacé (`onExited`), la pastille qui
  l'avait ouvert est réclamée.

### Le rail précharge

- **BI-11** Le focus qui TIENT 300 ms sur une entrée `nav:Library_<id>` du
  rail (tout écran du rail) précharge la première page de la grille — les
  paramètres EXACTS de l'écran, filtres retenus compris — puis les 12
  premières affiches (cache HTTP). Un focus parti avant 300 ms n'envoie rien.

### Retour

- **BI-12** Page du rail (T4) ; un volet ouvert : referme celui du dessus (BI-10).

---

## 6. Ma liste et Favoris (`Watchlist`, `Favorites`)

**Fichiers** — `redesignWiring/collection/CollectionRedesign.tsx`,
`redesign/screens/collection/CollectionView.tsx` ; la grille § 4.

- **CO-1** Entrée : `status:primary` (erreur) · `empty:primary` (vide :
  « Explorer l'accueil ») · Ma liste, `pill:evening` (« Lancer la soirée ») ; Mes
  favoris, la première carte · sinon rien (chargement).
- **CO-2** Le vide a deux sorties : `empty:primary` (l'accueil) et
  `empty:secondary` (la recherche), par `railNavigate` ; l'erreur, la sienne vers
  l'accueil. Retour : page du rail (T4).
- **CO-3** (« Mue TV », 30/12) Ma liste a deux boutons, dans les groupes d'une
  bibliothèque (`filters`, `filters:pills`) : `pill:evening` et `pill:group`
  (« Ranger par »). Son volet règle le rangement (type, genre, lettres), puis le
  tri (arrivée dans la bibliothèque, titre, année, note), qu'on inverse en le
  retouchant. Mes favoris n'a aucun bouton. L'état se retient pour la session,
  par liste, jamais sur le disque ; le tri se fait en mémoire, par la règle
  commune `filterCollection` (api-client).
- **CO-4** « Lancer la soirée » lit ses titres pas encore vus à la suite
  (tv-core `library/evening`) : le premier s'ouvre, et dans le lecteur le titre
  d'après prend la place de l'épisode suivant (`hooks/useNextTitle`).

---

## 7. Les réglages (`Settings`)

**Fichiers** — `redesignWiring/settings/` (`SettingsRedesign`,
`settingsFocus.tsx` hors `useChoiceEntry`, `ChoiceModal`,
`useNavigationSettings`, `useSettingsModel`) ; vue
`redesign/screens/settings/`.

- **RG-1** Entrée : `settings:tab:<onglet>` — l'onglet de la route (`tab`, ex.
  « Réglages de la navigation » depuis le menu d'une entrée du rail), sinon
  `account`. Onglets : `account`, `playback`, `appearance`, `navigation`,
  `about`.
- **RG-2** `settings:tabs` (la colonne) : guide à DESTINATION de l'onglet
  AFFICHÉ — GAUCHE depuis le panneau revient dessus, jamais sur celui qu'on
  survolait ; il descend jusqu'au bas du panneau (GAUCHE depuis un bouton plus
  bas que le dernier onglet le rencontre encore).
- **RG-3** `settings:panel` : guide qui MÉMORISE (`AutoFocusGuide`) — DROITE
  depuis un onglet y rentre là où on l'avait laissé (le premier élément à la
  première visite ; « À propos » n'a rien de focalisable : le focus reste à
  l'onglet).
- **RG-4** `settings:lines` : une section LISTE (règle T3 : HAUT et BAS à la
  ligne voisine, au plus proche).
- **RG-5** OK sur un onglet le montre ; le focus seul ne change pas d'onglet.

### Compte : double appui (vue `AccountPanel`)

- **RG-6** « Changer de serveur » (`settings:changeServer`) et « Déjumeler cet
  appareil » (`settings:logout`) : le PREMIER OK arme (« Confirmer — … »), le
  SECOND exécute, quitter le bouton (perte du focus) désarme ; armer l'un
  désarme l'autre. État local à la vue (`initialArmed` au banc). La règle
  pure est écrite par T6 (elle sert aussi le voile hors ligne) ; T7
  l'applique ici.

### Navigation : déplacer une entrée (`useNavigationSettings`)

- **RG-7** Lignes `settings:nav:<i>` (OK = soulever / poser), pastilles
  `settings:nav:<i>:visibility` (OK = afficher / masquer),
  `settings:nav:showAll`, `settings:nav:resetOrder`.
- **RG-8** OK sur une ligne la SOULÈVE : les pastilles et les deux boutons se
  verrouillent (infocalisables) ; HAUT / BAS déplacent le focus de ligne en
  ligne et l'entrée soulevée suit (`moveRailKeyTo`, ordre en cours, rendu par
  position) ; OK sur la ligne soulevée la POSE (ordre enregistré) ; quitter
  les lignes (GAUCHE vers les onglets) la pose aussi ; démonter l'écran
  annule. Rien n'est enregistré avant la pose.
- **RG-9** Retour pendant un déplacement l'ANNULE (couche « menu ») : l'entrée
  revient à sa case et le focus avec elle (`claimAfterRestore` : une reprise
  si tvOS le rend ailleurs dans les 900 ms).
- **RG-10** « Tout afficher » et « Ordre par défaut » disparaissent sous le
  focus : `settings:nav:0` est réclamée.

### Liste de choix (`ChoiceModal`)

- **RG-11** Une Modal (`FadingModal`) : clés `settings:choice:<i>`, entrée sur
  la valeur retenue (`useChoiceEntry`, T6), Menu ferme (couche « menu » +
  `onRequestClose`), le focus retrouve la tuile qui l'avait ouverte.

### Retour

- **RG-12** Page du rail : sur Réglages, la règle du rail dit « déjà sur
  Réglages → quitte » (T4) ; un déplacement en cours, ou une liste ouverte,
  passe avant (RG-9, RG-11).

---

## 8. Le jumelage (`PairCode`)

**Fichiers** — `redesignWiring/pairing/` (`PairingRedesign`, `pairingModel`,
`loginFocus`) ; vue `redesign/screens/pairing/` ; partagés avec Android TV,
NON modifiés : `hooks/usePairingFlow.ts`, `hooks/usePairingCode.ts`.

### Entrée

- **JU-1** Entrée par étape (`pairingEntryKey`), RÉCLAMÉE à chaque changement
  d'étape ou de refus. L'app arrive droit sur le code : il n'y a plus
  d'accueil du jumelage.

  | Étape | Entrée |
  |---|---|
  | code (relais ou serveur), dans TOUS ses états | `pairing:regenerate` (« Nouveau code », qui reste monté : le focus n'y bouge jamais) |
  | serveur saisi à la main | `pairing:url` ; déjà rempli en arrivant : `pairing:check` |
  | identifiants | `pairing:username` ; déjà remplis : `pairing:signIn` ; après un refus : `pairing:password` |
  | « Bonsoir … » | `pairing:continue` (elle attend OK) |

- **JU-2** Aucune croix, à aucune étape : le bouton Retour recule (JU-7).
- **JU-3** L'écran du code a deux sections (`FocusSection`), l'une sous
  l'autre : `pairing:code` (« Nouveau code ») et `pairing:ways` (« Utiliser un
  mot de passe », puis l'autre langue, `pairing:language` : une seule pastille,
  dont la clé ne change pas quand on l'appuie). `pairing:actions` (BAS depuis
  le mot de passe) entre par « Se connecter », pas par `pairing:useCode`.
- **JU-3 bis** Clic fantôme (`PAIRING_GUARDED_KEYS`) : ces cibles paraissent
  sous l'OK qui a ouvert leur étape ; seul un OK commencé sur elles y vaut.
- **JU-4** Refus de connexion (`useLoginErrorFocus`) : si `pairing:username`
  reprend le focus dans les 1,2 s qui suivent (tvOS rend le focus au champ
  dont le clavier se retire), `pairing:password` est réclamé UNE fois.

### Clavier (vue)

- **JU-5** OK sur un champ (`pairing:url`, `pairing:username`,
  `pairing:password`) ouvre le clavier système : `blur()` puis `focus()` du
  `TextInput` invisible (un clavier qui n'a pas paru laisse le champ
  « focalisé » pour React Native).
- **JU-6** « Se connecter » : identifiant vide → ouvre son clavier ; mot de
  passe vide → ouvre le sien ; sinon envoie. Valider un clavier n'envoie que
  si les DEUX champs sont remplis ; sinon il se ferme (BAS mène au champ
  suivant). Aucun enchaînement automatique d'un clavier à l'autre. Serveur :
  valider le clavier de l'adresse vérifie le serveur (`pairing:check` aussi).

### Retour

- **JU-7** Couche « page » (`pairingBackAction`) : le serveur → le code ;
  les identifiants → le serveur ; le code du serveur → les identifiants. Le
  code du relais et « Bonsoir … » : aucune couche — UIKit QUITTE
  l'application (règle tvOS). Le jumelage n'est JAMAIS une page poussée : tout
  chemin qui y mène remet la pile à `PairCode` seul (`auth/unpair.ts` :
  déjumelage depuis les réglages ou le voile hors ligne ; `AppNavigator` au
  démarrage).

---

## 8 bis. Les profils de la Famille (`Profiles`, `ManageProfiles`)

Apple TV passée aux profils (docs/FAMILLE.md). Règles : tv-core
`focus/profilesFocus.ts`, `nav/profilesBack.ts`, `session/` (lancement,
refus, PIN, son code PIN) ; applicateur
`platform/tvos/screens/profiles.ts` ; câblage `redesignWiring/profiles/`.

- **PR-1** Entrée réclamée à chaque phase (`profilesEntryKey`) : « Qui
  regarde ? » sur le profil qu'on vient de quitter (sinon le premier — le
  compte de la TV, `pickerOrder`) ; de retour de « Gérer les profils », sur
  `profiles:manage`, jusqu'au premier geste dans la rangée ; le pavé sur
  `pin:digit:5` (son milieu), ou sur « Retour » (`profiles:back`, à la place
  des touches) quand il est bloqué ; une erreur sur `status:primary`. Aucune
  de ces pages n'a de croix.
  La case « Ne plus proposer à l'ouverture » n'est JAMAIS une entrée : tant
  que la rangée arrive (`profilesHeldKeys`, et `PROFILES_ARRIVAL_MS`, 600 ms,
  après la prise du portrait), les boutons du haut ne se prennent pas, et
  l'entrée porte la préférence dès son montage. tvOS donnait sinon le focus à la case, en haut à gauche, à chaque
  arrivée ; la réclamation le lui reprenait 100 ms après — sauf quand elle se
  perdait (après un jumelage par mot de passe, 2026-12-30), et OK cochait la
  case. Preuve au banc : scène `focus/qui-regarde`.
- **PR-2** HAUT / BAS : comme sur les autres pages, chaque rangée est une
  SECTION de voisinage (`FocusSection`, § focus R — au plus proche) :
  `profiles:tiles` (des colonnes égales et immobiles : les portraits qui
  s'élargissent derrière elles sont un décor), `profiles:actions`, `pin:pad`
  (pavé rond depuis la 1.30.0 : trois touches par ligne, UNE section — BAS va
  à la ligne suivante, HAUT à l'aplomb) ; dans la gestion
  `manage:actions`, `manage:rows` (liste), `guest:nameBar`, `guest:colors`
  (entrée déclarée : la couleur choisie, `guestColorsEntryKey` ; six des
  huit du contrat, `GUEST_COLORS`, la première libre retenue),
  `guest:actions`, `invite:searchBar`, `invite:results` (liste). Plus de
  guides qui mémorisent (retours d'essai du 2026-10-04 : on ne remontait
  plus à la recherche d'invitation).
- **PR-3** Clic fantôme : chaque geste change la page sous un OK enfoncé
  (profil → pavé, ligne → fiche). Profils, touches du pavé, actions et
  cibles de la gestion sont gardés (`profilesGuardedKeys`,
  `manageGuardedKeys`). Vécu au simulateur :
  le pavé rouvert avec un chiffre tapé.
- **PR-4** Retour (`profilesBackAction`) : le pavé recule vers la rangée
  (couche « page ») ; la rangée est la RACINE — aucune couche, UIKit quitte
  l'app. « Qui regarde ? » n'est jamais une page poussée : tout chemin qui y
  mène remet la pile à elle seule (`showProfiles`).
- **PR-5** « Gérer les profils » (`manageEntryKey`, `manageBackAction`) :
  entrée par la première action possible (créer un invité, inviter, la
  première ligne qui porte un geste, la croix) ; l'invité par son nom puis
  « Créer » ; l'invitation par la recherche. De retour d'une page, le bouton
  qui l'a ouverte (`returnFrom`). Après un retrait, la ligne qui prend la
  place (`manageFocusAfterRemoval`), une fois la famille relue. Retour : un
  résultat d'invitation → la recherche (`toSearch`) ; une page → la liste ;
  la liste → les réglages, ou, ouverte depuis « Qui regarde ? », la session
  ouverte pour gérer se referme et la rangée revient, focus sur « Gérer les
  profils ». Famille PARTAGÉE (v2) : qui gère depuis « Qui regarde ? »
  = le profil du compte de la TV s'il gère, sinon le propriétaire
  (`manageEntryProfile`), derrière SON PIN ; chaque ligne n'a que les gestes
  de ses droits (`manageRows` : un membre, ses invités) ; sur la ligne d'un
  membre, le propriétaire a la case « Peut créer des invités »
  (`manage:right:<i>`, avant `manage:row:<i>` : GAUCHE / DROITE de l'une à
  l'autre). Les résultats d'invitation : invitables d'abord
  (`inviteCandidateOrder`), seuls à prendre le focus
  (`inviteCandidateFocusable`) — BAS depuis la recherche va au premier.
- **PR-6** Rail : l'entrée « Changer de profil » (`nav:SwitchProfile`, juste
  au-dessus du profil) mène à « Qui regarde ? » ; le profil n'a plus d'appui
  maintenu, OK y ouvre les réglages (retour-rail.md, F7).
- **PR-7** Lancement (`planProfileLaunch`) : « Qui regarde ? » TOUJOURS, même
  pour un profil seul, sauf le profil retenu par la case « Ne plus proposer à
  l'ouverture » (`profiles:stay`, discrète : pastille blanche au focus
  seulement). La case arrive cochée pour un profil retenu, ou qu'on vient de
  quitter (`pickerRemembers`) ; décochée puis un profil choisi, la TV
  redemande à chaque ouverture.
- **PR-8** L'ENTRÉE (OK sur un profil sans code, `ProfilesPicker`) : le
  profil s'avance au centre et grandit, le reste s'efface (`TV_MOTION.profile`,
  `transform` et `opacity` seuls) pendant que la session s'ouvre ; puis la
  pile native fond vers l'accueil (`Home` + `entrance`), qui charge pendant le
  fondu. Pendant l'entrée, le choisi est la SEULE cible (les autres tuiles et
  les actions `disabled`) : le focus ne fuit pas vers ce qui s'efface. Refusée,
  tout revient, le focus toujours sur le profil. Animations réduites : rien ne
  bouge, le fondu seul.

---

## 9. Vigie hors feuilles (demander depuis la recherche, la saga, la fiche)

**Fichiers** — `redesignWiring/vigie/` SAUF `AbsentSheetRedesign`,
`SeasonsSheetRedesign`, `seasonsSheetModel` (T6) et `RequestsEntry`,
`RequestsPanel` (T4). Tout passe par la garde `useVigieGate` : fermée, aucune
de ces fonctions n'existe (la saga dit « pas disponible », la recherche n'a
pas de rangée « À demander », la fiche pas d'onglet grisé).

- **VI-1** OK sur un titre ABSENT (`useTitleRequests.open`) :
  1. une demande du COMPTE pour ce titre existe → l'avis de son état +
     « suivez sur votre téléphone » (jamais une seconde demande) ;
  2. arrivé depuis peu (`useArrivals`) → l'avis « Disponible » ;
  3. sinon l'état du titre est lu (cache 60 s) : offre `direct` → la demande
     en UN geste (avec l'origine de la TV), puis l'avis « Demande envoyée » ;
     offre `open` sur une série dont l'extension sait dire les saisons → la
     feuille des saisons (T6) ; un badge → son avis ; sinon « pas
     disponible » ; une erreur → « La demande n'a pas abouti. » ;
  4. une demande déjà en vol pour ce titre : rien (pas de double envoi).
  Le focus ne bouge pas (un avis n'est jamais focalisable).
- **VI-2** OK sur une saison manquante de la fiche (`useSeriesGapTabs`) : elle se
  demande encore → la feuille des saisons, ouverte sur elle et déjà cochée ;
  déjà demandée → l'avis de son état.
- **VI-3** OK sur une série incomplète de « À demander » (`openSearchGap`) :
  des saisons à demander → la feuille des saisons de la série (entrée sur la
  première à cocher, T6) ; plus rien mais une demande du compte → son avis.
- **VI-4** Appui maintenu sur un titre absent → son panneau (T6) ;
  « Demander » depuis ce panneau : le panneau se ferme, puis le geste d'OK
  (VI-1) part 320 ms plus tard (une Modal présentée pendant le retrait de la
  précédente ne paraît pas).

Les relectures en direct (`useLiveRefresh` : seulement à l'écran, app au
premier plan, titre qui avance) ne sont pas de la navigation.

---

## 10. La bande-annonce (`Trailer`)

**Fichiers** — `redesignWiring/trailer/` (`TrailerRedesign`,
`useTrailerPlayback` : contrôles et Retour ; `useTrailerTracks` : sous-titres,
qualité, capacité) ; vue `redesign/screens/trailer/` (`TrailerView`,
`TrailerChrome`, `TrailerPanelSheet`) ; applicateur
`platform/tvos/screens/trailer.tsx`, commun à Apple TV et Android TV.

Un lecteur ULTRA simplifié (lot BA, 2026-10-11) : avancer / reculer, la
pause, les sous-titres et la qualité — rien d'autre (ni épisodes, ni
vitesses). Ses règles REPRENNENT celles du grand lecteur (§ lecteur,
`docs/tv-navigation/lecteur.md`), jamais une copie : `createTrailerControls`
EST `createPlayerControls`, le Retour passe par `createPlayerBack`, les
panneaux par la feuille `PlayerSheet` et `sheetEntryKey`.

```
 ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━   trailer:timeline
 (❚❚) [Sous-titres] [Qualité]        [Voir la fiche]
 trailer:playpause, :subtitles, :quality   trailer:close
```

- **BA-1** Cibles (`trailerTargets`) : en lecture, la barre, puis UNE rangée —
  Lecture/Pause, les boutons présents, « Voir la fiche » ; hors lecture
  (chargement, indisponible), « Retour » seul. Ce sont deux boutons, donc deux
  clés (`trailer:back`, `trailer:close`) : sous la même, l'attente comptait
  pour une visite de la rangée. Le PREMIER focus (`trailerEntryKey`, réclamé à
  chaque changement, et au lancement de la lecture, `trailerStartClaim`) :
  « Retour » hors lecture ; Lecture/Pause en lecture ; la barre quand le chrome
  est estompé. Les boutons n'existent que si le serveur
  déclare `trailers.player` ET qu'il y a à choisir — une langue de
  sous-titres au moins, deux hauteurs au moins (`trailerTools`). Sans la
  capacité : la barre, Lecture/Pause et « Voir la fiche ».
- **BA-2** Le chrome (titre, barre, boutons) s'estompe 3 s
  (`TRAILER_IDLE_MS`) après le dernier geste, en LECTURE seulement : jamais en
  chargement ni indisponible (`trailerChromeShown`), jamais en pause ni
  panneau ouvert. Le rallument : ↑ / ↓, OK sur la barre, Lecture/Pause, un
  toucher du pavé ; un saut chrome affiché le garde affiché. Chrome estompé,
  la BARRE seule est focalisable (`trailerFocusable`) et le focus y revient
  (`trailerFocusClaim`) ; pendant un défilement, la barre reste seule.
- **BA-3** Indisponible : la fiche est rendue d'elle-même au bout de 4 s
  (écran devant) ; la fin de la vidéo aussi (`onEnded`). OK sur
  « Retour » ou « Voir la fiche » : `goBack`.
- **BA-4** Revenue, la fiche rend le focus à `detail:trailer` (FI-2 : dernière
  clé de contenu).
- **BA-5** Avancer / reculer — barre focalisée, chrome affiché OU estompé :
  un appui ← / → saute de −10 / +30 s, cumulé depuis la dernière cible (le
  badge le dit) ; le MAINTIEN ouvre le défilement et accélère (×1 → ×8), le
  décompte relance la lecture ; ⏩ / ⏪ (Android) et le glisser du pavé
  (tvOS) font de même. Un bouton focalisé : les flèches naviguent.
- **BA-6** La pause, sur les deux plateformes : Lecture/Pause bascule et
  rallume ; OK sur la barre — chrome estompé, montre ; affiché, met en pause
  (« OK puis OK », `trailerSelectAction`). L'évènement global d'OK sur la
  barre ne rallume rien (`trailerRemoteSteps`) : seul l'appui de l'élément
  décide, quel que soit l'ordre d'arrivée. Défilement ouvert, OK le valide.
- **BA-7** Retour, en couches (`trailerBackLayers`, celles du grand
  lecteur) : défilement ouvert → annulé (puis 600 ms de grâce) ; panneau
  ouvert → fermé ; chrome à l'écran en lecture → masqué ; sinon (rien
  d'affiché, chargement, indisponible) → la fiche. Dans les 3 premières
  secondes, il faut donc deux Retour pour quitter — comme le grand lecteur.
- **BA-8** Panneaux (`trailerPanels`) : sous-titres (« Désactivés », puis les
  langues), qualité (« Auto », puis les hauteurs décroissantes). La
  bande-annonce DÉMARRE à la qualité la plus haute offerte
  (`trailerInitialQuality`, pas « Auto », jamais retenue d'une bande-annonce à
  l'autre) ; le sous-titre choisi, lui, se retient par profil
  (`trailerSubtitleMemory`). Ils
  s'ouvrent sur l'option retenue (`trailerPanelEntryKey`) ; un choix FERME le
  panneau (`trailerChoose` : il ne s'applique que s'il change quelque chose)
  et le focus revient à son bouton (`trailerPanelReturnKey`). Clés de
  `PlayerSheet` : `trailerSubtitles:list:<clé>`,
  de même `trailerQuality:*`.
- **BA-9** Voisins (`trailerNeighbor`) : ↓ depuis la barre → le dernier bouton
  visité de la rangée (`rememberTrailerButton`), sinon Lecture/Pause ; ← / →
  sur la barre restent (la vidéo) ; entre les boutons, à l'horizontale ; ↑
  depuis un bouton → la barre. Une cible infocalisable n'est jamais un voisin.
  Apple TV : `nextFocus*` n'est pas honoré sur cet écran (mesuré) — un pont
  sous la barre, armé selon le focus (`trailer:bar-bridge`,
  `platform/tvos/screens/trailerBridges.tsx`) ; Android : `nextFocus*`.

---

## 11. `items/useItemsByIds`

Données seulement (les items d'une page de recommandations par lots de 50) :
aucune navigation.

---

## Délais propres aux écrans

Tous dans tv-core depuis la phase B ; l'applicateur ne fait que compter.

| Délai | Valeur | tv-core |
|---|---|---|
| Frappe débattue | 150 ms | (donnée, pas navigation : `useSearchInput`) |
| Les deux poses de la barre | 0 puis 400 ms | `search/searchShelfReturn` (`SEARCH_BAR_CLAIMS_MS`) |
| Fenêtre du retour d'une étagère | 1,5 s | `search/searchShelfReturn` (`SEARCH_SHELF_RETURN_MS`) |
| Filet « clavier parti » | 800 ms | `search/searchSubmitFlow` (`KEYBOARD_GONE_MS`) |
| Fermeture suite d'une validation | 1 s | `search/searchSubmitFlow` (`CLOSE_AFTER_SUBMIT_MS`) |
| Réponse qui emmène encore le focus | 3 s | `search/searchSubmit` (`SEARCH_SUBMIT_WAIT_MS`) |
| Préchargement d'une bibliothèque | 300 ms de focus, 12 affiches | `focus/libraryFocus` (`LIBRARY_PREFETCH_DWELL_MS`, `LIBRARY_PREFETCH_POSTERS`) |
| Refus de connexion → mot de passe | 1,2 s | `focus/pairingFocus` (`LOGIN_ERROR_RESTORE_MS`) |
| Reprise après restauration (réglages) | 900 ms | T3 (`focus/restoreClaim`) |
| Chrome de la bande-annonce | 3 s | `player/trailerChrome` (`TRAILER_IDLE_MS`) |
| Indisponible → fiche | 4 s | `player/trailerChrome` (`TRAILER_UNAVAILABLE_RETURN_MS`) |
| Panneau absent → geste d'OK | 320 ms | T6 (`panels/panelLifecycle`, `MODAL_GAP_MS`) |

---

## Où vivent les règles (phase B, faite)

Règles PURES dans tv-core, testées par vitest ; l'applicateur tvOS
(`apps/tv/src/platform/tvos/screens/<écran>`) ne fait que les poser — réclamer,
lier un guide, poser l'entrée d'une section, verrouiller, ouvrir le clavier,
compter une attente dont la durée vient de tv-core. Le câblage
(`redesignWiring/`) garde les données et la composition.

| Règles | tv-core | Applicateur tvOS |
|---|---|---|
| FI-1, FI-4 à FI-8 | `focus/detailFocus` (`detailEntryKey`, `detailEntryAfterPlayLost`, `detailSeasonEntryKey`, `detailEpisodeAnchorKey`, `detailAnchorIndex`, `DETAIL_ROWS`, `DETAIL_ROW_EDGES`) ; l'entrée « première visite » de T3 (`focus/sectionEntry`) | `screens/detail.ts` (`useDetailFocus`) |
| FI-10 | `nav/screenTargets` (`detailPlayPress`) ; OK sur une carte : `cards/cardPress` (T3) ; l'appui maintenu : `cards/cardHold` (T6) ; la suite de fiches : `nav/detailChain` (T4) | `useDetailActions` |
| RE-1 à RE-8, RE-11 | `search/searchFocus` (clés, entrée, première touche après Menu, premier résultat, meilleur résultat, recherches récentes), `search/searchTopExit` (RE-3 bis), `search/searchSubmitFlow` (`searchSubmitStep`), `search/searchShelfReturn` (`shelfReturnStep`, `SEARCH_BAR_CLAIMS_MS`) | `screens/search.ts` (`useSearchGroups`, `useSearchKeyboard`, `useSearchTopExit`) |
| RE-10 | `cards/cardPress`, `cards/cardHold` | `SearchRedesign` |
| PA-1 à PA-3 | `focus/personFocus` | `redesignWiring/browse/PersonRedesign` |
| GR-1 à GR-4, GR-7, CO-1 | `focus/gridFocus`, `focus/previewZoneLayout` | `focus/gridLineEntries.ts` ; la vue `PosterGrid` lit `BELOW_ZONE_REVEAL`, `belowZoneBottomRoom`, `GRID_END_REACHED_SCREENS` |
| GR-6 | `cards/trailerPreviewGrid`, `focus/previewZoneLayout` | `GridLine`, `BelowZonePage` |
| GR-7 bis | `focus/gridColumnHold` | `focus/gridColumnHold.ts` ; la vue `PosterGrid` appelle `gridSettlePort` |
| GR-5 | `cards/cardPress`, `cards/cardHold` | `usePosterGrid` |
| CO-3, CO-4 | `focus/collectionFilters`, `library/evening` ; les volets : `focus/libraryFocus` | `screens/library.ts` |
| PA-4 | `focus/genreFocus` | `screens/library.ts` (`useGenreReprise`) |
| GR-8 | `focus/gridFocus` ; `library/spectrum`, `library/colorTone` | la vue `PosterWall` |
| BI-1 à BI-11 | `focus/libraryFocus` (dont `filterSheetEntryKey`, `filterSheetFocusKeys`, `libraryPrefetchTarget`, `LIBRARY_PREFETCH_DWELL_MS`) ; l'entrée d'une liste en Modal : `panels/choiceEntry` (T6) | `screens/library.ts` |
| RG-1 à RG-5, RG-10, RG-11 | `focus/settingsFocus` | `screens/settings.tsx` |
| RG-6 | `panels/confirmPress` (T6) | la vue `AccountPanel` |
| RG-7 à RG-9 | `nav/arrange` (T4 : `startArrange`, `arrangeOnFocus`, `rowsArrangeReading`, `rowsSelectWhileArranging`) | `screens/settings.tsx` (`useNavSettingsFocus`) |
| JU-1, JU-4 | `focus/pairingFocus` | `screens/pairing.ts` |
| JU-6 | `session/loginForm` | la vue `LoginStep` ; l'ouverture native du clavier : `screens/pairing.ts` (`openPairingKeyboard`, fourni par `KeyboardOpenerProvider`) |
| JU-7 | `nav/screenBack` (`pairingBackAction`) | `PairingRedesign` (une couche « page », `useBackLayer`) |
| BA-1 à BA-9 | `player/trailerChrome`, `trailerFocus`, `trailerControls` (sur `playerControls`), `trailerBack` (sur `playerBack`), `trailerPanels` (sur `sheetEntryKey`) | `screens/trailer.tsx` (commun à Apple TV et Android TV) |
| VI-1 à VI-4 | `titles/absentActions` ; `MODAL_GAP_MS` : `panels/panelLifecycle` (T6) | `useTitleRequests`, `useSeriesGapTabs`, `openSearchGap` |

Disparus : `redesignWiring/detail/useDetailGuides.ts`,
`redesignWiring/search/useSystemKeyboard.ts`,
`redesignWiring/settings/settingsFocus.tsx`, `redesignWiring/pairing/loginFocus.ts`,
`redesignWiring/trailer/useIdleChrome.ts` — et leurs exceptions de la garde
(`eslint/tvNavigationExceptions.mjs`) : plus aucune pour T7.

Ce qui reste NATIF ou à l'adaptateur, par nature : le `TextInput` hors écran
de la recherche et sa `focus()`, le `blur()` puis `focus()` d'un champ du
jumelage, `requestTVFocus` / `claim`, les guides `TVFocusGuideView`, l'entrée
native d'une section (`tvEntry`), `isTVSelectable`, `transitionEnd`, les Modal.
`screens/trailer/TrailerWebView.ios.tsx` garde son `focusable={false}` :
exception permanente « rendu » (décision du coordinateur).

## À retirer au portage Android TV

Copies TEMPORAIRES : la règle passe dans tv-core pour Apple TV, l'ancien
chemin partagé reste tel quel tant qu'Android TV n'est pas porté.

| Ancien chemin (gardé pour Android TV) | Remplacé sur Apple TV par | Note |
|---|---|---|
| `components/search/useSearchSubmit.ts` — le déroulé de la validation écrit en ligne, presses lues par `useTVRemote` | tv-core `search/searchSubmitFlow.ts` (`searchSubmitStep`), appliqué par `platform/tvos/screens/search.ts` (presses : `move` · `select` de l'entrée unique) | même règle, à l'identique (tests) ; Android TV : rendre le crochet mince sur `searchSubmitStep` à son portage |

---

## Constats (relevés, NON corrigés — règle du lot : zéro changement)

1. **Aucun raccourci Lecture/Pause sur les cartes de la fiche** (ni ailleurs
   hors lecteur et feuille des saisons) au SHA de référence.
2. Le menu Année inatteignable des filtres (`TVYearMenu`, ancien chemin
   Android TV) : hors du chemin refondu, laissé tel quel.
3. **Le jumelage n'est jamais une page poussée** (B1, relevé par T4) : le
   commentaire de `PairingRedesign.tsx` et `docs/TV-REFONTE.md` (« recule
   d'une page quand le jumelage a été ouvert depuis les réglages ») décrivent
   un cas qui n'existe pas — Menu sur l'accueil du jumelage quitte toujours.
   Comportement gardé ; le commentaire de `PairingRedesign.tsx` est corrigé
   (phase B) ; la ligne du carnet (`docs/TV-REFONTE.md`, « Le Retour ») est
   l'écart B1 tenu par T4 (`retour-rail.md`).

4. **Menu sur le clavier système de la recherche rend le focus au CHAMP**
   (`search:field`), pas à la première touche que RE-6 réclame — à la
   référence, au simulateur, aux deux passages
   (`recherche-menu-ferme-clavier`). Vraisemblablement : la réclamation de
   `key:A` part à `onEndEditing`, pendant que le clavier se retire, et tvOS
   rend ensuite le focus à ce qui l'avait présenté — le piège que la
   validation contourne en attendant le départ du clavier, pas Menu. Un premier relevé disait « l'app passe en
   arrière-plan » : c'était la recherche plantée par le faux backend de base
   (aucun champ `match` hors de la requête capturée — constat de T6), pas
   l'app. **Confirmé sur l'Apple TV « Chambre »** (tvOS 26.6, 2026-10-03) :
   même relevé, au point près. Gardé tel quel.
5. **Le Retour du clavier SÉCURISÉ (mot de passe du jumelage) ne valide
   pas**, au simulateur, à la référence : « \n » tapé par l'agent XCUITest
   n'envoie rien et ne ferme pas le clavier, quand il valide les champs
   non sécurisés (serveur, identifiant). Le texte, lui, est bien saisi.
   Probablement une limite de la frappe synthétisée sur un champ sécurisé ;
   la connexion se rejoue par « Se connecter » (JU-4 éprouvé ainsi).
   **Même chose sur l'Apple TV « Chambre »** (vers le faux backend du Mac) :
   le Retour de l'agent ne valide pas le clavier sécurisé ; Menu le ferme
   sans rien envoyer ; « Se connecter » envoie, le refus (401) rend le focus
   au mot de passe vidé. Reste à essayer d'une VRAIE main : « Terminé » du
   clavier du mot de passe — l'agent ne sait pas départager sa frappe
   synthétisée et l'app.


---

## Scénarios dorés

Dans `apps/tv/harness/nav-golden/scenarios/ecrans/` : 41 scénarios en 9
fichiers, au format figé du banc, chacun citant les règles qu'il couvre
(`rules`) ; jeux de données du domaine dans `fixtures.mjs`. Références
enregistrées sur 84f3cedd0 (observation 2), deux passages identiques pour
chacun. La couverture et les identifiants de l'instantané : `README.md` du
dossier.

Preuves de l'extraction :

- **Simulateur** : `verify --slot 7 ecrans socle` — 62/62 identiques à la
  référence au premier essai (41 écrans, 21 du socle transverse), deux fois :
  sur la branche rebasée sur eb555c51a, puis sur 2222973cd (après le
  branchement du Retour de T4).
- **Apple TV « Chambre »** (tvOS 26.6, app de test `navtest`, faux backend
  du Mac), 2026-10-03 06:14-06:29 : recherche 7/7, jumelage (accueil) 1/1,
  échantillon d'un ou deux scénarios par écran 10/10 — identiques aux
  références du simulateur. Deux scénarios de jumelage n'y valaient rien :
  `localhost:3107`, tapé en dur comme adresse du serveur, y désigne l'Apple
  TV elle-même ; le chemin a été rejoué à la main vers l'IP du Mac (constat
  5). Depuis, ils tapent `http://{backend}`, l'adresse du faux backend de la
  place qui joue, substituée par le banc (simulateur comme appareil) —
  réenregistrés sur 84f3cedd0, place 7. La dictée demande une voix : à
  essayer par l'utilisateur.

Ce que l'enregistrement a appris, et que les scénarios respectent :

- **Attendre la fin du chargement** avant de relever l'entrée d'un écran
  (`start.keys` : `wait:<s>`) ; sous charge, une fiche ou une grille encore
  vide donnait une entrée différente d'un passage à l'autre. Les deux
  scénarios qui relèvent le chargement lui-même (`fiche-lente`,
  `parcourir-lent`) le font sur une réponse de 20 s.
- **Des appuis comptés, pas maintenus**, dès qu'une case précise compte :
  la case atteinte par un appui maintenu dépend de la vitesse (et le rail
  BOUCLE : sous le profil, on revient en haut). Un appui maintenu ne sert
  qu'à aller en butée (le pied d'une liste, le bout d'une grille).
- **Les réglages s'atteignent par le rail** : GAUCHE, GAUCHE, OK — ouverts
  par une navigation directe, ils n'ont aucun focus à la référence (B8 de
  T4) ; GAUCHE dans le rail ouvert mène au profil, ce qui tient même quand
  l'accueil encore en chargement a laissé le focus au rail (B7 de T4).
- **Des données que l'instantané a vraiment** : la recherche tape
  « orgueil » (la seule requête servie sous sa forme réelle, `match`
  compris) ou « zzqxw » (aucun résultat) ; la seule chaîne de similaires
  part de « GTA VI : un large aperçu » ; les seules filmographies sont
  celles du casting d'« Orgueil et Préjugés ».
