# Livrer le bureau : le flux des mises à jour dans la CI — PROPOSITION pour `stable` et `beta`, APPLIQUÉ pour `dev`

Session `maj`, 14/11/2026 (§ 1 à 6), puis 03/12/2026 (§ 7 : le cran dev, écrit dans `desktop.yml`,
validé hors ligne, JAMAIS lancé). Damien : le niveau se pose « comme actuellement, mais fiable ».
Les § 1 à 6 décrivent un changement des workflows et de la page « Tentacle Deploy.html » qui
n'est **pas appliqué** : les crans test et store ne publient aucun flux, et le moteur de mise à
jour reste éteint dans leurs paquets. Seule la bibliothèque de décision est commitée
(`.github/scripts/lib/desktop-feed.mjs`, `desktop-feed-sign.mjs`, essais
`test/desktop-feed.test.mjs`), avec le binaire qui relit le flux par le code de l'app
(`tentacle-update-verify`).

## 1. Deux entrées de workflow, et rien d'autre

Dans `desktop.yml` (qui construit le bureau GPUI depuis le 29/11) :

| Entrée | Valeurs | Défaut | Sens |
|---|---|---|---|
| `level` | `normal` · `important` · `mandatory` (type `choice`) | `normal` | le niveau de la version livrée |
| `mandatory_below` | une version `X.Y.Z`, ou vide | vide | le plancher : en dessous, la mise à jour est obligatoire. **Vide = plancher inchangé** |

Pourquoi ces défauts : une entrée déclarée que la page n'envoie pas prend son défaut EN SILENCE —
il doit être sans conséquence (`normal`, plancher inchangé). Une entrée que le workflow ne déclare
pas fait refuser le déclenchement (422) : la page ne les envoie qu'au workflow du bureau Rust.

Deux entrées de plus, pour les gestes rares, toutes deux `false` par défaut : `lower_floor`
(baisser le plancher, refusé sans elle) et `feed_only` (§ 4).

**La page de déploiement** (hors dépôt ; son vocabulaire EST celui des entrées) : pour la
plateforme bureau, un choix à trois boutons « Normale / Importante / Obligatoire » (→ `level`),
un champ « Obligatoire sous la version… » (→ `mandatory_below`), et, quand `mandatory` ou un
plancher est choisi, un encart rouge qui dit ce qui va se passer (« les appareils sous X.Y.Z ne
pourront plus continuer sans installer ») et rappelle que la raison vient du changelog. Avant le
clic, comme pour le contrôle qualité : l'état du flux en service (version, niveau, plancher).

**La raison d'une obligatoire** : le bloc `### Sécurité` / `### Security` du bloc `## [X.Y.Z]` de
`changelogs/desktop.md`. Le pré-vol (`check-changelog.mjs`) l'exige AVANT le moindre build quand
`level=mandatory` ou qu'un plancher est relevé — une obligatoire sans raison ne part pas.

## 2. La décision, dans un script testé hors ligne

`lib/desktop-feed.mjs` › `deliveryManifest` reçoit : la version, le canal, `level`,
`mandatory_below`, le flux EN SERVICE (relu de `updates/desktop/<canal>.json`, enveloppe ouverte),
les cibles livrées par le run, les archives (adresse, SHA-256, taille), les notes, la raison,
l'heure. Elle rend le manifeste, ou la liste des refus. **Refusés, jamais publiés** :

- niveau absent ou inconnu ;
- plancher mal formé, au-dessus de la version livrée (tout le monde serait bloqué sans remède),
  ou plus bas que celui en service sans `lower_floor` ;
- `issuedAt` qui ne dépasse pas celui en service (les appareils refuseraient le flux, ou un
  rejeu redeviendrait possible) ; version qui recule ; canal qui change ;
- archive manquante, ou mal formée, pour une cible livrée ; clé d'archive que l'app ne connaît pas ;
- obligatoire (par le niveau ou par un plancher relevé) sans sa raison en français ET en anglais.

