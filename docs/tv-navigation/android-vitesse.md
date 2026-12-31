# Android TV : ce que coûte un pas du focus (31/12/2026)

Suite d'[android-focus.md](android-focus.md) (la cadence, le suivi) et
d'[android-perf.md](android-perf.md) (le mode de mesure). Le but : flèche tenue ou
appuis pressés, dans tous les sens, la page suit la télécommande sans image perdue
visible, sans carte vide, sans focus en retard, sans arrêt net — y compris sur une
télé à 2 Go.

## La règle

**Un pas du focus ne coûte que deux cartes, et ni React ni Reanimated.** Tout ce qui
accompagne le focus attend qu'il se POSE (tv-core `focus/focusRest`, 180 ms ; une carte
s'ouvre à 260 ms) : la carte qui s'ouvre, l'affiche grise qui reprend ses couleurs, la
préparation des bandes-annonces et des fonds voisins, la tête d'un mur.

| Ce qui bouge | Avant | Maintenant |
|---|---|---|
| Le cadre blanc | un état React, une vue et un ressort par carte | tracé par la vue de l'image, dans l'image même où le focus arrive (`TentacleFocusFace`, `FocusRings`) |
| Les cartes passées, celles que la carte ouverte pousse | trois styles et quatre valeurs Reanimated PAR carte | un animateur par rangée (`OpenRowMotion`), les cartes à l'écran seulement |
| Ce qui passe sous la barre | un évènement de défilement par image, un style par carte | posé par la piste avant chaque image (`UnderRailFade`) |
| La suite d'une rangée | huit cartes montées d'un coup, gardées toutes | les vues se RECYCLENT (tv-core `cards/rowSlots`) : trois vues changent de titre tous les trois pas, hors de l'écran |
| La rangée suivante d'une bibliothèque | une rangée entière montée à chaque pas (90 composants, 29 vues), une autre jetée | sept rangées qui se RECYCLENT (tv-core `cards/pageSlots`, `GroupRowsWindow`), vides puis remplies (`ghostCards`) |
| Les cartes d'une page de titres de plus | toute la rangée reconstruite | les titres neufs seulement (`cards/cardModelCache`) ; une rangée traversée ne construit que sa tête (`useRowHead`) |
| La ligne suivante d'un mur d'affiches | montée d'après le défilement, donc après lui | sept lignes recyclées qui suivent le FOCUS (`WallSlots`), trois prêtes au-delà |
| Les épisodes d'une saison | une liste virtualisée, en retard sur la flèche | les mêmes places recyclées (`EpisodeSlots`) |
| L'image d'une vue recyclée | démontée, remontée | la même vue, une autre adresse (Fresco l'efface de lui-même) |
| La fin d'une course | arrêt net, à pleine vitesse | elle se pose (tv-core `burstLands`) |
| Le bout d'une rangée, flèche tenue | toute la fenêtre parcourue à chaque pas | retenu 300 ms (`DeadEnd`) |

Apple TV : rien ne change. L'aiguillage est `redesign/focus/nativeRing` (`NATIVE_RING` : la
vue native existe, et le profil ne « voyage » pas) ; les pistes ont deux fichiers,
`OpenTrack(.android)` et `MediaTrack(.android)`.

## À savoir avant d'y toucher

- **Une carte se reconnaît à sa PLACE** (son bord gauche dans la piste), jamais à son rang
  d'enfant : les vues se recyclent. Ses clés de focus suivent le rang, comme avant.
- **Une vue recyclée qui a le focus** (Retour vers la première carte, une liste neuve) : la
  piste le voit avant l'image et repose la rangée sur elle (`TentacleCullTrack.followMovedFocus`).
- **Une rangée recyclée change de GROUPE en vivant** : rien de ce qu'elle retient d'un rendu
  à l'autre ne parle du groupe d'avant (`useOwnTitles`, `useRowSlots(rowKey…)`, `retire`).
- **Des vues recyclées gardent l'ORDRE de leurs places**, seule leur position change : mises
  dans l'ordre des rangs, React les déplace d'un parent à l'autre au retour vers le haut, et
  la vue focalisée, retirée puis remise, perd le focus.
- **Jamais une vue verrouillée (`tvFocusable: false`) sous un guide qui la vise** : un guide
  essaie sa destination, puis ses parents, donc lui-même ; si elle se refuse, il boucle et
  l'app tombe (`StackOverflowError`, « Filtrer » puis un critère). `focusLocks` prévient les
  guides d'entrée avant de verrouiller (`onFocusLock`), et leur vue Android se commande
  (`entryGuideView`) : react-native-tvos perd la `ref` de `TVFocusGuideView`. Les affiches
  fantômes prennent donc le focus, sans rien ouvrir.
- **`accessible` rend une vue focalisable** sur Android : un texte se dit par `SPOKEN`
  (`redesign/text/spoken`), sinon DROITE au bout d'une rangée va sur le titre de la carte.
- **Une carte ne sait pas qu'elle a le focus** : `useCardFocused` rend toujours faux, sauf si
  elle le demande (`rested`), et seulement une fois le focus posé. Une carte qui doit changer
  de dessin au focus passe par là, jamais par un état à elle.
- **`FocusFace` est le premier enfant de sa cible** : l'appui (OK enfoncé) ne lui arrive que
  de là. Le focus, lui, la trouve à n'importe quelle profondeur.
- **Une `ScrollView` que personne n'écoute** envoie quand même un évènement par image au
  JavaScript : `scrollEventThrottle={SILENT_SCROLL_MS}`.
- **Toute nouvelle préparation au focus** (requête, image à charger) passe par `useFocusRest`.

## Relevé du 31/12 (émulateur Android 12, 2 Go, niveau léger, Release)

| Geste | Composants React par pas | Vues créées par pas | Images dessinées | Fil d'affichage bloqué |
|---|---|---|---|---|
| Accueil tenu | 52 → 18 | 11 → 7 | 112 → 187 | 15 → 0 |
| Rangée tenue | 86 → 21 | 14 → 1,5 | 383 → 634 | 73 → 6 |
| Bibliothèque de 1 200 films tenue | 124 → 87 | 28 → 5 | 251 → 313 | 41 → 0 |
| Mur par couleur tenu | 101 → 114 (il va plus loin) | 11 → 2 | 87 → 481 | 169 → 8 |
| « Pour vous » tenu | 120 → 52 | 20 → 7,5 | 159 → 235 | 30 → 0 |
| Carte qui s'ouvre | 318 → 176 | 63 → 38 | 71 → 151 | 51 → 0 |

Par pas : rapporté au nombre de pas prévu du geste. Le Mac était plus chargé pour l'« avant »
(16 à 37, contre 6 à 14) : les images et les blocages en sont avantagés, pas les deux premières
colonnes. Fiche, barre et recherche : à peu près inchangées.

## Mesurer

```bash
W="$PWD"   # le worktree
~/.cache/tentacle-test/tv-vagues/android.sh "$W" v-rangee v-bibliotheque --gestes=apps/tv/harness/android-burst/gestes.mjs
~/.cache/tentacle-test/tv-vagues/android.sh "$W" --avec node apps/tv/harness/android-burst/jsHot.mjs v-rangee
```

Les gestes tiennent la flèche ou pressent vite (`harness/android-burst/gestes.mjs`) ; la
grande bibliothèque est le jeu `vitesse/grande-bibliotheque` (1 200 films). `jsHot.mjs` dit
où passe le temps du fil JavaScript, fonction par fonction, en Release.
