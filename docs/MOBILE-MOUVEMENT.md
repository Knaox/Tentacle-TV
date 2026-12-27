# La pile, la coquille et les gestes du mobile

Écrit le 26/12/2026 avec « Mue mobile ». Le code : `apps/mobile/src/kit/{motion,navigation,shell}`. L'allure vient de la maquette ; ici, pourquoi c'est fait ainsi et ce qui casse si on
l'oublie.

## Pourquoi une pile à nous
`react-native-screens` n'offre que des transitions toutes faites : pas de départ d'une image, pas de tirage à deux axes, pas de reprise en pleine ouverture, et l'écran du dessous est retiré.
`MotionStack` est un navigateur de React Navigation posé sur le `StackRouter` d'expo-router (avec ses règles à lui, `stackRouterOverride`) : adresses, liens profonds, notifications, `router.*` n'ont
pas bougé. Seul le dessin est à nous.

| Fichier | Rôle |
|---|---|
| `navigation/routeMotion.ts` | **la table** : chaque route, son mouvement, sa barre. Un essai la compare aux fichiers de `app/` |
| `navigation/scenes.ts` | quels écrans se montrent pendant un changement (celui qui part reste dessus, celui qu'on remplace attend dessous). Pur, essayé |
| `navigation/zoomGeometry.ts` | où est chaque écran à chaque instant. Pur, essayé |
| `navigation/originRegistry.ts`, `Origin.tsx` | d'où part l'image, et où elle revient |
| `navigation/MotionStackView.tsx`, `ScreenCard.tsx`, `usePull.ts` | l'état → les écrans, un écran, le doigt |
| `shell/ShellLayout.tsx` | la barre, la colonne, les feuilles et les avis autour de la pile |
| `shell/barGeometry.ts`, `foldRule.ts`, `sheet/sheetGeometry.ts` | les rectangles et les règles. Purs, essayés |

## Ce qui tient la fluidité
- **Aucune mise en page par image.** Un écran qui grandit est une translation, une échelle et un arrondi ; le bas de
  l'image est coupé par deux translations opposées, pas par une hauteur (tablette couchée : ce sont les flancs, l'affiche part toujours entière). La barre et
  la colonne changent de taille par UNE mise en page, puis `LinearTransition` porte chaque vue de l'ancien rectangle au nouveau.
- **Le mouvement part à l'image qui suit l'appui.** L'écran se monte en deux temps : l'image d'abord, son contenu pendant qu'elle grandit. L'image (`hold`) ne se lève que sur une page montée.
- **Et que sur un décor AFFICHÉ** (`scene: true` dans la table, `sceneGate`). Un décor lent : l'affiche nette tient 480 ms, puis le titre et les gestes paraissent sur l'affiche floutée, et le décor s'y fond quand il vient.
  Une vignette large, qui ne remplit pas la scène, n'attend pas : nette, elle laisserait un grand vide sous elle. Absent ou en échec : l'affiche floutée reste. Jamais un trou, qui serait un éclair en clair. `Scene` le fait seul ; un décor à soi passe par `ArrivingArt`, un squelette par `OpeningArt`.
- **L'image ne part que peinte** (`departure`) : Android charge la copie une ou deux images plus tard, et la carte devenait un rectangle noir. La carte se cache APRÈS, sous l’écran qui grandit et la couvre toujours, deux images comptées par le fil d’affichage (`afterShown`) ; comptées côté JavaScript, sa place restait vide un instant sur un écran chargé.
- **Un geste se décide au premier mouvement** (5 points), sur le fil d'interface, avant que la liste ne parte ; sinon il s'efface et le défilement reste natif. `scrollTop` dit si la page est en haut :
  un écran qui ne l'a pas déclaré (`ScreenScroll`, `useScreenScroll`) ne se tire pas vers le bas.
- **La liste attend l'écran, jamais l'inverse** (`PullGuard`, `SheetGuard` : `requireExternalGestureToFail`). Sans elle, un doigt lancé vite fait partir la liste avant que l'écran n'ait décidé, et rien ne
  se referme. `ScreenScroll` et `SheetScroll` la posent ; une `FlatList` à soi se met dans `<PullGuard>`.
- **L'état suit le doigt, jamais l'inverse.** Lâché, l'écran part sur son ressort ; `pop` part en même temps, et la page de dessous est touchable tout de suite.

## Les pièges
- Reanimated FIGE tout objet qu'un worklet emporte : prendre ses champs un à un avant le worklet. Ce que l'écran du dessous lit de celui du dessus est donc à part (`entry.cover`), et React peut
  encore écrire sur l'entrée.
