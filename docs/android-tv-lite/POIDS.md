# Le poids de l'app Android TV (vague 1, 31/12/2026)

Ce que pèse l'app depuis la refonte « Mue TV », ce qui a été retiré, et les
plafonds à ne plus dépasser. Émulateur Android TV 12, 2 Go, app Release, niveau
léger (il s'allume seul à 2 Go), faux serveur nav-golden. Outil : [CABINE.md](CABINE.md).

## Ce qui a été retiré, et pourquoi

| Quoi | Avant | Après | Où |
|---|---|---|---|
| Un nom importé d'un paquet lisait tout le paquet, Octave et l'administration compris | 817 modules avant la première image, 2 041 au bout de 12 s | 173, puis 1 390 | `babel/directImports.js`, `babel/exportIndex.js` |
| Les textes de l'administration, du site, du mobile et d'Octave | 80 espaces de traduction | 34 | `babel/tvLocales.js` |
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

## Les règles à garder

- **Un espace de traduction neuf** : s'il sert à la TV, rien à faire ; retiré par
  `tvLocales.js`, l'essai `tvLocales.test.ts` refuse un fichier qui le nomme.
- **Une bibliothèque neuve qui s'appelle par réflexion ou par JNI** demande sa
  règle dans `proguard-rules.pro`. En doute : `-PtentacleNoR8=1` construit sans R8.
- **Une image se demande à sa taille à l'écran** (`imagePixels`) ; rien ne
  grossit au focus sur Android. Le relevé `[perf-img]` compare chaque image à son cadre.
- **Un texte ne se marque jamais `accessible`** : Android le rend focalisable
  (`READABLE`, essai `readable.test.ts`).
- **Une valeur posée d'un coup dans le rendu qui monte sa vue se perd** en léger :
  la vue naît à sa valeur finale (`isPosed`, `motion/motion.ts`).