Elle REPORTE d'une livraison à l'autre : le plancher (si l'entrée est vide), `majorSince` (la
dernière importante : une normale qui suit garde la marque, et un appareil resté avant
l'importante est prévenu comme il faut), et ce que les boutiques servent.

## 3. Le déroulé du cran `store` — le flux part EN DERNIER

1. `prepare` (SHA figé, feu vert de `quality.yml`, hors `main` : build ou test seulement) : la
   décision est jouée À BLANC avec des archives fictives — un niveau, un plancher ou une raison
   refusés arrêtent le run avant le moindre build.
2. Builds par cible, **flux et clé publique compilés** (`TENTACLE_UPDATE_FEED`,
   `TENTACLE_UPDATE_PUBLIC_KEYS`, et `TENTACLE_UPDATE_MANAGED_BY` pour un paquet de boutique ou de
   gestionnaire de paquets). Un build de livraison SANS flux ni canal géré doit échouer (le pire
   cas : une app livrée qui ne saurait jamais qu'une version existe).
3. Signature et notarisation, archives, Release GitHub `desktop-vX.Y.Z` **publiée**. Windows : l'exécutable
   ET l'assistant signés et horodatés, contrôlés (`signtool verify /pa`) — une app livrée non signée
   n'exigerait plus aucun éditeur de ses mises à jour (`authenticode.rs`).
4. `feed` (job à part, `contents: write` pour lui seul, groupe de concurrence
   `desktop-feed-<canal>`) :
   a. relit le flux en service ; `deliveryManifest` avec les VRAIES empreintes ;
   b. signe (`signEnvelope`, secret `TENTACLE_UPDATE_SIGNING_KEY`, jamais dans le dépôt) ;
   c. **contrôle avant publication** : `tentacle-update-verify --feed … --keys …` — le flux relu
      par le code même de l'app — puis `reviewProblems` : version, niveau, plancher, date, raison,
      archives et boutiques comparés à la décision ; chaque archive RETÉLÉCHARGÉE depuis la
      Release, son SHA-256 et sa taille comparés ; avec `--current <version d'avant>`, la règle
      de l'app dit ce qu'un appareil en retard verra (`block` pour une obligatoire) — un écart
      avec le niveau demandé est un refus ;
   d. alors seulement : pousse `updates/desktop/<canal>.json` sur `main` (commit de la CI, fichier
      à ajouter à la liste des fichiers neutres de `quality-target.mjs`).

Cran `test` : le flux part sur le canal `beta` (`updates/desktop/beta.json`), que seules les apps
de test (compilées avec ce canal) lisent. Cran `build` : la décision est jouée, rien n'est signé.

## 4. Le geste « flux seul »

Relever le niveau ou le plancher d'une version DÉJÀ livrée, sans rien reconstruire (une faille
découverte après coup) : entrée `feed_only: true`, avec `level` et/ou `mandatory_below`.
`feedOnlyManifest` reprend le manifeste en service (archives et notes inchangées), exige la
raison, refuse un niveau ou un plancher qui baisse sans demande explicite, puis les étapes 4.b à
4.d. Pas de build, pas de tag, pas de bump.

## 5. Les boutiques

Une app de boutique ne se remplace pas : son bouton ouvre la fiche. Pour qu'une obligatoire ne
bloque JAMAIS une app pendant un examen, l'entrée `stores.<boutique>` n'entre au flux que
lorsque la boutique SERT la version : c'est le veilleur `store-watch.yml` (il sait déjà quand le
Mac App Store et le Microsoft Store servent une version) qui appellerait `storeServingManifest`
puis les étapes 4.b à 4.d. Tant que l'entrée manque ou sert une version qui ne lève pas le
blocage, l'app de boutique n'est pas bloquée.

## 5 bis. Deux paquets macOS, une archive chacun (session `paquet`, 15/11)

Le bureau Rust se livre en DEUX paquets macOS, pas un universel : `macos-arm64` (Vulkan → MoltenVK,
HDR) et `macos-x86_64` (OpenGL, SDR, ni Vulkan ni MoltenVK — `macos/A-TESTER-MAC-INTEL.md`). Leurs
chaînes de lecture diffèrent (un universel embarquerait MoltenVK et le chargeur Vulkan pour rien
sur Intel, et doublerait le téléchargement de chacun). Les clés d'archive existent déjà
(`desktop-feed.mjs`) ; le job macOS du workflow construirait les deux sur le MÊME runner Apple
Silicon (`TENTACLE_ARCH=x86_64 packaging/macos/package.sh`, cible Rust `x86_64-apple-darwin`,
chaîne `packaging/macos/deps/mac-x86_64.sh` mise en cache par son empreinte), sans runner Intel.
Un paquet Intel ouvert par Rosetta sur Apple Silicon demande `macos-arm64` à sa mise à jour
(`tentacle-updater` › `machine_arch`) : il redevient natif de lui-même.

## 6. Ce qui reste à décider (Damien)

- **L'adresse du flux**, compilée À VIE dans chaque app livrée. Proposé :
  `https://raw.githubusercontent.com/<dépôt public>/main/updates/desktop/stable.json`.
- **La clé** : une paire ed25519 dédiée (identifiant proposé `tentacle-2026`), la privée en secret
  de la CI, la publique compilée ; prévoir d'en compiler DEUX dès la première livraison (la
  seconde, de secours, gardée hors ligne) : une clé perdue sans relève = plus aucune mise à jour.
- **Les canaux** par système (Developer ID ou Mac App Store, Microsoft Store ou zip, AppImage et
  paquets) : les trois comportements sont codés, le choix se fait à la compilation. Choix PAR
  DÉFAUT posé (réversible) : hors boutique partout, flux `updates/desktop/<canal>.json` du dépôt
  public — `packaging/update-defaults.env` (aucune clé : moteur éteint).
