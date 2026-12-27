# Les vues des extensions — le contrat d'interface déclaratif (v1)

Capacité serveur **`plugins.views`** (1.50.0). Source du contrat : `packages/shared/src/plugins/views/`
(types et lecteurs, recopiés dans `apps/backend/src/plugins/views/`) ; le moteur Rust lit À L'IDENTIQUE
(`core/crates/tentacle-core/src/extensions/views/`, parité `core/parity/extensions/view*.cases.json`).
Exemples complets : `packages/shared/src/plugins/views/testing/viewFixtures.ts`.

Une extension ne livre plus de code d'interface aux apps de la refonte (web et bureau Dioxus, mobile et TV
React Native) : elle **sert des schémas**, l'app les dessine avec son système de design. Aucune iframe, aucune
WebView, aucun code tiers chez un client. Le bundle d'aujourd'hui (`entry`) reste pour les clients déjà livrés ;
une app qui sait dessiner les vues ne le charge plus.

## 1. Le manifeste

```json
"views": {
  "contract": 1,
  "pages": [
    { "nav": "/music/requests", "view": "/views/requests" },
    { "nav": "/admin/plugins/sillon", "view": "/views/admin" }
  ],
  "imageHosts": ["image.tmdb.org"],
  "generation": "/sync/state"
}
```

- `nav` = le `path` d'une entrée `navItems` : la page garde ses règles (admin, extension configurée, place dans
  la navigation). Une page que la navigation ne montre pas à ce compte n'a pas de vue.
- `view` = une route de l'extension (`^\/[A-Za-z0-9_\-/]{1,100}$`, sans `//`).
- `imageHosts` : les seuls hôtes `https` d'où une vue tire des images (minuscules, sans joker, 10 au plus).
- `generation` (facultatif) : une route bon marché qui rend `{ "generation": … }`. L'app la relit toutes les
  10 s tant qu'une vue de l'extension est à l'écran ; la valeur change → toutes ses vues ouvertes se relisent.
- `/api/plugins/active` rend ce bloc, lu et filtré, sous `views` (avec la capacité seulement).

### Hors de ses pages : les emplacements et le compteur (additif, 24/12/2026)

Une extension DÉCLARE les lieux de l'app où elle a quelque chose à dire ; l'app demande la vue et la pose là. Il faut un
serveur qui lit ces champs (après la 1.52) : un serveur d'avant les retire du bloc `views`, une app ou une extension
d'avant les ignorent — rien ne change pour eux.

```json
"views": {
  "contract": 1,
  "pages": [{ "nav": "/recettes", "view": "/views/hub", "badge": "/views/badge" }],
  "slots": [
    { "place": "home", "view": "/views/slot/home" },
    { "place": "title", "view": "/views/slot/title" },
    { "place": "search", "view": "/views/slot/search" }
  ]
}
```

| `place` | Où | Ce que la vue reçoit en plus |
|---|---|---|
| `home` | sur l'accueil, avec ses rangées | — |
| `title` | sur la fiche d'un titre | `title` (« movie:603 », « tv:1399 »), `item` (son identifiant Jellyfin) |
| `search` | sous les résultats d'une recherche | `q` |

- Un emplacement par lieu (le premier gagne). La vue est un document ordinaire ; l'app n'en montre ni le `title`, ni
  le `subtitle`, ni la `toolbar` : ce sont ses sections qui portent les titres.
- **Rien à dire ? Répondez 404** (ou un corps vide) : l'emplacement ne prend aucune place, ni squelette ni erreur.
- L'emplacement `home` est une RANGÉE de l'accueil comme les autres (au compte dès le serveur 1.60, capacité
  `home.extensionRows`) : le
  compte la montre ou non et la déplace dans Réglages › Accueil et découverte. Elle y porte le `title` de la vue, puis le
  nom de l'extension (« Mes recettes — Recettes ») ; son nom seul quand la vue n'a rien à dire. Jamais réglée, elle vient
  après toutes les autres. Sa place vit dans le document `home-layout`, à part des rangées (`extensionRows`) ; face à un
  serveur d'avant, le bureau la garde sur l'appareil.
- `badge` d'une page : une route bon marché, relue chaque minute, qui rend `{ "badge": { "label": "3" } }` ou
  `{ "badge": null }` — le compteur au bout de sa ligne dans la navigation.

