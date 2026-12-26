# Le kit mobile

Les pièces de toute l'app, d'après la maquette « Mue ». Un écran importe de `@/kit`, jamais d'un fichier d'ici ; ce qui se déplace (pile, feuilles, barre, gestes) vient de `kit/motion`,
`kit/navigation` et `kit/shell`. Tout se voit dans la galerie : `/dev/kit`.

## La peau
- Les couleurs arrivent du moteur (`appearance.looks`), prêtes en sRGB. **Rien ne se calcule ici** : `faceOfLook` nomme, `mix.ts` mêle.
- Un `SkinProvider` par écran. Il crée UNE fois un style animé par rôle (`skinStyles.ts`) ; toutes les vues de l'écran partagent ces styles. Changer de peau pose une couleur par rôle sur toutes
  les vues à la fois, sur le fil d'interface : aucun rendu React, et une vue de plus ne coûte aucun crochet.
- `styles.fill.bg1` se pose sur un composant ANIMÉ, en dernier dans `style`. Une vue ordinaire l'ignore, sans le dire.
- Une encre se choisit par `tone`, et changer de `tone` remonte le texte : Reanimated ne reprend pas la couleur d'un style animé donné après coup.
- Une peau porte ses deux palettes. `DarkSkin` lit la sombre dans une page claire : une scène, une affiche plein cadre.
- `followLooks` (`lookChain.ts`) : demander, prêter les pixels qui manquent, redemander ; l'écran garde ses couleurs 450 ms au plus en attendant. `setLookSource` branche le moteur, une fois.

Pièges déjà payés :
- pas de clé calculée dans l'objet d'un style animé (`{ [prop]: x }`) : Reanimated n'emporte pas la variable, et l'app tombe ;
- un worklet n'emporte jamais un objet que React écrit ensuite : prendre ses champs un à un ;
- `minimumFontScale` n'est pas tenu par iOS : un libellé réduit devient illisible. Un bouton qui ne tient plus passe à la ligne (`ButtonRow`).

- la vue d'`expo-linear-gradient` ne reçoit rien de Reanimated sur Android : un dégradé dont les couleurs changent passe par `gradientOf` (`theme/gradient.ts`), jamais par elle directement ;
- une largeur mesurée par React et lue par un style animé arrive parfois avant que la vue soit connue du fil d'interface : la garder dans une valeur partagée, et la vue toujours montée ;
- un worklet passé à un crochet sous un autre nom (`const useX = useAnimatedStyle`) porte `"worklet"` écrit à la main ;
- ce qui se monte en cours de route prend la couleur d'ARRIVÉE (`rest`) : la noter pendant le rendu, pas dans un effet ;
- la prop d'une vue native qui ne s'anime pas (texte grisé d'un champ) : `useSettledColor`.

## Le texte et les icônes
- `scripts/build_kit_fonts.py` écrit les polices, les icônes et la largeur des lettres. Rien de ce qu'il écrit ne se retouche à la main ; il rend le même fichier au bit près.
- Une icône est une LETTRE de `TentacleIcons.ttf` : une vue, une couleur animée. Une icône neuve se pose dans le kit du bureau (`tentacle-gpui-kit/assets/icons`), puis le script.
- `GiantTitle` calcule sa taille de la largeur des lettres : ni mesure à l'écran, ni second rendu. Chaque ligne est un texte à part, dans une boîte plus haute que l'interligne : un « É » ne se coupe pas.
- Les titres géants ne suivent pas la taille de texte du système (ils remplissent déjà la largeur) ; tout le reste la suit, jusqu'à 1,35.

## Les images
Une pièce qui porte `origin="media:<id>"` désigne son image : l'écran qu'elle ouvre part d'elle et y revient (`kit/navigation/Origin`). `Picture` s'en entoure toute seule ; ne pas ajouter d'`<Origin>`
autour d'une pièce du kit. Une feuille garde la peau de l'écran qui l'ouvre par `useSkinBridge()`.

## Le verre
`Glass` est un FOND, posé en premier. Celui d'Apple sur iOS 26, un flou teinté ailleurs, un aplat si le système réduit la transparence : mêmes dimensions. Jamais de verre sur du verre, jamais un
verre caché : une pièce qui disparaît se démonte.

## La galerie
Développement, et builds construites avec `EXPO_PUBLIC_TENTACLE_GALLERY=1` ET un cache Metro vide (`--reset-cache` : le drapeau s'écrit dans le code à la construction). Dans une app livrée, ni la
page, ni ses images, ni ses textes n'existent (`kitBoundaries.test.ts`). La page « Cas extrêmes » montre le pire de chaque pièce : une pièce nouvelle y entre aussi.