- **Aucune clé réelle n'a été créée** (gestes : `MISE-A-JOUR.md`, « La clé ») ; la clé de test du
  banc vit hors dépôt (`<banc>/keys/test.pem`, créée par `update-bench/feed.mjs`) et n'est acceptée
  que face à un flux en boucle locale.

## 7. Le cran `dev` — APPLIQUÉ dans `desktop.yml` (03/12), jamais lancé

« Tester réellement les mises à jour, de A à Z » : un paquet de développement part sur TestFlight ET
sur Linux (ou sur Linux seul : `targets: linux`) ; la VERSION ne change pas, le NUMÉRO DE BUILD monte,
et l'app Linux de dev installée reprend ce build.

| | cran `dev` |
|---|---|
| D'où | n'importe quelle branche — `dev` en premier lieu (`gh workflow run desktop.yml --ref dev -f channel=dev [-f targets=linux]`) |
| Version | inchangée : entrée `version` REFUSÉE ; ni bump, ni tag `desktop-v*`, ni `updates/store-versions.json`, ni « latest » |
| Build | celui de `prepare` (minutes depuis le 2024-01-01) : CFBundleVersion de macOS, et COMPILÉ dans l'app Linux (`TENTACLE_PACKAGE_BUILD`) |
| macOS | TestFlight, comme au cran test (aucune version App Store ouverte) |
| Windows | l'artefact MSIX |
| Linux | AppImage compilée sur le canal `dev` → Release roulante `desktop-dev` → flux `dev.json` signé, EN DERNIER |
| Jamais | `stable`, `beta`, `main`, une Release `desktop-vX.Y.Z` |

**Où vit le flux dev — choix par défaut, à confirmer.** Un asset de la Release ROULANTE `desktop-dev`
(pré-version, créée une fois, jamais « latest ») :
`https://github.com/Knaox/Tentacle-TV/releases/download/desktop-dev/dev.json`. Écartés : un fichier
poussé sur `main` (un commit de la CI à chaque paquet de dev, poussé depuis la branche `dev`, et le
cache de 5 min de raw.githubusercontent.com) ; une branche à part (un droit d'écriture de plus, le
même cache) ; une Release par build (un tag et une Release de plus à chaque essai). L'adresse est
COMPILÉE dans chaque paquet de dev : la changer demande de réinstaller une fois le paquet à la main.

**Le déroulé** (`prepare`, puis `linux`, puis `dev-feed`) :

1. `prepare` — « version » vide exigée ; feu vert de `quality.yml` ; **pré-vol du flux** si Linux est
   visé : la clé (secret `TENTACLE_UPDATE_SIGNING_KEY`, variable `TENTACLE_UPDATE_PUBLIC_KEYS`, qui
   doivent aller ensemble) — absente, refus AVANT le moindre build. L'AppImage, elle, est toujours
   produite (`linux/package.sh` épingle `appimagetool` et le runtime par SHA-256). Notes : seul le bloc « mac » du changelog est exigé
   (TestFlight « À tester ») ; Linux dit son commit, pas un changelog.
2. `linux` — l'AppImage se compile avec l'adresse du flux, le canal `dev`, les clés publiques et le
   build ; aucune Release `desktop-vX.Y.Z` au cran dev.
3. `dev-feed` (sa file `desktop-feed-dev`, `contents: write` pour lui seul) : le paquet doit DIRE le
   build et le canal attendus (`build-info.json`) ; le flux en service est relu par sa signature ;
   `deliveryManifest` (canal dev : build obligatoire et strictement croissant) ; signature ; le flux
   relu par le code de l'app (`tentacle-update-verify --current-build <build d'avant>` : la règle
   doit rendre « propose » pour « version+build ») ; l'AppImage posée sous un nom qui porte son build,
   RETÉLÉCHARGÉE, empreinte et taille comparées ; alors seulement `dev.json` est remplacé ; les
   paquets au-delà des trois derniers builds sont retirés.
4. `sources` : l'offre de sources suit le paquet Linux (`sources-desktop-dev`, remplacée).

**La page « Tentacle Deploy.html »** (hors dépôt, à retoucher par Damien) : pour `desktop.yml`
SEULEMENT, ajouter `dev` aux valeurs de `channel` ; au cran dev, ne pas envoyer `version` (ou vide) ;
`promote` et `jellyfin_direct` gardent leurs défauts ; `targets` : `all`, ou `linux` pour Linux seul.
`mobile.yml`, `tv.yml` et `webos.yml` ne déclarent pas `dev` : l'y envoyer serait un 422.

**À savoir** : TestFlight refuse un build pour une version DÉJÀ en vente (le train est fermé) — le
cran dev ne monte sur TestFlight que tant que `versions.json` → `desktop` est en avance sur l'App
Store, exactement comme le cran test. Un run de dev lancé pendant qu'un autre publie attend son tour.
