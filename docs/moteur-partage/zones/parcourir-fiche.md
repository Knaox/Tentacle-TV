# Zone « parcourir et la fiche » — ce qui décide hors de `core/`

Crates : `apps/desktop/crates/tentacle-gpui-browse/src`, `tentacle-gpui-detail/src` (sauf `media/together.rs`),
`tentacle-gpui-kit/src/cards/`. Chemins depuis W. Lecture seule, aucune compilation.

**Verdict d'ensemble.** La zone est, pour l'essentiel, bien branchée : le MODÈLE de la carte (marqueurs, survol,
ordre du plateau, trois variantes + la surface « aperçu ») vient du moteur (`CardModel`, `CardOverlay`,
`CARD_STATUS_ORDER`), comme la page d'accueil (rangées, ordre, bannière, `HomeUpdate`), la règle de rotation de la
bannière, « Pour vous » (page composée, tête « Tendances actuelles », verdict de visite), la barre des bibliothèques
(`LibraryBrowseGesture`), les listes (`userListPage`, `held_row_view`), Affiner (`refineReduce`, seuils du glissé),
la suppression (droits, relevé, déroulé) et la fiche (`FicheView`, `seriesWatch`, `trailerHint`). Ce qui reste dans
les vues : des **minuteries de requête**, des **plafonds de demande**, des **compositions** (sections de la recherche,
de la fiche), quelques **machines à états** (démarrage à froid, visite de « Pour vous », préparation des aperçus), et
des **règles recopiées deux à quatre fois** (identité de notation, « même note recliquée = retirée », capacité rendue,
hors ligne offert).

## 1. Couverture

**Lus en entier** (41) :
- kit/cards : `ask.rs`, `markers.rs`, `overlay_set.rs`, `shared.rs`, `tray.rs`, `series.rs`, `prefetch.rs`,
  `card.rs`, `gestures.rs`, `engage.rs`, `preview/sound.rs`.
- browse : `ask.rs`, `home/mod.rs`, `home/row.rs`, `home/reco_shelf.rs`, `home/hero/mod.rs`, `home/hero/actions.rs`,
  `home/hero/motion.rs`, `home/hero/stage.rs`, `reco/mod.rs`, `reco/visit.rs`, `reco/switch.rs`, `reco/cards.rs`,
  `reco/absent.rs`, `reco/maquette.rs`, `reco/cold/mod.rs`, `refine/mod.rs`, `refine/session.rs`, `search/load.rs`,
  `search/results.rs`, `search/external/mod.rs`, `lists/query.rs`, `lists/sync.rs`, `library/load.rs`,
  `deletion/run.rs`.
- detail : `media/state.rs`, `media/seasons_state.rs`, `media/versions.rs`, `media/rating.rs`, `media/sections.rs`.

**Lus en grande partie** (corps de décision lu, rendu survolé) : `search/mod.rs` (1-200), `library/mod.rs` (20-268),
`lists/mod.rs` (1-140), `deletion/mod.rs` (1-130), `deletion/marks.rs` (1-60), `reco/rows.rs` (1-80),
`reco/states.rs` (95-147, 183-212), `titles/store.rs` (142-205), `lists/address.rs` (20-42), `library/bar/menus.rs`
(1-80), `library/bar/mod.rs` (255-300), `library/bar/filters.rs` (20-36), `refine/drag.rs` (56-92),
`search/palette/mod.rs` (20-30, 140-175), `preview_port.rs` (160-231), `share/link.rs` (80-105),
kit `preview/warm.rs` (1-60, 86-126), kit `context_menu.rs` (1-60) ; detail `media/gestures.rs` (1-185),
`media/mod.rs` (50-70, 176-300), `media/trailer_hint.rs` (1-86), `media/actions.rs` (85-130, 222-240),
`media/keep.rs` (95-130, 172-195), `media/delete.rs` (20-95), `media/rows.rs` (72-135), `media/extras.rs` (45-75),
`media/arrival.rs`, `media/flight.rs`, `media/overview.rs`, `media/cast.rs`, `clock.rs`, `person/mod.rs`,
`person/hero.rs` (extraits autour des constantes).

**Seulement parcourus par `rg`** (Duration, const, timer, sort/filter/retain/take, capabilit, `tentacle_`, `kind ==`,
`device::`) : tout le reste des trois dossiers — notamment `search/{header,groups,follow,top,people,nothing,empty,
browse,deletion_host,address}.rs`, `search/palette/{frame,row,rows,reveal,text}.rs`, `search/external/{person,
preview,section}.rs`, `library/{banner,glow,grid,empty,deletion_host}.rs`, `library/bar/{active,anchor,toolbar}.rs`,
`lists/{actions,controls,groups,panel,rows,selection,tiles}.rs`, `reco/{actors,filters,reason,side,spotlight,
teaser}.rs`, `reco/cold/view.rs`, `refine/{back,card,chrome,view}.rs`, `share/{mod,grid,header,states,add_bar}.rs`,
`deletion/{bar,dialog,summary}.rs`, `titles/{ask,badge,card,card_hover,preview,request,saga_slot,season_rows,
seasons}.rs`, `home/hero/{content,controls,reco_actions,view}.rs`, `not_found.rs`, `frame.rs` ; detail
`media/{device,episode_actions,episode_list,episodes,extras_online,facts,geometry,informations,license,play_ring,
poster,reveal,saga,season_keys,seasons,selection,stage,strip,strip_dress,tech,title,veils,viewer,viewer_strip}.rs`,
`paint/*`, `person/{decor,external,titles}.rs`, `text.rs`, `ask.rs` ; kit `cards/{caption,clip,external_tray,frame,
hover,hover_group,meta_chips,origin,pointer,sizes,stars,tip,tray_button,tween,view}.rs` et tout `cards/preview/`
sauf `sound.rs` et les extraits de `warm.rs`.