- Une taille qui change se DIT (`height: 94`), elle ne s'efface pas (`height: undefined`) : au premier repli de la colonne, Fabric gardait l'ancienne.
- La coquille qui compte est la plus proche SOUS l'écran regardé (`shellRoot.ts`), pas la première de la pile : un lien pose Octave par-dessus les films.
- Un vrai doigt dans un essai : au moins 50 ms entre deux points, sinon XCUITest les saute et le geste paraît cassé.
- `Origin` se mesure par `measureOnStage` (`measureInWindow`, qui répond tout de suite sous Fabric, moins le coin de la pile). Une enveloppe sans taille (enfants en `absoluteFill`) ne mesure rien : lui donner un `style`.
- **L'état d'une app fraîchement ouverte n'a pas de clé** sous ses onglets tant qu'aucun n'a changé : `focusedLeaf` rend `null`, et l'image retrouve sa carte par elle-même. Essayer un retour SANS avoir changé d'onglet.
- Ne jamais mettre d'opacité sur un parent du verre d'iOS 26 : il disparaît d'un coup, et né sous une vue à zéro il ne paraît jamais (`HARDLY`, 0,02). La barre descend, elle ne s'efface pas.
- Une vue qui porte `layout` (Reanimated) ne porte pas aussi une transformation animée : l'une écrase l'autre. Deux vues.
- Lire `sharedValue.value` depuis JavaScript arrête le fil d'interface. `springTo` et `timeTo` savent de quel côté on les appelle.
- `makeMutable` d'une entrée de pile vit tant que l'écran se montre ; `finish` la retire. Un écran lancé par le doigt peut finir AVANT que l'état ne le sache (`away`).
- **L'enveloppe d'une feuille ne change jamais de TYPE** (`Sheet`, `LentSkin`). Un composant tant que les couleurs manquent, un autre ensuite, et React jette la feuille en plein vol : elle remontait du bas une deuxième fois.
- **Un appui long est un mouvement, pas deux** : la pièce tenue reste enfoncée et se relève quand la surface part (`handOver`, `surfaceMoves`), ni avant, ni quand le doigt se lève.
- **Une feuille part à sa taille.** Ce que le moteur dira y est attendu un instant (`useServed`), puis sa place est gardée ; des lignes arrivées en route la feraient remonter.
- Ce qui change de taille dans une feuille la pousse depuis le bas : la vue que le ressort déplace a une hauteur fixe, seule la seconde grandit.
- Un lecteur ou une page couchée garde l'orientation jusqu'à la fin de sa fermeture : l'app ne tourne qu'après.
- `router.dismissTo("/for-you")` ne change pas d'onglet : `dismissAll` puis `navigate` (`useGoToRoot`).

## Android, à part
- **Rien ne change l'arbre des vues pendant le dessin.** Une liste annonce son défilement PENDANT le dessin (`computeScroll`), et Reanimated 3 y appliquait aussitôt ce qui attendait, dont le retrait d'un
  écran fermé : une vue disparaissait sous le pinceau et l'app se fermait (`dispatchGetDisplayList`, `mViewFlags`). Notre correctif (`patches/react-native-reanimated@3.19.5.patch`) l'applique au début de
  l'image suivante. Il est natif : un paquet JavaScript neuf dans une vieille app ne le contient pas. Reanimated 4 le fait de lui-même.
- **Pas de flou.** `expo-blur` (`dimezisBlurView`) redessine tout l'écran par logiciel avant chaque image : lent, et trois fois plus d'occasions de tomber dans le piège ci-dessus. Le verre y est plein
  (`glassSolid`), avec son liseré.
- **La barre d'état manque à deux mesures** : `measureInWindow` et la hauteur de `useWindowDimensions` ne la comptent pas, alors que la pile couvre tout le verre. On mesure par `measureOnStage`, et la hauteur vient de `useSafeAreaFrame`.
- **Compter les fermetures** par `logcat -b events` (`am_crash`), pas par l'absence du processus : Android le relance tout seul pour le service de musique.
- **Un conteneur d'écran par écran** (`ScreenSlot`) : l'enveloppe native d'un `Screen` prend le doigt même quand son contenu le laisse passer. La vue autour de son conteneur sait s'effacer.
- **La vitesse au lâcher vaut zéro** dès que 40 ms séparent les deux derniers points : `releaseVelocity` prend alors la moyenne du trajet, sauf si le doigt s'était arrêté.
- Le clavier est annoncé sans la barre du système : `onKeyboard` la rajoute.

## Le thème clair
- `useSceneEdge` (posé par `ScreenScroll`) dit à la coquille où commence la page sous l'image : l'heure du téléphone, le voile et les petits verres du haut changent là, jamais avant.
- Deux voiles sous l'en-tête, celui de la scène et celui de la page, découpés au même bord : ils ne se fondent jamais l'un dans l'autre (du sombre au clair, on passerait par un gris).
- Un écran qui s'ouvre d'une image a pour fond la couleur d'une scène (`Ground`), pas la page claire : l'affiche qui pâlit ne fait pas d'éclair.
- Sous l'affiche qui attend son décor, le fond a la couleur de ce qui viendra là (`Plate`, dans `Lens`) : la page. Sombre, il faisait un éclair en se levant, et le verre du système restait gris une demi-seconde.

## Ce qui coûte
- Un dégradé d'`expo-linear-gradient` dont les couleurs sont ANIMÉES se repeint par le processeur à chaque défilement (la moitié du temps de l'accueil). Le kit peint ses dégradés en fond de vue.
- Une page montée d'un bloc coûte une image de plusieurs dizaines de millisecondes en plein vol : ce qui est sous le pli va dans `<AfterOpen>`.
- Tout se mesure en Release : `EXPO_PUBLIC_TENTACLE_GALLERY=1` ouvre `/dev/motion`.

## Ajouter un écran
1. Le fichier dans `app/`, une ligne dans `routeMotion.ts` (l'essai la réclame).
2. Refait avec le kit : `bleed: true`, un `ScreenScroll`, `useShellInsets()` pour ce qui ne défile pas.
3. Ses images disent leur fiche (`origin="media:<id>"`), rien d'autre.
