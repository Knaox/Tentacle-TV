# La cabine Android TV

Une commande pour voir et mesurer l'app d'un worktree sur Android TV, en
Release, sans attendre Gradle. Elle remplace, au quotidien, les longues
commandes de [BANC.md](BANC.md) (qui restent pour les passes complètes).

```bash
~/.cache/tentacle-test/tv-vagues/android.sh "<worktree>" <geste>[ <geste>…] [options]
```

Mode d'emploi complet : `android.md`, à côté du script. Le code vit ici, dans
`apps/tv/harness/android-perf/cabine/` ; `android/poser.sh <worktree>` le
recopie hors du dépôt, d'où toutes les sessions l'emploient.

## Comment elle va vite

- **L'app est déjà construite.** Le code natif a une empreinte
  (`build.mjs`, `nativeHash` : Kotlin, manifeste, patchs, versions, bibliothèques
  posées à la main) ; tant qu'elle ne change pas, on pose seulement le
  JavaScript du worktree dans l'APK Release, on aligne, on signe. Empreinte
  nouvelle : Gradle tourne une fois, puis l'APK est gardée (cinq au plus).
- **Construire se fait avant de prendre l'émulateur** : personne n'attend un paquet.
- **Ce qui peut rester allumé le reste** : l'émulateur, le faux serveur
  (nav-golden, celui du worktree qui passe) et son relais d'images.
- `--natif-de=<empreinte>` mesure un JavaScript neuf sur une app native déjà
  gardée, quand la file des compilations est longue.

## Ce qu'elle sait dire

| Geste | Rend |
|---|---|
| `"bas x5@400 ok photo:films"` | des photos après vos touches |
| `page:<nom>` | une visite toute faite (`pages.mjs`) |
| `focus-rangee`, `grille`… | images, fil d'interface, JS, mémoire (`lib/scenarios.mjs`) |
| `demarrage` | première image, accueil prêt |
| `modules` | chaque module JavaScript évalué au lancement, et son temps (`moduleTrace.mjs`) |
| `memoire` | au repos, après des tours, pendant un film, après dix films, sous pression (`memory.mjs`) |
| `scene:<préfixe>` | les scènes du banc UI |

`debug.tentacle.perf` à 2 relève en plus, à chaque repos, la taille décodée de
chaque image montée face à son cadre (`perf/ImageAudit.kt`, lignes `[perf-img]`).

## Pièges

- **Le premier passage du profil** (code PIN, barre, photo) est marqué fait
  dans la session du banc (`lib/startupDone.mjs`) : sans quoi le second
  lancement s'ouvre sur « Quelles bibliothèques dans votre barre ? » et tous
  les gestes se décalent.
- **Un Mac chargé fausse les temps** (accueil prêt de 1,5 à 40 s pour la même
  app, le 31/12). Se comparent toujours : les vues, les modules, les octets, la
  mémoire. Les temps, seulement en alternance et à charge voisine.
- **La garde des touches** est celle de BANC.md : rien n'est envoyé si l'app
  n'est pas au premier plan.