**Non lus du tout** : aucun fichier n'a échappé au `rg`, mais ceux de la liste ci-dessus n'ont PAS été lus ligne à
ligne : une règle écrite sans constante ni mot-clé (un `match` discret dans un rendu) peut m'avoir échappé, surtout
dans `titles/seasons.rs` (feuille des saisons à demander), `lists/selection.rs`, `media/episodes.rs`,
`media/selection.rs`, `media/extras_online.rs`, `reco/actors.rs`, `reco/filters.rs`, kit `preview/{gates,drive,
leave,apply}.rs` et `preview/external/*`.

## 2. Constats A / A-bureau

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée dans core/ | coût |
|---|---|---|---|---|---|
| 1 | `apps/desktop/crates/tentacle-gpui-browse/src/search/load.rs:11` (à 17) | Plafonds de la page de recherche : 12 titres par type sous « Tout », 60 sous un onglet, 8 épisodes sous « Tout », 40 sous l'onglet « Épisodes » ; choisis par `wide` (l.115-119) | non (`search_page` prend `limit` en entrée ; seuls ceux de la palette y sont : `core/crates/tentacle-core/src/library/search/omnibox.rs:23-24`) | `library/search` : une intention « page de recherche d'un onglet » qui porte ses plafonds | petit |
| 2 | `apps/desktop/crates/tentacle-gpui-browse/src/search/load.rs:130` (à 148, puis 186-193) | `withTop` : le meilleur résultat remis EN TÊTE de son groupe (Movie/Series/BoxSet), une personne en tête des personnes ; découpe des cartes par tailles de groupe | non — le moteur le RETIRE des groupes et dit « le client le remet » (`core/crates/tentacle-core/src/library/search/shape.rs:108` et `:189`) | `library/search/shape.rs` ou `omnibox.rs` : rendre les groupes déjà recomposés | petit |
| 3 | `apps/desktop/crates/tentacle-gpui-browse/src/search/results.rs:117` (122, 127, 132, 142-143, 148-149) | Composition de « Tout » : ordre des sections (une, puces, films, séries, personnes, collections, épisodes, hors bibliothèque) ; une section ne paraît que si elle a un titre DE PLUS que la une ; 6 épisodes montrés ; 12 titres hors bibliothèque | non | `library/search` : une vue « sections de la page » (ordre, visibles, comptes) | moyen |
| 4 | `apps/desktop/crates/tentacle-gpui-browse/src/search/mod.rs:41` | Anti-rebond de la recherche de la page : 250 ms ; Entrée part tout de suite et mémorise la saisie (l.140-147) ; aucune longueur minimale pour la bibliothèque | non | `library/search` (constante + règle « quand partir ») | petit |
| 5 | `apps/desktop/crates/tentacle-gpui-browse/src/search/palette/mod.rs:26` | Anti-rebond de la palette : 150 ms (le web : 90 ms, cf. § 6) | non | `library/search/omnibox.rs` | petit |
| 6 | `apps/desktop/crates/tentacle-gpui-browse/src/search/external/mod.rs:29` (31, 97, 149-153, 276-278) | Hors bibliothèque : 18 titres demandés, 12 montrés sous « Tout » ; refus sous 2 caractères ; boucle de relance pilotée par `retry_ms` ; onglets où chercher (`all`, `movies`, `series`) | partiel : DOUBLON de `core/crates/tentacle-core/src/extensions/remote/search.rs:24` et `:75` (`MIN_QUERY = 2`, même valeur) ; le reste non | `extensions/remote/search.rs` : plafonds, onglets éligibles, et la relance (une intention qui émet ses passes) | moyen |
| 7 | `apps/desktop/crates/tentacle-gpui-browse/src/search/external/person.rs:16` | Filmographie hors bibliothèque d'une personne : 40 titres | non | `extensions/remote` | petit |
| 8 | `apps/desktop/crates/tentacle-gpui-browse/src/library/mod.rs:245` (à 251) | Sous la grille entière d'une bibliothèque : type hors bibliothèque d'après `collection_type` (`movies` → film, `tvshows` → série), 12 titres, jamais pendant une sélection ni tant qu'il reste une page | non | `library/catalog` (vue de la page) ou `extensions/remote` | petit |
| 9 | `apps/desktop/crates/tentacle-gpui-browse/src/ask.rs:75` (filtres l.76-88) | Les quatre comptes de l'en-tête d'une bibliothèque (tous, `IsUnplayed`, `IsResumable`, favoris) composés par la vue (`HEADER_COUNTS`) | non (`LibraryCounts` reçoit les filtres) | `library/catalog` : une intention « en-tête de bibliothèque » | petit |
| 10 | `apps/desktop/crates/tentacle-gpui-browse/src/library/bar/menus.rs:15` (à 20) | Catalogue des tris offerts et leur sens d'origine (DateCreated ↓, SortName ↑, ProductionYear ↓, CommunityRating ↓) | non | `library/catalog/browse.rs` (la vue `View` rend déjà `has_active_filters`) | petit |
| 11 | `apps/desktop/crates/tentacle-gpui-browse/src/library/bar/toolbar.rs:14` (à 17) | Catalogue des états du segmenté (tous, `IsUnplayed`, `IsResumable`) | non | `library/catalog/browse.rs` | petit |
| 12 | `apps/desktop/crates/tentacle-gpui-browse/src/library/bar/mod.rs:29` | Anti-rebond de la recherche DANS une bibliothèque : 300 ms | non | `library/catalog/browse.rs` | petit |
| 13 | `apps/desktop/crates/tentacle-gpui-browse/src/library/bar/filters.rs:26` | Note minimale : 0 à 10 par demi-point (le pas est une règle, le calcul de position est B) | non | `library/catalog/browse.rs` (borner dans `SetRatingMin`) | petit |
| 14 | `apps/desktop/crates/tentacle-gpui-browse/src/reco/cold/mod.rs:90` (à 114 ; phases l.24-30 ; jauge l.78-84 ; pilule l.184 ; l.21) | Démarrage à froid, machine entière dans la vue : la grille s'impose si `state == "cold"` ET clé TMDB ET accusé = faux ; jauge = signaux + « j'aime » de la grille ; pilule à `COLD_START_TARGET` ; accusé posé à la première ouverture ; paquets de 24 | partiel : `door_cold` tient grille, accusé, seuil ; phases et jauge non | `discovery/door_cold.rs` : une vue « cold start » (phase, jauge, prêt) | moyen |
| 15 | `apps/desktop/crates/tentacle-gpui-browse/src/reco/visit.rs:23` (à 36) et `:40` (à 59) | Visite de « Pour vous » : l'état (page montrée, page en attente, arrivée) et `without_removed` (retire TOUT DE SUITE ce que la page servie n'a plus, vide les rangées) vivent dans la vue ; seul le verdict est au moteur | partiel : `core/crates/tentacle-core/src/discovery/reco_visit.rs:38` et `:64` (verdict, « du nouveau ») ; `visibleRecoPage` non | `discovery/reco_visit.rs` : un réducteur (état + page servie → page visible + pastille) | petit |
| 16 | `apps/desktop/crates/tentacle-gpui-browse/src/reco/mod.rs:118` (à 137) ; `home/reco_shelf.rs:81` ; `home/hero/mod.rs:201` | « Ne plus me proposer » : retrait local immédiat (liste `dismissed` propre à chaque vue), puis invalidation des caches `home.page` / `reco.page` décidée par la vue — trois copies | partiel : `remove_reco_item` existe (`core/crates/tentacle-core/src/discovery/reco_query.rs:94`) mais le bureau ne s'en sert pas | `discovery/door_reco.rs` : le geste rend la page sans le titre et émet l'évènement d'invalidation | petit |
| 17 | `apps/desktop/crates/tentacle-gpui-browse/src/reco/states.rs:97` (à 146) | Écran entier de « Pour vous » : aucune rangée → « pas de clé TMDB » puis « personnalisation coupée » (ordre des cas, `state == "disabled"`) ; le bandeau, lui, vient du moteur (`view.banner`) | partiel (`reco_banner.rs`) | `discovery/reco_view.rs` : un champ « écran entier » à côté de `banner` | petit |
| 18 | `apps/desktop/crates/tentacle-gpui-browse/src/reco/mod.rs:43` ; `home/mod.rs:24` ; `home/row.rs:22` ; `lists/mod.rs:34` ; `library/mod.rs:28` et `:30` ; `tentacle-gpui-detail/src/media/mod.rs:56` ; `person/mod.rs:21` | Fraîcheur des données (quand redemander) : accueil 30 s, rangée 30 s, listes 30 s, bibliothèque 60 s, bannière de bibliothèque 1 h, « Pour vous » 60 s, fiche 30 s, personne 5 min | partiel et DIFFÉRENT : `core/crates/tentacle-core/src/discovery/reco_query.rs:15` dit 5 min pour la page reco (le bureau : 60 s) ; les autres non | une table des fraîcheurs par requête au moteur (ou la mémoire au moteur) | moyen |
| 19 | `apps/desktop/crates/tentacle-gpui-browse/src/refine/mod.rs:28` (et l.72) | Affiner : un lot de plus quand il reste 6 cartes ; verdict optimiste puis retour arrière si l'écriture échoue (l.132-164) | non (`refine/deck.rs` a `HISTORY_MAX`, `SEEN_MAX`, pas le seuil de recharge) | `discovery/refine/deck.rs` | petit |
| 20 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/shared.rs:85` (à 98) ; `tentacle-gpui-detail/src/media/gestures.rs:50` | Identité de notation recalculée dans DEUX vues (film/série par la clé TMDB ; épisode par celle de sa série) | DOUBLON de `core/crates/tentacle-core/src/library/detail/ratings.rs:147` et `:163` — pas identique : le kit accepte `0`, un négatif, `NaN`, `inf` (`parse::<f64>` sans garde), le moteur exige fini et > 0 (`:124-127`) et lit à la façon de `Number()` | supprimer : `CardModel` / `FicheView` portent l'identité | petit |
| 21 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/shared.rs:193` ; `tentacle-gpui-browse/src/titles/store.rs:176` ; `tentacle-gpui-detail/src/media/gestures.rs:164` | « La même note recliquée la retire » (et l'arrondi 1..10 : `shared.rs:187`, `store.rs:169`, `rating.rs:84` — bornes 1 ou 0 selon la copie) : trois copies | non (le moteur a `RateItem` et `DeleteRating`, pas le geste) | `library/detail/personal.rs` : une intention « choisir une note » | petit |
| 22 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/shared.rs:67` (à 75) ; `tentacle-gpui-detail/src/media/state.rs:15` (à 23) | « Fonction rendue » = établie ET `available` ET un fournisseur : la lecture des capacités recopiée dans deux crates | non (le moteur rend la liste, pas le prédicat) | `capabilities` : un prédicat exporté par `tentacle-client` | petit |
| 23 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/shared.rs:80` ; `tentacle-gpui-detail/src/media/keep.rs:105` (à 109) | « Garder hors ligne » offert : capacité `offline.keep` ET pas de séance de profil (la fiche ajoute `sees != Some(false)`) — deux copies qui ne disent pas tout à fait la même chose | à vérifier côté zone hors ligne (`offlineOwnerOf` est cité comme règle du moteur) | `offline` : un seul verdict « surface hors ligne » lu par carte, bannière, fiche | petit |
| 24 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/overlay_set.rs:15` (à 34) ; `cards/card.rs:288` (à 297) | Les 16 survols sont demandés avec `in_library: true`, `playable: true`, `request: None`, `local: None` FIGÉS : une carte du bureau n'a jamais le « Demander » d'une série à compléter (`overlay.request`) ni la variante « lu sur le disque » ; la reprise et « notable » sont calculés par la carte | non (le moteur attend ces entrées) | `library/cards/overlay.rs` : le survol rendu AVEC la carte (`CardModel.overlay`), entrées lues par le moteur | moyen |
| 25 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/series.rs:11` ; `cards/gestures.rs:57` (à 62) | Reprise d'une carte (série : pilule `resume` ; sinon `InProgress`) ; « Lire » d'une série : l'épisode du moteur, sinon la fiche | partiel : la cible vient du moteur (`seriesWatch`) ; le repli « sinon la fiche » et le drapeau de reprise sont dans la carte | `library/cards` : `CardModel` porte `resume` et la cible de lecture | petit |
| 26 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/gestures.rs:76` (à 96) ; `tentacle-gpui-browse/src/home/hero/mod.rs:228` ; `tentacle-gpui-detail/src/media/gestures.rs:129` ; `media/seasons_state.rs:157` | Bascule optimiste (Ma liste, favori, vu) avec retour arrière sur refus ; cible : `list_target_id` pour Ma liste/favori, l'identifiant du titre pour « vu » — quatre copies, deux stratégies (retour arrière / relire la fiche) | non (le moteur écrit, la vue anticipe) | `library/remote/data_door.rs` : la réponse optimiste et l'évènement de correction | moyen |
| 27 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/preview/warm.rs:19` (à 28, puis 88-126) | Préparation des aperçus : page posée 450 ms, 2 envois au plus par titre en 10 min (le second 5 s après), suspension 10 s sur refus, 40 titres, marge 160 px, visible = peint depuis 1,5 s, les derniers apparus d'abord | partiel : DOUBLON du plafond seul, `core/crates/tentacle-core/src/discovery/trailer_preview_warm.rs:23` (40, même valeur) ; l'ordonnancement non | `discovery/trailer_preview_warm.rs` : la machine (vus → lot, prochaine échéance), la vue ne dit que « peint » | moyen |
| 28 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/preview/sound.rs:9` (à 12, 19-36) | Clés et formats du son des aperçus (cf. § 4), défaut 0,6 | non (`trailer_preview_settings.rs:13-14` ne tient que l'interrupteur et le délai) | `discovery/trailer_preview_settings.rs` | petit |
| 29 | `apps/desktop/crates/tentacle-gpui-browse/src/lists/query.rs:14` et `:18` (lecture l.73-99) ; `lists/address.rs:23` (à 39) | Clés d'appareil de Ma liste / Mes favoris et la priorité « adresse, sinon dernier choix de l'appareil » | non | `library/account` ou `library/collection/favorites.rs` | petit |
| 30 | `apps/desktop/crates/tentacle-gpui-browse/src/lists/query.rs:52` | « Reprendre » de Ma liste ne se montre que sans filtre (`kind != "all"` ou état de barre non défaut) | non | `library/remote/user_list_view.rs` (la page rend `resume` vide sous filtre) | petit |
| 31 | `apps/desktop/crates/tentacle-gpui-detail/src/media/seasons_state.rs:69` (à 94) | Saison ouverte : choisie à la main → tenue sous le pointeur → `?season=` → saison de l'épisode ouvert → celle que le moteur marque `selected` → la première | partiel : `resolve_season_selection` (`core/crates/tentacle-core/src/library/detail/seasons.rs:44`) ne couvre que l'avant-dernier cran | `library/detail/seasons.rs` : la chaîne entière en entrée (choix, adresse, épisode) | petit |
| 32 | `apps/desktop/crates/tentacle-gpui-detail/src/media/sections.rs:14` (à 41) ; `media/rows.rs:94` (à 135) | Composition de la fiche : ordre des sections ; collection → son contenu, sinon « Fait partie de » ; un épisode montre les similaires de SA série ; hors ligne : ni extras, ni saga, ni rangées | non (`view_rows.rs` rend les rangées une à une) | `library/detail/view.rs` : un plan de sections (ordre, lesquelles, pour quel identifiant) | moyen |
| 33 | `apps/desktop/crates/tentacle-gpui-detail/src/media/extras.rs:52` (à 62) | Plan des extras : série/épisode → `ItemExtras` ; film → seulement si un compteur > 0 | DOUBLON partiel de `core/crates/tentacle-core/src/library/detail/extras.rs:140` (`local_extras_to_fetch`) et `:82` (`fiche_extras_plan`) | une seule intention « extras de la fiche » | petit |
| 34 | `apps/desktop/crates/tentacle-gpui-detail/src/media/delete.rs:23` (et 33-44) | Types supprimables depuis la fiche (`Movie`, `Series`, `Season`, `Episode`) ; enchaînement « droit quelque part, puis relevé de CE titre, puis `can_delete` » | non (`rg DELETABLE core/…/deletion` : rien) | `library/deletion/rights.rs` : une intention « ce titre est-il supprimable ? » | petit |
| 35 | `apps/desktop/crates/tentacle-gpui-browse/src/deletion/run.rs:113` (à 127) ; `deletion/mod.rs:121` | Fin d'une suppression : le mode se referme seulement sans interdit, échec ni saut ; repère d'une affiche (cochée, en attente, verrouillée) | non | `library/deletion/run.rs` (le résumé rend `complete`) | petit |
| 36 | `apps/desktop/crates/tentacle-gpui-detail/src/media/actions.rs:93` (à 127) | Bouton de lecture de la fiche : rien pour une collection, série = pilule du moteur, sinon « Reprendre » si `view.resume` ; version jointe | partiel (pilule et reprise au moteur ; le cas par type dans la vue) | `library/detail/view.rs` : une « action principale » toute faite | petit |
| 37 | `apps/desktop/crates/tentacle-gpui-detail/src/media/versions.rs:26` (à 31) | Version retenue : le choix s'il existe encore, sinon `default_version` | partiel (liste, ordre et défaut au moteur) | `library/detail/view.rs` | petit |
| 38 | `apps/desktop/crates/tentacle-gpui-detail/src/media/trailer_hint.rs:19` (et 33-53) | Rappel « bandes-annonces » : « Annuler » pendant 6 s, états montré / confirmation dans la vue | non pour la durée (la règle d'affichage est au moteur, `discovery/trailer_hint.rs`) | `discovery/trailer_hint.rs` | petit |
| 39 | `apps/desktop/crates/tentacle-gpui-detail/src/media/cast.rs:20` | Adresse d'une personne : `?role=` seulement pour un métier ASCII de 30 lettres au plus, jamais « Actor » | non trouvé (`person_page.rs` non lu) — **A ?** | `library/detail/person.rs` | petit |
| 40 | `apps/desktop/crates/tentacle-gpui-detail/src/media/facts.rs:205` ; `person/hero.rs:108` ; `media/overview.rs:17` | 5 genres montrés ; 3 métiers d'une personne (hors « Other ») ; synopsis replié au-delà de 180 caractères — **A ?** (troncatures d'affichage, mais ce sont des nombres que chaque plateforme réécrirait) | non | `library/detail/view_facts.rs`, `person.rs` | petit |
| 41 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/markers.rs:148` ; `:22` | Barre de progression absente sous 1 % ; note de la communauté à une décimale, demi vers le haut — **A ?** (le moteur rend `CardMarkers` brut) | non vérifié dans `cards/markers.rs` du moteur | `library/cards/markers.rs` (rendre le texte et « à montrer ») | petit |
| 42 | `apps/desktop/crates/tentacle-gpui-browse/src/reco/maquette.rs:18` (à 40) | Maquette de banc DANS le binaire livré (`TENTACLE_REF_RECO_SPOTLIGHT`) : fabrique une « une » et réécrit une adresse d'image Jellyfin (`/Images/Primary` → `/Images/Backdrop`, `maxWidth=1920&quality=85`) | — | à retirer du binaire livré (fonction `bench`) | petit |
| B1 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/engage.rs:82` (pas 250 ms l.14) ; `cards/preview/gates.rs:21` (à 27) | **A-bureau** — ce que le moteur de l'aperçu « voit » d'un survol : pas sur une commande, pas hors de l'image, pas page quittée, pas sous une fenêtre ; silence après fermeture ; molette immobile 1,2 s, défilement posé 180 ms | la machine de l'aperçu est au moteur (`discovery/preview/machine.rs`) ; ces portes de souris sont propres au bureau | reste au kit | `gates::engaged` est une fonction pure (`cards/preview/gates.rs:192`), le fichier a un module d'essais (l.205, contenu non lu) ; le prédicat `wanted` d'`engage.rs:82` est dans la vue, sans essai |
| B2 | `apps/desktop/crates/tentacle-gpui-browse/src/preview_port.rs:169` | **A-bureau** — guet de la vidéo d'aperçu : 2 pas de 300 ms d'images reçues sans être peintes → l'aperçu est rendu | non | reste au bureau, à sortir de la boucle en fonction pure | dans la boucle `watch` : ni pure ni testée |
| B3 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/prefetch.rs:18` | **A-bureau** — la fiche se prépare au survol TENU d'une affiche (`DETAIL_PREFETCH_HOLD` = 150 ms, `tentacle-gpui-kit/src/arrival.rs:112`), jamais d'une vignette | non | reste au kit | pas d'essai vu |
| B4 | `apps/desktop/crates/tentacle-gpui-browse/src/lists/sync.rs:32` (à 40) ; `tentacle-gpui-detail/src/media/seasons_state.rs:140` | **A-bureau** — « tenu » = le pointeur est sur la grille / la section (la règle de rangée tenue est au moteur, `held_row_view`) | oui pour la règle (`library/cards/held_row.rs`) | reste (seule l'ENTRÉE est de bureau) | la photographie et `last_seen` sont dans la vue, sans essai |
| B5 | `apps/desktop/crates/tentacle-gpui-browse/src/library/mod.rs:204` | **A-bureau** — la page suivante part à deux rangées de la fin (le début de page et la taille viennent du moteur, `next_page_start`) | — | reste | calcul dans le rendu, sans essai |
| B6 | `apps/desktop/crates/tentacle-gpui-browse/src/refine/mod.rs:166` (à 193) | **A-bureau** — clavier d'Affiner (← → ↑ ↓, Z, ⌫, ⌘Z, Espace, I) | les seuils du glissé sont au moteur (`discovery/refine/gesture.rs:11-17`) | reste | dans `on_key`, sans essai |
| B7 | `apps/desktop/crates/tentacle-gpui-detail/src/media/arrival.rs:15` ; `media/flight.rs:38` | **A-bureau** — porte d'arrivée de la fiche : tenue 800 ms, garde 1 300 ms | non | reste | `flight.rs` a des essais (`travel`), la garde non vérifiée |

Compte : **42 A** (dont 4 « A ? » : n° 39, 40, 41 et le volet « offert » du 23) — 33 petits, 9 moyens, 0 gros ;
**7 A-bureau**.

## 3. Appels hors de la porte

Aucun `reqwest`, aucune socket, aucun `std::fs` ni fichier de données dans les trois dossiers (`rg` : rien). Aucun
`tentacle_core::` direct : tout passe par `tentacle_client`. Mais des FONCTIONS PURES du moteur sont appelées
directement (réexportées par `tentacle-client`), sans `ask` :

| fichier:ligne | ce qu'il fait | classe |
|---|---|---|
| `apps/desktop/crates/tentacle-gpui-browse/src/reco/visit.rs:8` (usage l.41, 49) | `reco_visit::served_page_verdict`, `has_new_reco_content` — règle du moteur, mais l'état qui l'entoure est dans la vue (n° 15) | A (n° 15) |
| `apps/desktop/crates/tentacle-gpui-browse/src/home/hero/mod.rs:121` (123, 128) | `billboard_idle`, `resolve_data_saver`, `billboard_activity` — règle du moteur ; la vue fournit `on_screen` et l'heure du dernier geste | C (entrées de plateforme) |
| `apps/desktop/crates/tentacle-gpui-browse/src/lists/sync.rs:62` ; kit `rail/held.rs:52` (hors zone) | `held_row_view` — règle du moteur, photographie tenue par la vue | A-bureau (B4) |
| `apps/desktop/crates/tentacle-gpui-browse/src/search/palette/text.rs:6` ; `search/browse.rs:57` | `search_highlight::highlight_ranges`, `search_labels::person_meta` — mise en forme par le moteur | B |
| `apps/desktop/crates/tentacle-gpui-browse/src/search/external/mod.rs:36` | `title_key`, `title_media_type` — clé d'un titre, du moteur | B |
| `apps/desktop/crates/tentacle-gpui-browse/src/refine/drag.rs:78` (79) | `SwipeVerdict::from_drag`, `exit_from` — seuils du moteur | C |
| `apps/desktop/crates/tentacle-gpui-browse/src/reco/maquette.rs:19` | lecture d'une variable d'environnement de banc dans le binaire livré | à retirer (n° 42) |
| `apps/desktop/crates/tentacle-gpui-kit/src/cards/preview/sound.rs:15` | `TENTACLE_MUTE` (banc) | C |
| `apps/desktop/crates/tentacle-gpui-browse/src/share/link.rs:93` | presse-papiers du système (lien de partage) | C |

Lectures de capacité faites dans la vue (toutes par la clé d'une FONCTION du moteur, jamais une version) :
`library.personalRating` (`cards/shared.rs:115`, `cards/card.rs:295`, `media/gestures.rs:85`, `media/rating.rs:73`),
`offline.keep` (`cards/shared.rs:81`, `media/keep.rs:106`), `discovery.trailerPreviewWarm` (`cards/preview/warm.rs:28`),
`watchTogether.session` (hors zone). `reco.trending` et `library.delete` ne sont lues par AUCUNE vue : le moteur
tranche (`reco_fetch.rs:221`, `DeletionIntent::Rights`). Aucune comparaison de version.

## 4. Clés de stockage

| clé | fichier:ligne | format | le TypeScript connaît-il la même clé, au même format ? |
|---|---|---|---|
| `tentacle_watchlist_view` | `apps/desktop/crates/tentacle-gpui-browse/src/lists/query.rs:14` (lecture l.74, écriture l.78) | `"list"` ou `"grid"` ; toute autre valeur = grille | oui, identique : `apps/web/src/components/watchlist/useWatchlistView.ts:10`, `apps/mobile/src/screens/watchlist/useWatchlistScreen.ts:22` |
| `tentacle_favorites_group` | `apps/desktop/crates/tentacle-gpui-browse/src/lists/query.rs:18` (lecture l.91, écriture l.99) | `none`, `type`, `status`, `genre`, `decade` ; inconnue = `none` | oui : `apps/web/src/components/favorites/useFavoritesGroupMode.ts:6` (valeurs validées par `isFavoritesGroupMode` — liste non relue) |
| `tentacle_trailer_preview_muted` | `apps/desktop/crates/tentacle-gpui-kit/src/cards/preview/sound.rs:9` (l.40, 45, 47) | `"1"` coupé ; clé RETIRÉE quand le son revient (défaut : allumé) | oui pour la clé : `apps/web/src/trailerPreview/previewSettings.ts:18` (`createDeviceFlag`, défaut `false`) ; « retirer la clé au défaut » plutôt qu'écrire `"0"` : non vérifié côté web |
| `tentacle_trailer_preview_volume` | `apps/desktop/crates/tentacle-gpui-kit/src/cards/preview/sound.rs:10` (l.53, 59, 61) | nombre 0..1 au centième, en texte ; clé retirée à 0,6 | oui pour la clé : `apps/web/src/trailerPreview/previewSettings.ts:23` (`createDeviceLevel`, défaut `TRAILER_PREVIEW_TIMING.volume`) |
| `tentacle_data_saver` (par la constante du moteur) | `apps/desktop/crates/tentacle-gpui-browse/src/home/hero/mod.rs:124` (lecture seule) | `auto`, `on`, `off` | oui : `apps/web/src/offline/dataSaver.ts:17`, `apps/mobile/src/offline/dataSaverStore.ts:22`, moteur `core/crates/tentacle-core/src/accounts/settings_catalog/data_saver.rs:7` |

Aucune de ces clés n'est écrite par le moteur : une TV ou un mobile branchés sur `core/` ne les hériteraient pas
(n° 28, 29). Les clés de cache (`home.page`, `home.rows`, `home.row`, `reco.page`, `list.page`, `libraries`,
`library.counts`, `library.genres`, `library.banner`, `detail.view`) sont des clés de MÉMOIRE de la coquille, pas du
stockage ; leur invalidation croisée est décidée par les vues (`home/hero/mod.rs:220-221`, `reco/mod.rs:132`).

## 5. B et C — une ligne par module

- kit `cards/{caption,clip,frame,hover,hover_group,tween,tip,sizes,stars,tray_button,meta_chips,origin,view,
  pointer}.rs` : présentation (tailles, fondus 200/130 ms, zones de survol).
- kit `cards/tray.rs`, `external_tray.rs`, `context_menu.rs`, `markers.rs` : présentation du modèle du moteur (ordre
  lu dans `CardOverlay` / `CARD_STATUS_ORDER`, rien de recomposé) — sauf n° 41.
- kit `cards/preview/{motion,view,mini,panel,lines,metrics,still,volume,controls,trace,host,subject,port,video,
  apply,ask,drive,leave}.rs` et `preview/external/*` : présentation et adaptateur du lecteur d'aperçu (non lus en
  entier — cf. § 1).
- browse `frame.rs`, `not_found.rs` : présentation.
- browse `home/hero/{content,controls,view,reco_actions}.rs`, `home/hero/actions.rs` : présentation (boutons, encre).
- browse `library/{banner,glow,grid,empty}.rs`, `library/bar/{anchor,active}.rs` : présentation.
- browse `lists/{controls,groups,panel,rows,tiles,selection}.rs` : présentation (selection non lue en entier).
- browse `reco/{rows,reason,side,spotlight,teaser,switch,filters,actors}.rs`, `reco/cold/view.rs` : présentation
  (actors : anti-rebond 300 ms de la recherche d'acteurs, `reco/actors.rs:24` — même valeur que le miroir web,
  `apps/web/src/mirror/screens/forYou/LikedActorsPanel.tsx:15` ; à ranger avec le n° 4).
- browse `refine/{back,card,chrome,view,drag}.rs` : présentation (envol 220 ms).
- browse `search/{header,top,people,nothing,empty,browse,groups,follow,address}.rs`, `search/palette/{frame,row,
  rows,reveal,text}.rs`, `search/external/{section,preview}.rs` : présentation.
- browse `share/*` : présentation + presse-papiers (C) ; « Copié » 2 s (`share/link.rs:97`) : B.
- browse `deletion/{bar,dialog,summary,marks}.rs` : présentation.
- browse `titles/{badge,card,card_hover,preview,saga_slot,season_rows,seasons,request,ask}.rs` : présentation et
  demandes à l'extension par le moteur (non lus en entier).
- browse `preview_port.rs` : adaptateur du lecteur d'aperçu (C) — sauf B2.
- detail `paint/*`, `text.rs`, `media/{stage,veils,poster,geometry,flight,arrival,reveal,strip,strip_dress,title,
  facts,tech,informations,overview,play_ring,viewer,viewer_strip,license,saga,episodes,episode_list,
  episode_actions,season_keys,seasons,extras_online,device,selection}.rs`, `person/{decor,hero,titles,external}.rs` :
  présentation.
- detail `clock.rs` : adaptateur (heure locale par la libc) — COPIE avouée de `tentacle-gpui-accounts/…/clock.rs`.
- detail `ask.rs`, browse `ask.rs`, kit `cards/ask.rs` : la porte (une fonction par intention), sauf n° 9.

## 6. Rust ≠ TypeScript

Écarts constatés (les deux lignes citées) :

1. **Anti-rebond de la palette** : bureau 150 ms (`apps/desktop/crates/tentacle-gpui-browse/src/search/palette/mod.rs:26`)
   contre web 90 ms (`apps/web/src/components/search/omnibox/useOmniboxData.ts:19`). Ni l'un ni l'autre dans `core/`.
   Vu par l'utilisateur : la palette du bureau répond 60 ms plus tard à la frappe.
2. **Fraîcheur de « Pour vous »** : `core/crates/tentacle-core/src/discovery/reco_query.rs:15` dit 5 min
   (`RECO_PAGE_STALE_TIME_MS`), le bureau 60 s (`apps/desktop/crates/tentacle-gpui-browse/src/reco/mod.rs:43`) et
   n'emploie pas la constante du moteur (`rg` dans `apps/desktop/crates` : aucun usage). Valeur du TypeScript non
   relue (commande avortée) : écart Rust/Rust certain, Rust/TS à vérifier.
3. **Retrait d'un titre JUGÉ de « Pour vous » au lâcher** : le TypeScript l'a
   (`packages/api-client/src/reco/recoRetirement.ts:34` `isRecoItemJudged`, `:59` `RECO_LEAVE_MS = 160`, plus
   `recoRetirementState.ts`, `useRecoHold.ts`) ; `core/` n'en a AUCUN équivalent (`rg -i "judged|retire"
   core/…/discovery` : seulement Affiner et « ne plus me proposer ») et le bureau non plus (`rg` dans
   `browse/src/reco` et `home` : rien). Vu par l'utilisateur : sur le bureau GPUI, un titre aimé, noté, vu ou mis
   dans Ma liste RESTE dans « Pour vous » jusqu'à la prochaine page servie — puis disparaît d'un coup par
   `without_removed` (`reco/visit.rs:23`), sans tenir compte du curseur. Cas en moins dans le moteur : gros manque
   pour la TV et le mobile, qui le jouent aujourd'hui.
4. **Série à compléter (« Demander » après « Lire », contrat `titles.gaps`)** : le modèle du moteur a `request`
   (`CardOverlayInput.request`), mais le kit le fixe à `None` (`cards/overlay_set.rs:31`) — le bureau n'offre le
   geste que sur la une de la recherche (`search/results.rs:94-106`), pas sur les cartes. Le web l'offre sur les
   cartes de la recherche (CLAUDE.md, `SeriesGapsScope`). Écart bureau/web, pas moteur/TS.
5. **Identité de notation** : le kit (`cards/shared.rs:91`) accepte toute valeur que `parse::<f64>` lit (0, négatif,
   `NaN`, `inf`) ; le moteur (`core/…/library/detail/ratings.rs:124-127`) et le TypeScript qu'il porte exigent un
   nombre fini > 0. Vu : une note offerte sur un titre à clé TMDB `0`, que la porte refusera.
6. **`MIN_QUERY`** : concordant — 2 partout (`core/…/extensions/remote/search.rs:24`,
   `packages/api-client/src/hooks/useExternalSearch.ts:24`, bureau `search/external/mod.rs:97`).
7. **Plafonds de la recherche** : concordants avec le web — 12 / 60 (`apps/web/src/pages/Search.tsx:32`), 8 / 40
   (`:34`), 18 hors bibliothèque (`apps/web/src/components/search/external/useExternalSearch.ts:15`), 6 épisodes et
   12 hors bibliothèque sous « Tout » (`apps/web/src/components/search/page/SearchResultsView.tsx:158`, `:161`) — mais
   aucun n'est dans `core/` (n° 1, 3, 6).
8. **Seuil de recharge d'Affiner** : concordant — 6 (`packages/api-client/src/swipe/useSwipeDeck.ts:13`, bureau
   `refine/mod.rs:28`), absent de `core/`.
9. **Rappel bandes-annonces** : concordant — 6 000 ms (`packages/api-client/src/hooks/useFicheTrailerHint.ts:9`,
   bureau `media/trailer_hint.rs:19`), absent de `core/`.
10. **Types supprimables** : concordants (`apps/web/src/components/libraryDelete/useDeletionSelection.ts:26`, bureau
    `media/delete.rs:23`), absents de `core/`.

Règles de la zone que `core/` a et dont AUCUN cas de `core/parity/` ne prouve l'égalité avec le TypeScript (d'après
la liste des fichiers de `core/parity/{library,discovery,community}`, sans les ouvrir) :
- la visite de « Pour vous » (`reco_visit.rs` : `served_page_verdict`, `has_new_reco_content`, `is_provisional`) —
  aucun cas `recoPageVisit` ;
- le démarrage à froid (`door_cold`) ;
- la suppression (`library/deletion/*` : droits, sélection, déroulé) — aucun cas ;
- la barre des bibliothèques (`catalog/browse.rs` : `Parse`, `Apply`, `has_active_filters`) — seuls
  `catalog-request`, `catalog-page`, `catalog-next-page` existent ;
- la palette et la page de recherche (`omnibox.rs`, `shape.rs`, `search_labels.rs`, `highlight.rs`) — seuls
  `search-normalize`, `search-rank`, `search-scores`, `search-fallback-term` existent ;
- la page des listes (`user_list_view.rs`, `watchlist_fate.rs`) — seuls `collection-filter`, `collection-genres`,
  `favorites-overview`, `group-items`, `group-title` existent ;
- la page d'une personne côté générique de la fiche (`cast_credits.rs`), la saga (`saga*.rs`), les versions ;
- le partage (`community/share*.rs`) — `core/parity/community` n'a que notifications et statistiques ;
- la préparation des aperçus (`trailer_preview_warm*.rs`), le bandeau d'état de « Pour vous » (`reco_banner.rs`), la
  une (`reco_spotlight.rs`), `reco_dismiss.rs`.
Couverts par un cas de parité : survol et marqueurs des cartes, badges de qualité, rangée tenue, activité et cycle de
la bannière, rangées de l'accueil, prochains épisodes, derniers ajouts, sélection de saison, cible de lecture d'une
série, identités de notation, tête « Tendances actuelles » (`wantsTrendingHead`), retrait d'un titre
(`removeRecoItem`), geste d'Affiner (`swipeGesture`, `refineReduce`), rappel bandes-annonces
(`shouldShowTrailerHint`).

## 7. Ce qui ne passe par aucune règle testée

Décisions de la zone écrites dans un rendu, une tâche ou un gestionnaire, sans essai vu dans le fichier :
- la composition des sections de la recherche et leurs seuils (`search/results.rs`) ; `withTop`
  (`search/load.rs` : ses deux essais ne couvrent que `people_of` et `items_of`) ;
- les trois anti-rebonds (`search/mod.rs:41`, `search/palette/mod.rs:26`, `library/bar/mod.rs:29`) et la boucle de
  relance hors bibliothèque (`search/external/mod.rs:115-155`) ;
- la machine du démarrage à froid (`reco/cold/mod.rs`) et l'état de la visite (`reco/visit.rs` : `Visit::show`,
  `without_removed`) ;
- le retrait « Ne plus me proposer » et ses invalidations (trois copies) ;
- la chaîne de la saison ouverte (`media/seasons_state.rs:69-94`) ;
- le plan des sections et des rangées de la fiche (`media/sections.rs`, `media/rows.rs`, `media/extras.rs`) ;
- le droit de supprimer depuis la fiche (`media/delete.rs:33-44`) et la fin d'une suppression (`deletion/run.rs`) ;
- les bascules optimistes et leurs retours arrière (carte, bannière, fiche, épisodes) ;
- « la même note recliquée la retire » (trois copies) ;
- la recharge d'Affiner et le retour de la carte sur échec d'écriture (`refine/mod.rs`) ;
- le guet de la vidéo d'aperçu (`preview_port.rs:176-225`) ;
- la préparation des aperçus : `eligible_at` et `next_batch` sont des fonctions à part (`cards/preview/warm.rs:88`,
  `:102`) mais le fichier n'a AUCUN module d'essais (`rg '#\[cfg\(test\)\]'` : rien).
Testé dans la zone : `cards/overlay_set.rs` (ordre des 16 demandes), `cards/markers.rs` (arrondi), `cards/preview/
sound.rs` (formats gardés), `cards/sizes.rs`, `lists/address.rs`, `search/load.rs` (lecture des personnes),
`media/flight.rs` (durée du vol), `share/mod.rs` (adresse d'un titre partagé).
