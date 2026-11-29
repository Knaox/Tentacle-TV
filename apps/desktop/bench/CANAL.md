# Le canal de banc du bureau GPUI — contrat

Piloter et relire l'app **sans passer devant l'utilisateur**. Ouvert par la variable d'environnement
`TENTACLE_BENCH_PORT=<port>` SEULEMENT, sur `127.0.0.1`. Une requête JSON par ligne, une réponse JSON par ligne
(`{"ok": true, …}` ou `{"ok": false, "error": "<code>"}`).

```bash
apps/desktop/bench/launch.sh 5710 ~/…/session.json TENTACLE_THEME=light     # paquet agent, arrière-plan, profil jetable
apps/desktop/bench/ask.py 5710 '{"op":"waitCalm"}' '{"op":"shot","path":"/tmp/x/a.png"}' '{"op":"quit"}'
```

| `op` | Champs | Fait |
|---|---|---|
| `state` | — | `route`, `routes` (motifs posés), `theme`, `lang`, `inFlight`, `imagesLoading`, `transition`, `scrollTop`, `window` (`width`, `height`, `scale`), `active`, `modal`, `navMenu` (`account`, `more` ou `null` : le menu ouvert de la barre du haut), `pagesAlive` (hôtes de page vivants), `images` (le cache : `entries`, `decodedMb`, `cpuMb`, `inUseMb`, `encodedMb`, `loads`, `imgLoads`, `evictions`) |
| `poke` | — | réveille la page courante comme une réponse du moteur (`cx.notify()`), SANS souris ; `state.pageRenders` compte les rendus de l'hôte de page — une vue en cache qui ne suit plus sa page ne bouge pas |
| `waitCalm` | `ms` (8000) | attend ni demande au moteur, ni image, ni transition, 300 ms de suite ; `timeout` sinon |
| `go` | `route` | `route::navigate` (une adresse du web : `/library/abc?sort=name`) |
| `back` | — | l'adresse d'avant ; `ok: false` s'il n'y en a pas |
| `pointer` | `x`, `y` ou `find` ; `pressed` | déplace le pointeur (survol) ; `"pressed": true` : bouton gauche tenu (un glisser) |
| `down` / `up` | `x`, `y` ou `find` | appui / relâché du bouton gauche, seuls (le début et la fin d'un GLISSER) |
| `click` | `x`, `y` ou `find` ; `count` (1) ; `button` (`right`) | clic gauche (2 = double clic), ou droit |
| `wheel` | `x`, `y` ou `find` ; `dx`, `dy` ; `notch` ; `phase` | molette en points (`dy` négatif : vers le bas). Par défaut un déplacement PRÉCIS (pavé tactile ; `"phase": "started"` \| `"ended"` borne un geste, deux crans à plus de 28 ms font deux gestes) ; `"notch": true` : un cran de SOURIS (en lignes, sans verrou d'axe). Maj + molette = un `dx` (la plateforme la rend horizontale) |
| `key` | `key` | `cmd-k`, `shift-tab`, `enter`, `escape`, `a`… (une touche nommée n'insère aucun caractère) |
| `type` | `text` | frappe caractère par caractère dans le champ qui a le focus |
| `find` | `name` (préfixe) | les repères posés : `marks: [{ name, x, y, width, height }]` |
| `shot` | `path` | PNG du rendu de la fenêtre, **relu du GPU sans écran** (`Window::render_to_image`) |
| `theme` | `mode` : `light` \| `dark` | bascule en direct |
| `lang` | `lang` : `fr` \| `en` | bascule en direct |
| `quit` | — | ferme l'app |

Codes de refus (liste fermée) : `bad_json`, `bad_request`, `no_window`, `not_found`, `no_capture`, `capture_failed`,
`timeout`, `closed`.

- **Coordonnées** : en points, repère de la fenêtre (origine en haut à gauche, bandeau des feux compris).
- **Repères** : un élément se rend trouvable par `div().relative().children(bench::probe("zone.nom"))` ; les boutons du
  kit (`Button`, `IconButton`) le sont par leur identifiant. Inerte hors d'un banc.
- **`shot`** exige un binaire construit avec la fonction `bench` (`--features bench`) ; sans elle : `no_capture`. Les
  feux de la fenêtre (AppKit) et la VIDÉO (une couche sous la fenêtre) n'entrent pas dans la capture : la vidéo se
  prouve par sa trace (`video-params`, `video-target-params`, images affichées).
- **Écran verrouillé** (`ioreg -n Root -d1 | grep -c CGSSessionScreenIsLocked` = 1) : rien ne se dessine — ne rien conclure.
- **Autres variables de banc** : `TENTACLE_BENCH_SESSION` (session posée avant le moteur), `TENTACLE_DATA_DIR` ou
  `--user-data=`, `TENTACLE_VAULT=memory`, `TENTACLE_BACKGROUND=1` ou `--background`, `TENTACLE_ROUTE` (adresse
  d'ouverture), `TENTACLE_THEME`, `TENTACLE_LANG`, `TENTACLE_WINDOW=<largeur>x<hauteur>` (la taille de la
  fenêtre en points, 960 × 600 au moins ; défaut 1440 × 900).
- Une panique de l'app SORT (code 101) : jamais de dialogue de plantage au premier plan.

## Plusieurs bancs à la fois

Une fenêtre de banc est poussée hors de l'écran : seul un COIN en reste visible, sans quoi GPUI ne la
dessine plus (`shot` blanc). Chaque port a son coin (`background_corner`, `shell/src/lib.rs`) — la
dizaine du port est la session, l'unité le lancement (trois au plus par session : `…0`, `…1`, `…2`) —
et aucun coin n'en contient un autre : deux bancs de sessions différentes ne se masquent jamais. Deux
lancements au MÊME port se masquent : un port par lancement.


## La barre du haut

Chaque onglet et chaque bouton de la barre a son repère (`find` avec `"name":"nav-"`) : `nav-brand`,
`nav-tab-home`, `nav-tab-recommendations`, `nav-tab-lib-<id>`, `nav-tab-watchlist`, `nav-tab-favorites`,
`nav-more`, `nav-search`, `nav-octave`, `nav-downloads`, `nav-wt`, `nav-bell`, `nav-avatar`. Ils survivent
aux navigations (la barre aussi). Menu ouvert, ses lignes ont le leur (`nav-account-…`, `nav-more-…`) ;
refermé, ils s'en vont.

## Limites connues

- Après `go`, la page QUITTÉE se redessine pendant sa sortie : `find` peut encore rendre ses repères (cartes,
  rangées). Filtrer par le préfixe de la page visée, ou lire `state.route` d'abord.
- Un `click` joué moins d'une seconde après l'arrivée d'une page peut tomber pendant son entrée (rien ne se passe) :
  `waitCalm`, un `pointer` au même endroit, puis `click`.
- Les lignes d'un menu de la barre n'ont leur repère que menu OUVERT (`state.navMenu`).


## Un glisser

GPUI ne pose la cible d'un dépôt (`on_drop`, `drag_over`) qu'à l'image suivant le départ du glisser :
`down`, des `pointer` avec `"pressed": true` espacés de quelques dizaines de millisecondes, puis `up`.
`apps/desktop/bench/drag.py <port> x0 y0 x1 y1 [pas]` le joue.