## 2. Une vue

`GET /api/plugins/<id><view>?<état…>&lang=fr&client=web&tz=Europe%2FParis&screen=wide&contract=1&origin=…`,
en-tête `X-Tentacle-View: <id>`. L'APP pose `lang` (fr | en), `client` (web | desktop | mobile | tv), `tz`
(fuseau IANA : le jour LOCAL d'une diffusion se calcule chez vous), `screen` (phone | wide), `contract`, `origin`
(l'adresse du serveur Tentacle telle que l'app la joint, `https://tentacle.exemple` : une adresse à copier, un
webhook à donner — le serveur ne la connaît pas toujours lui-même), et `fresh=1` quand la relecture SUIT un geste de
l'utilisateur (un `call` abouti, un geste d'app sur un titre, « Actualiser ») : ne servez pas alors une copie gardée.
`fresh` n'est jamais posé par une relecture de fond (`refreshMs`, génération).

```json
{ "contract": 1, "title": "Mes demandes", "subtitle": null,
  "state": { "status": "pending" }, "refreshMs": 10000,
  "toolbar": [ <geste>… ], "body": [ <nœud>… ],
  "open": { "path": "/views/title", "params": { "title": "movie:603" }, "as": "sheet" } }
```

- Les mots viennent de l'extension, **déjà dans la langue** demandée ; du texte NU (jamais de HTML). Sur
  `client=mobile` ou `tv`, jamais « téléchargement / télécharger / download » dans un texte.
- `state` : l'état de la vue (onglet, filtres, période…), renvoyé en paramètres à chaque relecture. Un onglet,
  un filtre, une période de calendrier changent UNE clé et relisent la vue ; l'app garde la vue affichée
  pendant l'attente (pas de clignotement). Les clés réservées (`lang`, `client`, `tz`, `screen`, `contract`, `origin`,
  `fresh`) sont ignorées. Valeurs en texte : multi-choix et plage joints par des virgules, interrupteur `1` ou vide.
- `width` (facultatif) : `narrow` | `medium` | `wide` — en FEUILLE, 448 / 768 / 1 024 de large (défaut 1 024 : une
  fiche) ; en PAGE, une colonne centrée (étroite, moyenne) ou toute la largeur (défaut).
- `refreshMs` : relire la vue après N ms (2 000 à 3 600 000) tant qu'elle est à l'écran — chaque réponse dit
  la suivante (4 s pendant une arrivée, 60 s au repos…).
