# Le poids de l'app Android TV (vague 1, 31/12/2026)

Ce que pèse l'app depuis la refonte « Mue TV », ce qui a été retiré, et les
plafonds à ne plus dépasser. Émulateur Android TV 12, 2 Go, app Release, niveau
léger (il s'allume seul à 2 Go), faux serveur nav-golden. Outil : [CABINE.md](CABINE.md).

## Ce qui a été retiré, et pourquoi

| Quoi | Avant | Après | Où |
|---|---|---|---|
| Un nom importé d'un paquet lisait tout le paquet, Octave et l'administration compris | 817 modules avant la première image, 2 041 au bout de 12 s | 173, puis 1 390 | `babel/directImports.js`, `babel/exportIndex.js` |
| Les textes de l'administration, du site, du mobile et d'Octave | 87 espaces de traduction | 41 | `babel/tvLocales.js` |
| Le JavaScript livré (bytecode) | 7,2 Mo | 5,4 Mo | les deux lignes du dessus |
| Le code Java et Kotlin que rien n'appelle | 20,7 Mo de dex | 8,8 Mo | R8, `proguard-rules.pro` |
| Les polices Inter, que plus aucun texte n'écrit ; 80 langues des bibliothèques d'Android | 2,9 Mo | 0 | `assets/fonts`, `resourceConfigurations` |
| L'app téléchargée (une architecture) | 55,5 Mo | 46,0 Mo | tout ce qui précède |
| Chromium, réveillé par la première requête pour ranger des cookies | à chaque démarrage | à la première bande-annonce YouTube | `network/TvHttpClients.kt` |
| La description de TOUTES les vues natives avant la première image | d'un bloc | chacune à son premier usage | `startup/LazyViewsPackage.kt` |
| Un fond de 1280 px téléchargé par carte approchée du focus, jamais montré sur Android | oui | non | `usePreviewWarmTv.ts` |
| Le portrait de la barre, décodé à la hauteur de l'écran (4,6 Mo) pour un rond de 56 points | oui | à sa taille | `ProfileAvatar.tsx` |
| Neuf écrans évalués d'un bloc après l'accueil | d'un coup | un toutes les 150 ms | `AppNavigator.tsx` |

Rien de tout cela ne change ce qui se voit, ni l'Apple TV.

## La mémoire

`memoire --fois=3 --films=10`, une passe par version, app à 2 Go (PSS, en Mo).

| Moment | 1.30.0 de départ | Allégée |
|---|---|---|
| Accueil au repos | 207 (179 à 222 selon la passe) | 190 (166 à 190) |
| Après un tour (rangées, fiche, Films) | 244 | 211 |
| Après deux tours | 254 | 228 |
| Après trois tours | 265 | 253 |
| Pendant un film | 265 | 247 |
| Après dix films ouverts et fermés | 267 | 251 |
| Mémoire libre du téléviseur à la fin | 533 | 607 |

La 1.20.0 : 236 à 259 Mo au repos, 678 vues montées contre 287 aujourd'hui.

- **Aucune fuite** : les vues reviennent à 444 après chaque tour et après dix
  films, la mémoire se stabilise autour de 250 Mo.
- **Rien n'est tué à 2 Go** : aucune mort de l'app sur ces passes, 500 à 600 Mo
  restent libres.
- Ce qui monte encore au fil des tours : le tas de JavaScript (39 → 77 Mo, les
  réponses gardées trente minutes) et le tas natif (66 → 100 Mo).
- L'Apple TV, mesurée à part au simulateur : 172 Mo d'app à l'accueil, plus
  137 à 249 Mo de rendu dans un autre processus. Les deux chiffres ne se
  comparent pas directement.

## Les plafonds de la vague 2

Même outil, même faux serveur. Au-delà, on cherche pourquoi avant de rendre.

| Mesure | Plafond |
|---|---|
| Accueil au repos | 200 Mo, 300 vues |
| Après trois tours, et après dix films | 265 Mo, 450 vues |
| Pendant un film | 260 Mo |
| Modules JavaScript avant la première image | 200 |
| Modules au bout de douze secondes | 1 450 |
| JavaScript livré | 5,6 Mo |
| Code Java et Kotlin (dex) | 9,5 Mo |
| App téléchargée (une architecture), sans le moteur Rust | 47 Mo |
| Image plus grande que son cadre | aucune de plus d'un dixième |

## Les règles à garder

- **Un espace de traduction neuf** : s'il sert à la TV, rien à faire ; retiré par
  `tvLocales.js`, l'essai `tvLocales.test.ts` refuse un fichier qui le nomme.
- **Une bibliothèque neuve qui s'appelle par réflexion ou par JNI** demande sa
  règle dans `proguard-rules.pro`. En doute : `-PtentacleNoR8=1` construit sans R8.
- **Une image se demande à sa taille à l'écran** (`imagePixels`) ; rien ne
  grossit au focus sur Android. Le relevé `[perf-img]` compare chaque image à son cadre.
- **Un texte ne se marque jamais `accessible`** : Android le rend focalisable
  (`SPOKEN`, essai `spoken.test.ts`).
- **Une valeur posée d'un coup dans le rendu qui monte sa vue se perd** en léger :
  la vue naît à sa valeur finale (`isPosed`, `motion/motion.ts`).
