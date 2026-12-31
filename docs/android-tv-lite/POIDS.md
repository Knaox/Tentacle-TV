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
| Chromium, réveillé pour des cookies par la première requête et par la connexion temps réel | à chaque démarrage | à la première bande-annonce YouTube | `network/TvHttpClients.kt`, `network/QuietSockets.kt` |
| Un fond de 1280 px téléchargé par carte approchée du focus, jamais montré sur Android | oui | non | `usePreviewWarmTv.ts` |
| Le portrait de la barre, décodé à la hauteur de l'écran (4,6 Mo) pour un rond de 56 points | oui | à sa taille | `ProfileAvatar.tsx` |
| Neuf écrans évalués d'un bloc après l'accueil | d'un coup | un toutes les 150 ms | `AppNavigator.tsx` |

Le code Java est rangé sans compression dans l'app : Android le lit sur place au
lieu de l'extraire à chaque lancement. L'APK y gagne 5 Mo à l'œil (51), le
téléchargement par le Play Store, non.

**Essayé et retiré** : décrire chaque vue native à son premier usage
(`getLazyViewManagersEnabled`). Comparé en alternance, app identique à cela près :
accueil prêt en 1,2 à 1,4 s sans, 1,5 à 2,6 s avec. Rien à y gagner.

Rien de tout cela ne change ce qui se voit, ni l'Apple TV.

## La mémoire

Le repos : `versions.mjs`, deux passes en alternance. Le reste : `memoire`, une
passe par version. App à 2 Go, PSS en Mo. « Finale » : tout ce qui précède ;
« intermédiaire » : la même, Chromium encore chargé par la connexion temps réel.

| Moment | 1.30.0 de départ | Intermédiaire | Finale |
|---|---|---|---|
| Accueil au repos | 194 et 201 | 197 et 207 | 157, 158 et 174 |
| — dont le code mis en mémoire | 63 | 55 | 34 |
| Après un tour (rangées, fiche, Films) | 244 | 211 | 206 |
| Après trois tours | 265 | 253 | pas mesuré |
| Pendant un film | 265 | 247 | 196 |
| Après un film | 257 | 266 | 206 |
| Après dix films ouverts et fermés | 267 | 251 | pas mesuré (204 après deux) |

La 1.20.0 : 236 à 259 Mo au repos, 678 vues montées contre 287 aujourd'hui.

- **Aucune fuite** : les vues reviennent à 444 après chaque tour et après dix
  films, la mémoire ne monte plus.
- **Rien n'est tué à 2 Go** : aucune mort de l'app sur ces passes, 500 à 600 Mo
  restent libres.
- Ce qui monte encore au fil des tours : le tas de JavaScript (39 → 77 Mo, les
  réponses gardées trente minutes) et le tas natif (66 → 100 Mo).
- L'Apple TV, mesurée à part au simulateur : 172 Mo d'app à l'accueil, plus
  137 à 249 Mo de rendu dans un autre processus. Les deux chiffres ne se
  comparent pas directement.

## Le démarrage

Accueil prêt, quatre lancements à froid par passe, deux passes en alternance,
émulateur tenu sur les cœurs économes du Mac : **2,0 s au départ, 1,3 à 1,5 s
allégée** (médianes). La dispersion reste forte (une passe à 9 s d'un côté, une à
2,6 s de l'autre) : le sens est clair, le chiffre exact ne l'est pas. À refaire
au calme par le protocole du comparatif.

## Les plafonds de la vague 2

Même outil, même faux serveur. Au-delà, on cherche pourquoi avant de rendre.

| Mesure | Plafond |
|---|---|
| Accueil au repos | 185 Mo, 300 vues |
| Après un tour, puis après deux films | 220 Mo, 450 vues |
| Après trois tours, et après dix films | 245 Mo, 450 vues |
| Pendant un film | 215 Mo |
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