- `open` (facultatif) : une vue de l'extension à ouvrir À L'ARRIVÉE de la page, une fois — un LIEN PROFOND (l'app
  ouvre `/discover?media=movie:603` : la page reçoit `media` en paramètre et rend le hub AVEC `open` vers la fiche).
  En feuille par défaut (`as: "page"` l'empile). Jamais rejouée par une relecture, un `refreshMs` ni un changement
  d'état ; ne renvoyez pas la clé d'arrivée dans `state`. Une app d'avant l'ignore : elle montre la page.
- Refusé (rien n'est dessiné) : `contract` ≠ 1, titre vide, corps vide. Un nœud, un geste, un champ qui ne
  se lit pas disparaît seul ; un formulaire à qui il manque un champ disparaît en entier.

### Une vue rapide

Ce que l'app et le serveur font d'office, et ce que l'extension y gagne à savoir :

- **Déjà vue, elle est là tout de suite.** Le bureau garde la dernière réponse de chaque vue sur l'appareil (par compte et
  par serveur, 48 vues et 8 Mio au plus, quatorze jours), la montre entière à l'ouverture, puis la remplace par la réponse
  fraîche. N'y vont jamais : la page d'administration d'une extension et ses sous-pages, une vue où l'on a tapé (un champ
  `search` ou `text` d'un filtre rempli), l'emplacement `search`. La déconnexion efface tout.
- **Lue d'avance.** Une vue peut être demandée avant d'être ouverte : la page d'une entrée visée, un onglet, un élément
  dont le geste `open` ouvre une vue, et, une fois par lancement, les pages que la navigation montre. Un GET de vue ne
  doit donc rien changer chez vous, ni compter une visite.
- **Une fiche s'ouvre avant sa vue.** L'app sème la feuille avec ce que l'élément cliqué disait (`title`, `image`,
  `backdrop`, `rating`, l'année au bout du `subtitle`, son résumé par le contrat `titles`) quand sa vue s'ouvre sur un
  `header` à `backdrop`. Donnez un `backdrop` à vos cases : la fiche s'ouvre sur son image.
  Le résumé s'y lit déjà : dites-le mot pour mot en texte `body`, dans la première section, une ligne `caption` au plus
  avant lui ; il reste alors à sa place quand votre vue arrive, et seul le neuf paraît.
- **Partielle plutôt que tardive.** Répondez avec ce que vous avez, et `refreshMs: 2000` : l'app relit et complète. Ce qui
  vient ensuite se pose mieux au pied de la vue qu'en son milieu.
- **`ETag`** : le serveur Tentacle donne une empreinte à chaque vue, et répond 304 à l'app qui relit la même. Rien à faire,
  sauf éviter ce qui change sans rien dire (un horodatage à la seconde). Une extension isolée peut poser la sienne.

## 3. Les nœuds (`kind`, liste fermée)

| `kind` | Champs |
|---|---|
| `text` | `text` (paragraphes, 4 000), `style` body/caption/title/heading, `tone`, `clamp` (lignes avant « Lire la suite », 1 à 20) |
| `section` | `title`, `subtitle` (une phrase d'introduction, 300), `collapsed` (repliable si booléen), `actions` (4), `children`, `icon` (devant le titre), `look` (facultatif, 29/11 : `settings` = les LIGNES GROUPÉES des Réglages — ses `list` en un panneau à séparateurs, tuile d'icône, `badges` en pastilles à point à droite, `controls` qui s'enregistrent seuls, chevron d'une ligne à `open` ; `subtitle` sous le groupe ; `card` = une CARTE bordée, titre, phrase puis ses enfants ; absent du fil s'il n'est pas posé) |
| `columns` | `children` (1 à 4, empilés sur un écran étroit), `aside` (vrai : la DERNIÈRE colonne est une colonne de côté, plus étroite, ses sections en panneaux — la fiche d'un titre ; absent : colonnes égales) |
| `header` | `eyebrow` (le surtitre, 60 : « Meilleur résultat », « Film · 1999 · 2 h 16 »), `title`, `subtitle`, `image` (affiche), `backdrop`, `meta` (8), `text`, `badges`, `logos`, `subject`, `open` (toute la bannière cliquable), `actions` (6), `icon` (facultatif, 29/11 : sans `image` ni `backdrop`, l'en-tête d'ADMINISTRATION en carte, tuile de marque ; absent du fil s'il n'est pas posé) |
| `tabs` | `param` (clé d'état), `style` tabs/segmented/pills (`pills` : des PASTILLES séparées — les états d'une liste et leur compte ; une app d'avant les dessine en onglets), `selected`, `tabs` [{ `value`, `label`, `badge`, `icon` (devant le libellé) }] (2 à 12), `sticky` (vrai : la barre reste accrochée en haut de la page au défilement), `align` (`end` : poussée au BOUT de sa rangée d'outils) |
| `list` | `total`, `items` [ligne] (200 par page), `empty`, `more`, `select`, `thumb` (la forme des vignettes : `square` par défaut — une pochette —, `poster` — une affiche 2:3 —, `round` — une personne) |
| `grid` | `layout` poster/landscape/square/round, `row` (une rangée horizontale), `total`, `items` [case], `empty`, `more`, `select`, `seeAll` |
| `carousel` | `slides` [{ `id`, `eyebrow` (le surtitre, 60 : « Tendance cette semaine »), `title`, `subtitle`, `text`, `backdrop`, `poster`, `badges`, `subject`, `open`, `actions` (3) }] (10) |
| `calendar` | `mode` month/week/agenda, `param` (clé d'état), `value` (la période, nommée par vous : « 2026-11 », « 2026-W46 »), `title` (« Semaine du 9 novembre »), `prev`, `next`, `today` (périodes voisines), `events` (500) |
| `rating` | **curseur de note** : `label`, `value`, `min` (0,5), `max` (10), `step` (0,5 : demi-étoiles), `submit` (un `call`, reçoit `value`), `clear` |
| `form` | `id`, `fields` (1 à 12), `submit` (un `call`, reçoit les valeurs), `secondary` (3 ; « Tester » : un `call` `after: none`) |
| `filters` | `sections` [{ `title`, `summary`, `collapsed`, `fields` }] (12), `resultCount` (« Voir N résultats »), `live` (vrai : chaque changement relit ; faux : un bouton applique), `align` (`end` : au BOUT de sa rangée d'outils) |
| `table` | `columns` [{ `key`, `label`, `align` start/end }] (8), `rows` [{ `id`, `cells` (une par colonne : texte, ou { `text`, `badge`, `control` }), `open`, `actions` (3) }], `empty` |
| `notice` | `tone`, `title`, `text`, `actions` (3) |
| `stats` | `items` [{ `label`, `value`, `hint`, `tone` }] (8) |
| `facts` | `rows` [{ `label`, `value`, `tone` }] (30) |
| `progress` | `value` (0 à 1, ou `null`), `label`, `tone`, `etaSec` + `at` |
| `steps` | `items` [{ `title`, `state` done/current/todo/error, `text`, `children` }] (12) |
| `code` | `text`, `copy` (bouton « Copier ») |
| `image` | `image`, `caption` |
| `actions` | `items` (6 gestes), `style` (`buttons` par défaut ; `tiles` : des TUILES qui se partagent la largeur — icône, libellé, chevron : les entrées d'un hub) |
| `empty` | `icon`, `title`, `text`, `action` (à plat, ou dans `empty` : la forme que la lecture renvoie) |
| `divider` | — |

Six niveaux d'imbrication, 1 500 nœuds en tout (éléments des collections compris).

### Les outils ajoutés le 24/12/2026 — tous FACULTATIFS

Aucun n'est obligatoire et aucun ne remplace un champ d'avant : posés, une app récente s'en sert ; absents ou lus par une
app d'avant, la vue est exactement celle d'hier. Un exemple entier, qui ne parle pas de films : la galerie
(`apps/desktop/crates/tentacle-gpui-extensions/gallery/recettes.json`).

| Champ | Sur | Ce que l'app en fait |
|---|---|---|
| `reveal` (0 à 1) | une ligne (`list`), une case (`grid`) | l'image **reprend ses couleurs** : grise à 0, entière à 1, un trait vif à la frontière. Avec un `progress` qui avance (`etaSec`, `at`), la couleur monte seule |
| `look: "wall"` | `list` | la liste devient un **mur d'images** ; tout ce que la ligne sait faire reste (action, menu, sélection, détail). `"rows"` force les lignes. Absent : un mur si des affiches avancent |
| `journey` | une ligne, un `header` | un **parcours** en ruban d'étapes : `{ "steps": [{ "label": "En route", "state": "current" }, …], "hint": "Arrive vers 21 h 40" }` (2 à 6 étapes ; états `done` `current` `todo` `error`) |
| `logo` (image) | un `header`, une diapositive | le **logo** du titre à la place du titre écrit, réglé à sa surface et toujours lisible ; s'il manque ou tarde, le titre s'écrit |
| `backdrop` (image) | un évènement de `calendar` | l'image 16:9 qu'une colonne de semaine montre |
| `look: "chips"` | `filters` à sections titrées | une **puce par section**, son résumé dedans, qui s'ouvre sur ses champs ; « Effacer » les retire toutes |

```json
{ "kind": "list", "thumb": "poster", "look": "wall", "items": [
  { "id": "7", "title": "Pain au levain", "image": "/photos/7.jpg", "reveal": 0.4,
    "progress": { "value": 0.4, "etaSec": 5400, "at": 1798080000000 },
    "journey": { "steps": [{ "label": "Pétri", "state": "done" }, { "label": "Lève", "state": "current" },
                           { "label": "Cuit", "state": "todo" }], "hint": "Prêt vers 18 h" } } ] }
```

- **Ligne** (`list`) : `id`, `title`, `subtitle`, `text` (une phrase en paragraphes, 600 : où en est la demande), `image`, `icon`, `badges` (4), `meta` (6), `logos` (6),
  `progress`, `subject`, `open`, `primary` (l'action en tête), `actions` (6, le menu « ⋯ »), `controls` (4 champs
  toggle/select/number/text, chacun avec `change` : un `call` qui enregistre aussitôt), `detail` (des nœuds :
  le détail DÉPLIABLE — saisons d'une demande).
- **Case** (`grid`) : `id`, `title`, `subtitle`, `image`, `backdrop` (le fond 16:9 du titre : la mini-carte de son aperçu s'y pose), `badges`, `band` ({ `label`, `tone`, `value`, `icon` } : le
  bandeau d'état, son avancement et son icône), `lines` (3 : « Au cinéma », « Il manque 2 saisons »), `logos`, `progress`,
  `rating` (0 à 10), `subject`, `open`, `primary`, `actions` (le plateau au survol, la feuille à l'appui long).
- **`subject`** (« movie:603 ») : le titre TMDB que montre l'élément. L'app y joue l'**aperçu de la
  bande-annonce** (sa machine, au survol ou au focus) et y pose SES marques (note, Ma liste, j'aime).
- **Évènement** (`calendar`) : `id`, `date` « AAAA-MM-JJ » (local), `time` « HH:MM » (local), `title`,
  `subtitle`, `image`, `tone` (le filet d'état), `badges`, `logos`, `subject`, `open`.
- **Sélection** (`select` : { `actions` }, 4 `call`) : l'app offre le mode sélection et sa barre d'actions
  groupées ; chaque geste reçoit `ids` (les éléments choisis) dans son corps. Dans le libellé d'un geste groupé,
  `{count}` est remplacé par le nombre d'éléments choisis (« Supprimer ({count}) »).
- **Progression** : avec `etaSec` et `at` (millisecondes UTC du relevé, entier), l'app la fait avancer seule
  chaque seconde, jamais en recul ni au-delà de 99,5 %, jusqu'au relevé suivant.
- **Champ** : `key`, `kind` text/search/url/secret/number/slider/range/textarea/toggle/select/multiselect,
  `label`, `hint` (300), `placeholder`, `required`, `value`, `options` [{ `value`, `label`, `hint`, `image` (logo),
  `disabled` (« déjà dans la bibliothèque ») }], `min`/`max`/`step` (slider et range les exigent), `debounceMs`
  (search, text : 0 à 2 000). Un `secret` ne redescend jamais : `secretSet: true` dit qu'il y en a un ; laissé
  vide, il n'est pas renvoyé. Une `range` vaut `[bas, haut]`.
- **Image** : `"/logos/8.png"` (une route de l'extension, servie avec le jeton du compte : lettres, chiffres,
  `_-./~!'()*`, `%` suivi de deux chiffres hexadécimaux ; jamais un segment `.`, `..` ni leurs formes encodées
  `%2e`, ni `%2f`/`%5c`) ou `"https://<hôte déclaré>/…"`, ou `{ "src", "alt" }`. **Logo** : `{ "label", "image" }` (initiales si l'image manque).
- **Pastille** : `{ "label", "tone", "icon" }` — tons `neutral` `info` `success` `warning` `danger` `brand` (la marque : un état « demandé » ; une app d'avant le lit `neutral`) ; `icon` (facultatif) devant le libellé (« ⏱ Demandé »).
- **Icônes** : `alert bell calendar check chevron-right clock copy edit external eye eye-off film filter folder
  heart info key link list lock music pause play plus refresh search server settings star trash tv user users x compass layers inbox sparkle sliders grid plug`.

## 4. Les gestes

```json
{ "id": "delete", "label": "Supprimer", "icon": "trash", "tone": "danger",
  "confirm": { "title": "Supprimer la série ?", "text": "…", "confirm": "Supprimer",
               "fields": [ { "key": "files", "kind": "toggle", "label": "Supprimer aussi les fichiers" } ] },
  "disabled": false, "pressed": null, "do": { … } }
```

`pressed` (facultatif) dit l'état d'une BASCULE (« Ma liste », « J'aime ») : `true` allumée (signet plein, cœur plein),
`false` éteinte ; absent, l'app la dessine éteinte.

Une confirmation avec `fields` est une FEUILLE : leurs valeurs partent dans le corps du geste (`fields: []` vaut
l'absence). Une confirmation illisible retire le geste (jamais un geste qui partirait sans elle). Un `change` ne
vaut que pour un champ de ligne ou de cellule ; dans un formulaire, la valeur part avec l'envoi.

| `do.kind` | Ce que fait l'app |
|---|---|
| `call` | `method` + `path` (gabarit, `{clé}` remplie par `params`) + `body` fixe + `after` (refresh par défaut) : **la seule requête**, vers une route de l'extension ; l'app montre l'état « en cours » sur le bouton |
| `view` | ouvre une autre vue de l'extension (`path`, `params` = son état), en page ou en feuille (`as`) ; les feuilles s'empilent (Retour, Échap) |
| `state` | change des clés de l'état (`set`) et relit la vue |
| `open` | une destination de l'app : `{ kind: "item", id }` (fiche Jellyfin), `{ kind: "page", path, params }` (une page d'extension) |
| `title` | un geste de l'APP sur un titre TMDB : `act` open (sa fiche si le titre est en bibliothèque) / play / trailer / rate / watchlist / like — offert seulement si l'app le sait faire (voir ci-dessous) |
| `external` | une adresse `http(s)` dans le navigateur du système |
| `copy` | met `text` dans le presse-papiers |
| `refresh` | relit la vue |

**Les gestes `title` qui écrivent** (`rate`, `watchlist`, `like`) passent par le serveur Tentacle, jamais par une
route de l'extension : la note du compte (`/api/ratings`), Ma liste et « j'aime » par clé TMDB (`/api/watchlist/tmdb`,
`/api/likes/tmdb` — tout de suite pour un titre de la bibliothèque, « à son arrivée » pour un titre absent). Un geste
BASCULE : l'app lit au moment du clic ce que le compte a posé. Elle ne les offre que si elle sait les faire (elle le
déclare au moteur : `ViewClientContext.titleMarks`) — aujourd'hui le bureau ; ailleurs ils sont retirés de la vue lue,
jamais un bouton mort. Après un tel geste l'app RELIT la vue : dites-y le nouvel état (libellé, pastille, `rating`).

**La borne** : chaque `{clé}` d'un gabarit est un segment ENTIER, valeur `[A-Za-z0-9_.:-]{1,200}`, jamais `.` ni
`..` ; le reste des `params` part en requête. Rien ne sort de `/api/plugins/<id>/` ; le serveur refuse en plus
toute requête `X-Tentacle-View` qui en sortirait (403 `view_out_of_bounds`).

**Réponse d'un `call`** (un 2xx sans JSON vaut `{ "ok": true }`) :

```json
{ "ok": false, "error": "lidarr-unreachable", "message": "Lidarr ne répond pas", "tone": "danger",
  "image": "https://image.tmdb.org/t/p/w92/x.jpg",
  "after": "refresh", "open": { "path": "/views/x", "params": {}, "as": "sheet" } }
```

`message` : dit par un avis (vos mots, dans la langue demandée), `tone` et `image` (une vignette) l'habillent ;
`error` : votre code (`^[a-z0-9_-]{1,40}$`) ; `after` remplace celui du geste ; `open` ouvre une vue ensuite.

**Page suivante** (`more` : `{ "path", "params" }`) : un GET qui rend `{ "items": [...], "more": … }`.

## 5. Éprouver ses vues

Recopier `packages/shared/src/plugins/views/*.ts` (sans les tests) dans le dépôt de l'extension et, dans ses
tests, passer chaque vue servie par `readViewDocument(vue, { pluginId, imageHosts })` : ce qui en sort est ce que
les apps dessineront.

## 6. Qui dessine, où

| App | Rendu | Sans vue (extension d'avant, serveur < 1.50.0) |
|---|---|---|
| Mobile et iPad | `apps/mobile/src/extensionViews/` — l'onglet de l'extension, `/plugin/<id>` (une page empilée), `/plugin/title` (un élément en fiche) et `/plugin/view`, les emplacements (`ExtensionSlot`), le compteur (`useNavBadges`) | la WebView d'avant (`PluginWebView`), inchangée |
| Web et bureau (Dioxus) | `ui/crates/tentacle-screens-extensions/` (`ExtensionScreen`, `ExtensionNavPage`) | rien : ni iframe ni webview |
| Bureau (GPUI) | `apps/desktop/crates/tentacle-gpui-extensions/` — la route de chaque page, la prise `extension.page` du kit (la page montée dans un cadre hôte), les feuilles sur la modale du kit, l'emplacement `extension.slot` (`kit::view_slot`) | rien : ni webview ni bundle |
| TV | aucune page d'extension (les contrats `titles` suffisent) | — |

Le MOTEUR (`core/crates/tentacle-core/src/extensions/pages/`) fait tout le reste pour chacune : il dit les pages
servies (`viewPages`) et leurs entrées de navigation (`viewNav`, `viewNavPin` : la barre ou « Plus », les épingles de
l'appareil), surveille une vue (`viewWatch` → `viewUpdated`), envoie un geste (`viewCall`), demande la page suivante
(`viewMore`), résout un titre (`viewTitle`) et pose les marques du compte (`viewMark`, `viewScore`, `viewRate`), rend
affichables les images servies par l'extension (`viewImages` : adresse absolue et jeton du compte, pour un hôte qui ne
joint ni cookie ni en-tête à une image). Une app ne fabrique jamais une adresse d'extension.

**La vue RANGÉE** (27/12/2026) : une app qui n'a que la porte du moteur le demande (`ViewClientContext.arranged`), et reçoit
décidé ce que l'extension laisse à l'app : le mur ou les lignes (`list.look`), la part de couleurs d'une affiche
(`reveal`), les filtres posés (`filters.sections[].posed`), les jours d'un calendrier et ce qui y tombe
(`calendar.days` : semaines entières d'un mois, les sept jours d'une semaine, le fil avec aujourd'hui à sa place). Le
bureau applique les mêmes règles en dessinant (`extensions/views/{days,values,wall}.rs`) : elles ne sont écrites qu'une fois.

### Ce que le mobile fait d'une page (27/12/2026)

- **Les rubriques** (`tabs` `sticky`) montent dans une capsule de verre en haut de l'écran ; la recherche posée juste avant
  elles, derrière une loupe à leur droite. Sans rubriques, la page dit son nom.
- **Un élément s'ouvre comme une fiche** (`/plugin/title`) : son image grandit, on la referme en tirant. C'est le cas quand son
  geste `open` ouvre une `view` et qu'il montre un titre (`subject`) ou que ce geste est `quiet` (l'ouverture ordinaire) ; un geste
  mis en avant (`primary`, `secondary`) garde la forme que `as` lui donne : une feuille pour choisir, répondre, préciser.
- **Un lien profond** (`open` dans la réponse d'une page) : si la vue ouverte est une fiche (elle commence par un `header` à image),
  elle prend tout l'écran ; sinon la page se montre et la vue par-dessus, en feuille.
- **Une suite d'outils tient en peu de lignes** : `tabs` et `filters` qui se suivent se réunissent. Un choix seul se montre en entier ;
  à plusieurs, celui que la vue pousse au bout (`align: "end"`, la façon de voir) reste entier et les autres deviennent des puces
  qui s'ouvrent, à côté des filtres. Les `pills` gardent leur ligne.
- **`view` vers la page où l'on est** (`as: "page"`, même route) : on y change d'état, sans empiler une seconde copie.
- **Sur téléphone** : les colonnes s'empilent, un tableau se lit ligne par ligne, une semaine est une bande de jours et leur fil.
- Une relecture qui arrive pendant qu'un doigt est posé attend qu'il se lève.

### Ce que le bureau fait d'une page, sans qu'on le lui demande (« Mue », 24/12/2026)

- **Elle est une page de l'app** : son nom en géant, le même bouton de retour (une vue empilée par `as: "page"` est une
  vraie adresse), sa hauteur, son onglet, ses filtres et ses pages déjà lues rendus quand on y revient.
- **Une scène** quand la vue s'ouvre sur un `carousel`, ou sur un `header` à `backdrop` sans `eyebrow` (après la barre
  d'onglets accrochée, si elle en a une) : l'image d'un bord à l'autre, le titre géant, les autres diapositives en
  vignettes. Ailleurs, le même nœud est une bannière.
- **Les couleurs** : la page prend celles de l'image mise en avant (la scène, ce qui arrive en premier, la prochaine
  sortie d'un calendrier) ; une carte, celles de son image.
- **Le calendrier** : `month` est un mur d'affiches (un jour chargé s'ouvre sous sa semaine), `week` des colonnes,
  `agenda` un fil des jours. L'app situe le mois sur `value` : écrivez « AAAA-MM » ou « AAAA-MM-JJ ».
- La recherche posée juste avant la barre d'onglets accrochée monte à droite du nom de la page ; ⌘K y mène.

Le bureau montre les pages qu'une extension déclare pour `desktop` OU pour `web` (il est l'héritier du client web dans
sa coquille), et la page d'administration de chaque extension.
