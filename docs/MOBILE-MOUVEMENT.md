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
- `Origin` se mesure par `measureInWindow`, qui répond tout de suite sous Fabric. Une enveloppe sans taille (enfants en `absoluteFill`) ne mesure rien : lui donner un `style`.
- Ne jamais mettre d'opacité sur un parent du verre d'iOS 26 : il disparaît d'un coup. La barre descend, elle ne s'efface pas.
- Une vue qui porte `layout` (Reanimated) ne porte pas aussi une transformation animée : l'une écrase l'autre. Deux vues.
- Lire `sharedValue.value` depuis JavaScript arrête le fil d'interface. `springTo` et `timeTo` savent de quel côté on les appelle.
- `makeMutable` d'une entrée de pile vit tant que l'écran se montre ; `finish` la retire. Un écran lancé par le doigt peut finir AVANT que l'état ne le sache (`away`).
- Un lecteur ou une page couchée garde l'orientation jusqu'à la fin de sa fermeture : l'app ne tourne qu'après.
- `router.dismissTo("/for-you")` ne change pas d'onglet : `dismissAll` puis `navigate` (`useGoToRoot`).

## Ajouter un écran
1. Le fichier dans `app/`, une ligne dans `routeMotion.ts` (l'essai la réclame).
2. Refait avec le kit : `bleed: true`, un `ScreenScroll`, `useShellInsets()` pour ce qui ne défile pas.
3. Ses images disent leur fiche (`origin="media:<id>"`), rien d'autre.
