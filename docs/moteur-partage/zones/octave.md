# Zone Octave (la musique) — le bureau utilise-t-il le moteur ?

W = `/Users/damienrouge/Desktop/Projet - local/Tentacle-TV/.claude/worktrees/v4k-coeur-0eea55`.
Préfixes : `O/` = `apps/desktop/crates/tentacle-gpui-octave/src/`, `C/` = `core/crates/tentacle-core/src/octave/`,
`S/` = `apps/desktop/crates/tentacle-gpui-shell/src/`.

**Verdict en trois lignes.** Les RÈGLES PURES d'Octave sont bien au moteur (file, aléatoire, répétition, « lire
ensuite », fusion des ordres, plan de tenue à jour, doublons, mise en page de la recherche, portée hors ligne) : la
crate ne recopie presque aucune d'elles, et tout passe par `ask` (aucun `reqwest`, aucune socket, aucun fichier).
Ce qui manque au moteur, ce sont les PILOTES : QUAND lancer une règle, dans quel ordre enchaîner les appels, quoi
écrire sous quelle clé, quand réessayer. Ces pilotes vivent dans `O/data/` (et un peu dans `O/views/`), avec des
minuteries et des machines à états ; une TV ou un mobile branchés sur `core/` devraient tous les réécrire.
Trois fonctions que le TypeScript a et que le bureau n'a PAS du tout (le moteur a la règle, personne ne la pilote) :
la reprise du lecteur au lancement, les évènements `music:*` du serveur, l'écoute déclarée aux sessions en cours.

## 1. Couverture

**Lus en entier** : `O/lib.rs`, `launch.rs`, `prepare.rs`, `paths.rs` ; `O/player/` : `mod.rs`, `actions.rs`,
`orders.rs`, `runtime.rs`, `state.rs`, `energy.rs` ; `O/audio/` : `mod.rs`, `port.rs`, `control.rs`, `deck.rs`,
`desktop_audio.rs`, `desktop_events.rs`, `desktop_fade.rs`, `level.rs` ; `O/data/` : `door.rs`, `mod.rs`,
`queries.rs`, `known.rs`, `scope.rs`, `offline.rs`, `offline_sync.rs`, `offline_collection.rs`,
`offline_release.rs`, `kept_sources.rs`, `order_outbox.rs`, `playlist_add.rs`, `playlist_pending.rs`,
`pending_totals.rs`, `likes.rs`, `visits.rs`, `search_history.rs`, `search_external.rs`, `playlist_pick.rs`,
`playlist_removal.rs`, `bulk_add.rs`, `list_view.rs`, `import_into.rs`, `playlist_manage.rs`, `for_you.rs`,
`shelves.rs`, `first_screen.rs`, `music.rs` ; `O/views/search_flow.rs`, `views/import_playlist.rs` ;
`O/shell/device_link.rs` ; `S/octave_switch.rs`, `S/queue_ring.rs`.

**Lus en partie (les lignes qui décident)** : `O/views/liked.rs` (1-110), `search_suggest.rs` (1-130),
`resume_card.rs` (1-120), `device.rs` (1-130), `library_chrome.rs` (12-38), `settings_shared.rs` (14-62),
`search_results.rs` (20-60), `home_parts.rs` (192-228), `album.rs` (180-196), `artist.rs` (40-62) ;
`O/components/quick_add.rs` (12-45), `collection_menu.rs` (50-82), `track_menu/mod.rs` (184-232) ;
`O/shell/first_visit.rs` (18-66).

**Seulement parcourus par `rg`** (Duration, const, `device::`, capacités, tri, minuteries, `door::ask`,
`MusicCall`) : le reste de `O/views/` (≈ 30 fichiers), de `O/components/` (≈ 40) et de `O/shell/` (≈ 25, dont
`dock.rs`, `queue_panel.rs`, `transport.rs`, `crossfade_dial.rs`, `ocean/`).

**Non lus** : `O/data/models.rs`, `playlist_models.rs` (sauf `shared`, 59-66), `art.rs`, `art/sources.rs`,
`extension.rs`, `tint.rs`, `playlist_sharing.rs` ; `O/theme.rs` ; `O/player/energy_bench.rs` ; tous les
`*_tests.rs` et `audio/test_kit.rs` ; `O/components/track_menu/rows.rs`, `components/selection/*` (seulement `rg`).
Côté moteur : je n'ai lu que des EN-TÊTES et des signatures de `C/` (pas le corps des règles), et aucun fichier de
cas de `core/parity/octave/` (seulement leurs noms et un `rg` par mot-clé). Côté TypeScript : `autoSync.ts`,
`syncSignals.ts`, `addPlace.ts` lus ; le reste par `rg` des constantes.

## 2. Constats A / A-bureau

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée dans core/ | coût |
|----|---------------|---------------|-------------------|------------------------|------|
| 1 | `O/data/offline_sync.rs:54`, `:65`, `:85` (délai `:19`) | **QUAND la tenue à jour des playlists gardées tourne** : relevé complet à la PREMIÈRE lecture de la musique gardée (`after_reload`) et quand on allume le réglage (`:46`) ; la playlist touchée, 2 s après le dernier geste (`SIGNAL_DELAY`) ; la règle rejouée quand le nombre de titres complets change. Garde : réglage ≠ « 0 », `surface.visible` et `surface.library` (`:86-92`), seules les playlists gardées `playlist:jf:<id>` (`:95-105`), un passage à la fois (`again`, `:113-118`). **Aucun relevé à la reconnexion, aucun test de connectivité.** | Le PASSAGE seulement : `C/door/offline_sync.rs:187` (`run`). Le pilote (`autoSync.ts`, `syncRunner.ts`) n'y est pas. | `C/offline/` : un pilote `sync_driver` (état + minuterie + évènements : `opened`, `signal(playlist)`, `transferred`, `reconnected`) | moyen |
| 2 | `O/player/runtime.rs:181-210` (absence) | **Les évènements `music:*` du serveur ne vont nulle part** : le bureau n'écoute que `engine`, `playerChanged`, `queueChanged`, et n'envoie jamais l'intention `musicEvent`. Une playlist gardée modifiée depuis un AUTRE appareil, un cœur posé ailleurs, un titre d'extension résolu (`music:resolved`), des attentes changées (`music:pending`) : rien ne bouge avant le prochain relevé complet (le lancement suivant). | Partiel : `C/door/extension.rs:226` ne traite que `music:resolved` et `music:provider` ; aucun `music:playlist`, `music:userdata`, `music:library`, `music:pending` dans `core/` (`rg` : 0). | `C/` : recevoir le canal de session et jouer `syncSignals` (cf. n° 1) + invalidations | moyen à gros (**A ?** : je n'ai pas cherché si un autre domaine de `core/` tient déjà la socket de session) |
| 3 | `O/player/runtime.rs:147-179` et `:273-284` (absence) | **La reprise du lecteur n'existe pas au bureau** : à l'attache, aucun `liveRestore` ; en quittant, `clear`. Ni clé `tentacle_octave_player`, ni cadence de sauvegarde. | La règle oui : `C/door/live.rs:202` (`live_save`), `:231` (`live_restore`), `C/resume.rs`. Ni la clé, ni le carnet par identité, ni QUAND sauver (TS : `packages/api-client/src/music/player/playerResume.ts:20` 30 s en lecture, `:22` 800 ms après un changement, plus `pagehide`). | `C/resume/` : pilote de sauvegarde (clé, identité, cadence) + restauration à l'attache | moyen |
| 4 | `O/player/runtime.rs:135-140`, `:273` | **Quitter Octave arrête la musique** (`route` hors `/octave` → `clear`). | non | `C/mode/` (règle « le mode s'éteint → le lecteur se vide »), ou trait de plateforme | petit — **A ?** : vrai aussi sur le web (`OctavePlayerProvider` démonté), sans doute faux sur mobile (écoute en arrière-plan) : à trancher par plateforme |
| 5 | `O/data/order_outbox.rs:41-64`, `:67-69`, `:115-154`, `:202-231`, `:285-292` | **Le pilote de la file d'envoi des ordres** : carnet par identité `serveur|compte` sous `tentacle_octave_order_outbox` ; ce qui est un REFUS (`server_forbidden`, `server_not_found`, `octave_*` → retiré) contre un échec de transport (gardé) ; une cible = un envoi en vol, le suivant fusionné ; rejeu à chaque passage en ligne ; `seq = max(dernier + 1, maintenant)` (`:250`) ; le relevé frais d'une playlist sans ses rangées `pending:` (`:134`). | Les règles pures : `C/lists/order_outbox.rs:75` (enqueue), `:102` (settle), `:119` (defer), `:162`, `:220` (rejeu). Le pilote non. | `C/lists/` : `order_outbox_driver` (stockage par `Storage`, couloirs, rejeu sur `connectivity`) | moyen |
| 6 | `O/data/kept_sources.rs:26-48`, `:51-74` | **Remettre au lecteur les copies gardées** : filtre `status == "complete"`, redonné quand l'ensemble des clés change ; pour chaque titre, `offline.musicSource` → `octave.offlineSource` → `player.kept`. Le bureau fait la navette entre DEUX domaines du moteur. | Les trois intentions existent ; l'enchaînement non. | `C/door/offline_live.rs` (ou `player/host_sources.rs`) : le moteur le fait seul à chaque fin de transfert | moyen |
| 7 | `O/data/search_history.rs:97-117`, `:120-164`, `:18-19`, `:37-45` | **Compte ou appareil** : lecture de la capacité `octave.searchHistory`, versement UNE fois de l'historique de l'appareil au compte (`!synced && has_some`, `:150`), miroir après chaque geste ; plafonds 8 recherches / 6 titres recopiés. | Opérations d'appareil : `C/search_history_device.rs:53`, `:67`, `:77` ; plafonds DOUBLON de `C/search_history_device.rs:21-22` (mêmes valeurs : 8, 6). L'aiguillage compte / appareil non. | `C/search_history.rs` : une intention `searchHistory` qui aiguille elle-même | petit à moyen |
| 8 | `O/views/search_flow.rs:39-87`, `:97-150` ; `O/data/search_external.rs:16`, `:18`, `:36`, `:42-52`, `:163-179`, `:188-190` | **Le déroulé d'une recherche avec l'extension** : machine à états (attente, page sûre, plafond), `REVEAL_CAP_MS` 1 500, 16 pages au plus, 20 par page, curseur suivant, page « montrable » (finie, ou non provisoire, ou échec), 3 premiers titres annoncés une fois. | non (`C/extension/browse.rs` : la recherche et la fusion ; `C/pages/search_layout.rs` : la mise en page). TS : règles PURES partagées — `packages/shared/src/octave/pages/revealModel.ts:17`, `resultsPrefetch.ts:13`. | `C/pages/reveal.rs` (règle pure) + une intention « recherche progressive » qui émet des évènements | moyen |
| 9 | `O/prepare.rs:35-39`, `:127-139`, `:195-223` | **Disponibilité d'Octave** : une panne se redemande après 5 s, 30 s, 2 min puis s'arrête ; `config_known` (en direct : oui ; avec serveur : `provider` rendu, ou une fonction Tentacle disponible dans un registre établi). L'en-tête dit « aucune règle ici ». | La décision finale oui (`C/mode/stay.rs:37`, `:57`, `:66`) ; les FAITS qu'on lui donne et les relances non. | `C/mode/` : `availability` (relances + `config_known` lus par le moteur lui-même) | petit à moyen |
| 10 | `O/launch.rs:82-91`, `:95-100`, `:76` | **Le mode gardé pour « last »** : Octave → « 1 », page de Tentacle hors accueil → clé retirée, accueil → inchangé ; écrit directement sous `tentacle_octave_mode`. | DOUBLON de `C/mode/startup.rs:53` (`tentacle_page_ends_mode`, servi par `modePath`, `C/door/mode.rs:187`) et de `C/mode/page.rs:30` (`is_octave_path`). Même sens à la lecture des signatures ; corps non comparé. | utiliser `modePath` ; écrire la clé par le moteur | petit |
| 11 | `O/data/offline_sync.rs:40` ; `O/views/library_chrome.rs:24-31` ; `O/components/quick_add.rs:21-30` ; `O/views/settings_shared.rs:47-58` ; `O/shell/first_visit.rs:33`, `:59` ; `O/views/settings.rs:112` ; `O/shell/appearance.rs:19` | **Réglages d'appareil relus et réinterprétés par la vue** au lieu de `deviceSettings` : tenue à jour (≠ « 0 »), tri des albums (défaut `recent`), dernière playlist (rognée, non vide), démarrage (`last` = clé effacée), repère vu (« 1 »), Liquid Glass d'Octave (absent ou « true »), thème. | DOUBLONS de `C/mode/settings.rs:104`, `:80`, `:72`, `:98`, `:89`, `C/mode/startup.rs` (`parse_octave_startup`) — tous servis par `C/door/device_settings.rs:94`. | passer par `deviceSettings` (lecture ET écriture `set`) | petit (×7) |
| 12 | `O/data/playlist_pick.rs:69-71`, `:84`, `:132-136` ; `O/data/playlist_add.rs:29-37` ; `O/data/playlist_models.rs:59-66` | **La place d'un ajout (`music.addOnTop`)** : en tête si le serveur date l'ajout ET playlist non partagée, sinon la fin ; titre d'extension : 0, sinon `track_count`. « Partagée » recalculée ici (rôle `member` ou des membres). | DOUBLON de `C/lists/shelves.rs:241` (`add_place`, intention `AddPlace`, `C/door/library.rs:263`). Même règle que `packages/shared/src/octave/lists/addPlace.ts:17`. | appeler `AddPlace` ; mieux : `InsertEntries` sans position = le moteur place | petit |
| 13 | `O/data/playlist_pick.rs:79-118`, `:163-180`, `:190-198` | **Le parcours d'un ajout** : plan des doublons, puis question si doublon ; tout / sans doublons ; nom d'une playlist neuve rogné à 200 ; un titre sans élément Jellyfin part chez l'extension. | Les doublons oui (`selection` › `bulkAdd`, `pickAdd`). Le parcours non. | `C/selection/` : une intention « ajouter à une playlist » qui rend `asks_duplicate` | moyen |
| 14 | `O/data/bulk_add.rs:86-98` | **Repli quand le moteur se tait** : doublon par l'élément Jellyfin SEUL (pas « même morceau »). Une seconde règle, différente de la première. | non (c'est le contournement d'un refus du moteur) | à supprimer (une erreur du moteur doit se voir) | petit |
| 15 | `O/data/offline_release.rs:12-45` | **Ce qu'une playlist supprimée libère sur l'appareil** : la collection `playlist:jf:<id>` (identifiants comparés sans tirets ni casse) et les fichiers qu'aucune AUTRE collection ne retient. Pure, testée (`:72`). | La brique oui (`C/offline/kept.rs:203`, `is_held`) ; la règle non. TS : `apps/web/src/music/octave/playlists/offlineRelease.ts`. | `C/offline/kept.rs` : `release_of_playlist` + l'appel dans `DeletePlaylist` | petit |
| 16 | `O/data/offline.rs:21-22`, `:137-143`, `:244-248` ; `O/data/offline_sync.rs:21` | Espace libre inconnu = `i64::MAX / 4` (le moteur ne refuse donc jamais d'avance) ; relecture au plus 1 fois par seconde pendant un transfert ; forme de la collection d'un titre seul (`track:<clé>`, sorte `track`). | non | `C/door/offline_keep.rs` : l'espace libre lu par le moteur ; la collection d'un titre seul composée par lui | petit |
| 17 | `O/data/playlist_pending.rs:18-60` ; `O/data/pending_totals.rs:20`, `:34-42`, `:76-85` ; `O/views/liked.rs:32`, `:36-66` | **Les attentes de l'extension mêlées aux listes** : qui demander, filtre `playlistAdd` de CETTE playlist, puis `mergePlaylist` / `mergeLiked` ; total d'une carte = Jellyfin + attentes, relu toutes les 30 s ; « Titres likés » ENTIERS : 50 pages de 200 au plus. | Les fusions oui (`C/lists/pending_playlist.rs:64`, `pending_liked.rs`). L'enchaînement, la fraîcheur de 30 s et la borne des pages non. | `C/door/lists.rs` : `playlist` et `liked` rendus déjà fusionnés ; `playlistTotals` | moyen |
| 18 | `O/data/playlist_removal.rs:24-50`, `:65-112`, `:116-153` | **Retirer et annuler** : rangées reconstruites, attentes annulées d'abord, entrées retirées une à une, ARRÊT au premier refus, annulation dans l'ordre du moteur ; position d'une attente rejouée = `i32::MAX` par défaut (`:139`). | Le plan oui (`selection` › `removal`, `restoreOrder`). La séquence non. | `C/selection/removal.rs` : `removeTracks` / `restore` qui exécutent | moyen |
| 19 | `O/data/import_into.rs:17`, `:111-149`, `:206-212` | **Remplir une playlist depuis un album** : lots de 500, première suite avec la création, seuls les titres `availability == "library"`, nom = l'album sinon le repli, rogné à 200. | non. TS : `packages/api-client/src/music/import/playlistFill.ts:39` (500). `C/net/duplicate.rs:14` a son propre lot de 500 pour dupliquer. | `C/import/` : `fill_playlist` | petit à moyen |
| 20 | `O/data/playlist_manage.rs:16-34`, `:108-111` | Ce qui part d'une modification de détails (seulement ce qui a changé, jamais un nom vide ; 200 / 1 000 caractères) ; nom d'une copie rogné à 200. Pure, testée (`:133`). | non | `C/lists/` ou `C/pages/` | petit |
| 21 | `O/data/likes.rs:53-59`, `:64-103` | Qui a un cœur (élément Jellyfin, ou identifiant d'extension) ; état optimiste rendu au refus ; un cœur d'extension « en attente ». **Aimer un titre ne signale pas « Titres likés » gardée** (le TS le fait par `music:userdata`). | non | `C/lists/` : `can_like` ; le signal relève du n° 1 | petit |
| 22 | `O/data/list_view.rs:19`, `:39-41`, `:79`, `:158-160` | Tris décroissants d'office ; préférence par défaut quand rien n'est lisible (`custom`, `asc`) ; `newcomers = "end"` pour une playlist partagée. | `default_direction` : DOUBLON de `C/lists/list_order.rs:69` (corps non comparé). `newcomers` : le moteur l'attend en entrée (`C/lists/list_order.rs:149`), le bureau le décide. | `listView` reçoit `sharing`, le moteur choisit `newcomers` | petit |
| 23 | `O/data/for_you.rs:88`, `:113-125` | Clé de contexte d'un mix (`home:mix:<id>` — elle entre dans la file) ; mosaïque : quatre pochettes distinctes, sinon la première seule. | non (`C/library/mosaic.rs` existe pour les playlists ; pas pour un mix) | `C/pages/` | petit |
| 24 | `O/views/search_suggest.rs:20-21`, `:75-90` | Suggestions : 90 ms d'attente, 6 résultats de bibliothèque, candidats rangés artistes → titres → albums avant la règle du moteur. | La règle finale oui (`C/pages/suggestions.rs`). TS : `packages/api-client/src/music/octave/useOctaveSuggestions.ts:18` (90). | `C/pages/suggestions.rs` : l'intention fait elle-même la recherche | petit |
| 25 | `O/views/resume_card.rs:20`, `:75-80` | « Reprendre » : posée seulement si un titre gardé est en pause dans les 1 500 ms après l'arrivée, puis tenue. | non. TS partagé : `packages/shared/src/octave/pages/homeModel.ts:43`. | `C/pages/` : `resume_shown` | petit |
| 26 | `O/views/import_playlist.rs:153-157`, `:185-189`, `:220-283` | Voies d'import offertes (lien : capacité ET pas de playlist cible) ; entrée prête ; suivi : jamais moins de 250 ms, 2 s après un raté, abandon après 30 ratés. | Le rythme oui (`pollMs` du moteur) ; les ratés et les voies non. | `C/import/flow.rs` | petit |
| 27 | `O/views/search_results.rs:24-27` ; `O/views/artist.rs:23-24` | Combien montrer : 8 titres, 12 albums, 6 artistes, 6 playlists ; titres d'un artiste 5 repliés / 10. | non. TS : `packages/shared/src/octave/pages/artistModel.ts:24-25` (5, 10) ; `revealModel.ts:24-25` (8 bibliothèque, 10 extension). | `C/pages/search_layout.rs`, `C/pages/` | petit |
| 28 | `O/components/track_menu/mod.rs:190-211` | Quelles lignes a le menu d'un titre (« Ajouter à une playlist » si cœur possible ; « Retirer d'une playlist » si élément Jellyfin ET une playlist modifiable). | non pour un titre (collections : `C/pages/collection_actions.rs` ; sélection : `C/selection/actions.rs`) | `C/pages/track_actions.rs` | petit à moyen (fichier lu en partie) |
| 29 | `O/audio/desktop_fade.rs:46`, `:94`, `:98`, `:25-28` | **Seuils du fondu dans l'adaptateur mpv** : départ quand `position ≥ durée − fondu` ; à la MOITIÉ le titre qui arrive devient le courant (`advanced` part au moteur : rapports et file en dépendent) ; fin à 1. Gains cos / sin. | Gains : DOUBLON de `C/pages/crossfade.rs:92`, `:97` (même formule). La durée oui (`planned_crossfade_ms`, `:79`). Le départ et la bascule à mi-chemin non. | `C/player/fade.rs` : le calendrier d'un fondu (`start_at`, `handoff_at`) ; le port n'applique que des volumes | moyen |
| 30 | `O/audio/desktop_audio.rs:183-195`, `:238-241` ; `O/audio/desktop_events.rs:11`, `:40-53`, `:89-98` | Préchargement : sans fondu et mêmes en-têtes → dans la liste de mpv (sans blanc) ; sinon RETENU et ouvert à la fin ; une position toutes les 250 ms ; fin de file → `ended` et cœurs rendus ; `swapSource` reprend à la position courante. | non | **A-bureau** pour la retenue par en-têtes (propre à mpv) ; **A** pour le pas de 250 ms et la reprise de `swapSource` → `C/player/engine.rs` | petit |
| 31 | `O/audio/control.rs:22-56` | Options de mpv : cache 48 Mio devant / 16 derrière, 20 s d'avance, `cache-pause-wait` 0,5 s, délai réseau 15 s, `gapless-audio=weak`, `replaygain-clip=yes` sans mode `replaygain` (donc **aucune normalisation du volume**), `volume-max` 100. | non | **A-bureau** (pur, une fonction ; non testé) ; le délai réseau de 15 s est **A ?** s'il doit valoir partout | petit |
| 32 | `O/player/energy.rs:17-21`, `:75` | Houle : relevé toutes les 200 ms, énergie gardée 3 s, arrêt après 600 ms sans dessin. | La règle d'énergie oui (`C/pages/energy.rs`). TS (web) : `apps/web/src/music/octave/motion/oceanEnergyStore.ts:18`, `:24` (200, 3 000). | **A-bureau** : global + minuterie, ni pur ni testé | petit |
| 33 | `O/player/runtime.rs:157-165`, `:216`, `:252-261` | À l'attache : `clientFetch` allumé avec `directStreams`, puis `crossfadeMs` relu et reposé ; « une musique joue » = `wants_play && current` ; position glissée depuis la dernière nouvelle, bornée à la durée. | non | attache : `C/player/start.rs` (le moteur lit son réglage seul) ; le reste **A-bureau** | petit |
| 34 | `O/data/scope.rs:39-51` | Portée par défaut avant la réponse du moteur (cinq destinations, tout permis). | DOUBLON de `C/mode/scope.rs:33` (`octave_scope(false)`) | réponse synchrone ou valeur exportée par `tentacle-client` | petit |
| 35 | `O/data/search_history.rs:237-245` | La requête d'un contexte de file (`search:<q>`, suffixes `:side`, `:tracks`). Pure, testée. | non | `C/queue/context.rs` | petit |
| 36 | `O/shell/first_visit.rs:22`, `:44-66` | Le repère de première visite : 900 ms, jamais sous une feuille, un menu ou une fenêtre ; marqué vu en paraissant. | La clé oui (`C/mode/settings.rs:65`). | **A-bureau** (pas pur, pas testé) | petit |
| 37 | `S/queue_ring.rs:20` | Pas de bouton des transferts en session de profil. | hors de ma zone (hors ligne) : à rapprocher de `offlineOwner` | — | petit |

Décompte : **A = 33 lignes** (n° 1 à 30, 33, 34, 35 — petit 19, petit à moyen 4, moyen 9, moyen à gros 1) ;
**A-bureau = 3 lignes entières** (n° 31, 32, 36) **et 2 en partie** (n° 30, 33) ; **A ?** = 3 (n° 2 pour le coût, n° 4,
n° 31 pour le délai réseau) ; n° 37 renvoyé à la zone hors ligne.

### Réponses aux questions posées

- **File (ordre, aléatoire, répétition, enchaînement, « lire ensuite »)** : tout au moteur. `O/player/actions.rs`
  n'envoie que des gestes (`playList`, `playShuffled`, `queue` › `playNext`, `enqueue`, `setShuffle`,
  `cycleRepeat`) ; `O/player/state.rs` ne fait que lire. Rien à déplacer. Seul reste : `actions.rs:77` lit l'état
  local pour inverser l'aléatoire (un `toggleShuffle` au moteur serait plus sûr — petit).
- **Reprise** : n° 3 — absente du bureau, règle orpheline au moteur.
- **Playlist gardée à qui l'on ajoute un titre** : QUOI transférer = le moteur (`offlineSyncRun`) ; QUAND = le
  bureau (n° 1), et seulement pour un geste fait SUR CE BUREAU (`playlist_changed` appelé en
  `playlist_pick.rs:48`, `playlist_add.rs:81`, `playlist_removal.rs:18`, `order_outbox.rs:164`,
  `import_into.rs:156`). Un ajout fait ailleurs : pas avant le prochain lancement (n° 2).
- **Titres manquants au lancement** : relevé complet à la première lecture de la musique gardée — donc à la
  première vue d'Octave qui la demande, pas au lancement de l'application (n° 1).
- **Fichier du serveur de meilleure qualité** : le moteur compare (`C/offline/sync_plan.rs`, `WantedForm`,
  appelé par `C/door/offline_sync.rs`) ; le bureau ne compare rien. Corps non lu.
- **Ordre personnalisé, ajout « en haut »** : l'ordre au moteur ; l'envoi piloté par le bureau (n° 5) ; la place
  recopiée (n° 12).
- **Droits (`octave.rights`)** : le bureau n'appelle JAMAIS `musicRights` (`C/door/account.rs:23`,
  `C/rights.rs`) : ni « ajouts restants aujourd'hui », ni droit d'acquérir, ni droit de garder hors ligne un
  titre hors bibliothèque ne sont lus par la crate (`rg` : 0). Soit le moteur les applique en interne (non
  vérifié), soit la fonction manque. À vérifier avant la TV et le mobile.
- **Historique de recherche** : n° 7.
- **Sessions pilotées à distance** : rien. Le bureau n'appelle jamais `declaredPlayback`
  (`C/declared.rs:90`, `:138` ; `C/door/account.rs:81`) : une écoute d'Octave sur le bureau ne paraît pas dans
  les sessions en cours et ne se pilote pas. `AudioNews::Remote` existe (`O/audio/port.rs:86`) mais rien ne
  l'émet (commentaire : « pas encore branchée dans GPUI »).
- **Natif de l'écoute** : n° 29, 30, 31.

## 3. Appels hors de la porte

Aucun `reqwest`, aucune socket, aucun `std::fs`, aucun accès à `tentacle_core::…` dans la crate (`rg` sur
`tentacle_core|reqwest|std::fs|File::|TcpStream|tungstenite|tokio::` : une seule occurrence, un commentaire,
`O/shell/range.rs:154`). Tout passe par `tentacle_client::Client::ask`.

| fichier:ligne | ce qu'il fait | classe |
|---------------|---------------|--------|
| `O/data/door.rs:10-16` | Intention d'Octave écrite en JSON puis typée (`OctaveIntent`) : la porte, mais sans le filet du compilateur. Vécu : `offline_sync.rs:120` (« `free_bytes` … `freeBytes` la faisait refuser en silence »). | C (risque : un champ mal nommé = refus muet) |
| `O/data/music.rs:16-22` | `OctaveIntent::Music(MusicCall)` typé. | C |
| `O/data/offline.rs:202-208`, `offline_release.rs:54-60`, `kept_sources.rs:20-24` | Intentions du domaine `offline` (`musicRemove`, `musicSource`) en JSON. | C |
| `O/audio/desktop_audio.rs:54-61` | `MpvCore::create` (libmpv, par la crate du lecteur). | C |
| `O/audio/deck.rs:101` | `loadfile <url>` : l'adresse et les en-têtes rendus par le moteur, joués tels quels. | C |
| `O/audio/mod.rs:30` | Lit `TENTACLE_OCTAVE_BENCH_TRACE` (banc). | C |

## 4. Clés de stockage

Toutes par `tentacle_gpui_kit::device` (stockage de l'appareil). « Même clé TS » = trouvée par `rg` dans
`packages/` ou `apps/{web,mobile}/src`.

| clé | fichier:ligne | format écrit par le bureau | TypeScript : même clé, même format ? |
|-----|---------------|----------------------------|--------------------------------------|
| `tentacle_octave_mode` | `O/launch.rs:19`, `:95-99` | « 1 » ou absente | oui (`packages/shared/src/octave/mode/octaveStorageKeys.ts:8`) ; format non comparé |
| `tentacle_octave_launch` | `O/prepare.rs:28`, `:152-156` | JSON `{ "owner": "<serveur>|<compte>", "available": bool }` | oui (`octaveStorageKeys.ts:12`) ; LU par le moteur (`modeLaunch`), ÉCRIT par le bureau |
| `tentacle_octave_startup` | `O/views/settings_shared.rs:18`, `:47-58` ; aussi `tentacle-gpui-accounts/src/settings/octave_startup.rs:13` | « octave », « tentacle » ; « last » = clé effacée | oui (`octaveStorageKeys.ts:10`, `apps/web/src/music/octave/mode/octaveStartupStore.ts:12`) |
| `tentacle_octave_offline_autosync` | `O/data/offline_sync.rs:18`, `:41-45` | « 1 » / « 0 » ; absente = allumé | oui, même format (`apps/web/src/music/octave/offline/autosync/autoSyncStore.ts:5-10`) |
| `tentacle_octave_order_outbox` | `O/data/order_outbox.rs:22`, `:42-63` | JSON `{ "<serveur>|<compte>": [ { target, write, seq, deferred? } ] }` (les éléments viennent du moteur) | oui (`packages/api-client/src/music/orderOutbox/orderOutbox.ts:36`) ; forme du carnet non comparée ligne à ligne |
| `tentacle_octave_recent_visits` | `O/data/visits.rs:13`, `:23`, `:34` | chaîne opaque rendue par le moteur (`recordVisit` › `stored`) | oui (`packages/shared/src/octave/pages/recentVisits.ts:13`) |
| `tentacle_octave_last_playlist` | `O/components/quick_add.rs:15` ; écrit `O/data/playlist_pick.rs:41-45` | identifiant Jellyfin nu | oui (`packages/api-client/src/music/octave/actions/lastPlaylist.ts:11`) |
| `tentacle_octave_album_sort` | `O/views/library_chrome.rs:15`, `:25`, `:34` | « recent », « name », « year » | oui (`packages/shared/src/octave/pages/libraryModel.ts:37`) |
| `tentacle_octave_intro_seen` | `O/shell/first_visit.rs:20`, `:33`, `:59` | « 1 » | oui (`apps/web/src/music/octave/shell/firstVisitHint.ts:13`) |
| `tentacle_octave_theme` | `O/shell/appearance.rs:11`, `O/views/settings.rs:53`, `:204` ; aussi `tentacle-gpui-accounts/src/settings/octave_appearance.rs:17` | « same », « light », « dark » | oui (`packages/shared/src/octave/octaveDeviceSettings.ts:12`) |
| `tentacle_octave_liquid_glass` | `O/views/settings.rs:112` (clé : `tentacle-gpui-kit/src/glass/setting.rs:24`) | « true » / autre ; absente = allumé | oui (`octaveDeviceSettings.ts:21`) ; valeurs non comparées |
| `tentacle_octave_crossfade` | `O/views/settings_crossfade.rs:15`, `:23-32` (constante de `tentacle_client`) | millisecondes, entier en texte | oui (`packages/shared/src/octave/engine/crossfadeSetting.ts:12`) |
| `tentacle_octave_recent_searches`, `…_recent_search_tracks`, `…_search_history_synced` | cités `O/data/search_history.rs:3` ; lus et écrits par le MOTEUR | — | oui (`packages/shared/src/octave/pages/recentMusicSearches.ts:11`, `searchHistoryDevice.ts:17`, `:19`) |

**Clés que le TypeScript a et que le bureau (et `core/`) n'ont pas** : `tentacle_octave_player` (reprise —
`packages/api-client/src/music/player/playerResumeStore.ts:14` ; n° 3) ; `tentacle_octave_volume`
(`apps/web/src/music/octave/player/OctavePlayerProvider.tsx:31` : le volume du bureau repart donc à 1 à chaque
lancement, `O/audio/desktop_audio.rs:82`) ; `tentacle_octave_page` (page où l'on était : `core/` a la clé,
`C/mode/mod.rs:30`, le bureau ne l'écrit jamais) ; `tentacle_octave_skip_launch_pin` ; `tentacle_octave_search_listens`
(`packages/shared/src/octave/pages/searchListens.ts:16`) ; `tentacle_octave_greeting` (web).

## 5. B et C

- `O/components/` (45 fichiers) : présentation (cartes, rangées, menus, pochettes, glisser). Sauf n° 28
  (`track_menu`) et la clé de `quick_add.rs` (n° 11).
- `O/shell/` : présentation (rail, quai, feuille « En cours », panneau de file, houle `ocean/`, cadran du fondu,
  teinte d'ambiance). Sauf n° 36 ; `shell/crossfade_dial.rs:17` recopie les crans 0, 2…12 s (le moteur a
  `crossfade_stops`, `C/pages/crossfade.rs:102` — DOUBLON probable, fichier non lu).
- `O/views/` : présentation et fraîcheur de cache (`FRESH` 30 / 60 / 300 s : repris des `staleTime` du web — B).
  Sauf n° 8, 17, 24, 25, 26, 27.
- `O/theme.rs`, `O/paths.rs` : présentation / adresses (`paths.rs` recopie les adresses de `C/mode/paths.rs` ;
  routage de bureau — B).
- `O/data/art.rs`, `art/sources.rs`, `tint.rs`, `known.rs`, `first_screen.rs`, `queries.rs`,
  `offline_collection.rs` : caches et préchargements d'écran (B / A-bureau ; `art*`, `tint` non lus).
- `O/data/models.rs`, `playlist_models.rs`, `for_you.rs`, `music.rs` : lecture des réponses en modèles de vue (B ;
  `models.rs` non lu — il porte `external_id`, l'analyse de `ext:<extension>:<id>`, à rapprocher de `C/keys.rs:17`).
- `O/audio/` : adaptateur libmpv (C) — sauf les seuils des n° 29, 30, 31.
- `O/player/orders.rs`, `state.rs`, `actions.rs` : traduction ordre ↔ port, lecture d'instantané, gestes (C / B).
- `S/octave_switch.rs` : présentation (la bascule ; 2 s de tenue = animation). `S/queue_ring.rs` : présentation,
  sauf n° 37.

## 6. Rust ≠ TypeScript

Constantes comparées (les deux lignes lues par `rg`) — **égales** :

| règle | core/ | TypeScript |
|-------|-------|------------|
| Retour au début d'un titre (3 s) | `C/queue/model.rs:16` | `packages/shared/src/octave/queueModel.ts:50` |
| Reprise : 200 titres, 20 d'historique | `C/resume.rs:20`, `:22` | `packages/shared/src/octave/octaveResume.ts:18`, `:20` |
| Marge d'expiration d'une source (10 s) | `C/player/sources.rs:20` | `packages/shared/src/octave/sourceCache.ts:48` |
| Fondu : 2 à 12 s, défaut 5 s, plancher 1 s, recouvrement 0,62 | `C/pages/crossfade.rs:17-26` | `packages/shared/src/octave/engine/crossfadeRules.ts:20-32`, `crossfadeControl.ts:50` |
| Écoute menée au bout (0,9) | `C/player/reports.rs:11` | `packages/shared/src/octave/playbackReports.ts:43` |
| Historique : 20 au compte, 8 sur l'appareil, 8 / 6 montrés | `C/search_history.rs:26`, `C/search_history_device.rs:19-22` | `packages/shared/src/music/musicSearchHistory.ts:32`, `packages/shared/src/octave/pages/searchHistoryDevice.ts:21`, `:55-56` |
| Visites : 12 | `C/pages/visits.rs:9` | `packages/shared/src/octave/pages/recentVisits.ts:14` |
| Suggestions : 8 ; titres de côté : 6 ; requête ≥ 2 | `C/pages/suggestions.rs:12`, `C/pages/search_layout.rs:22`, `C/extension/browse.rs:21` | `packages/shared/src/octave/pages/suggestionModel.ts:44`, `searchLayout.ts:45`, `packages/api-client/src/pluginMusic/useMusicSearch.ts:21` |
| Plan de tenue à jour : 4 sauts ; likés : 5 000 | `C/offline/sync_plan.rs:48`, `C/door/offline_sync.rs:38` | `packages/offline-core/src/music/syncPlan.ts:80`, `syncInputs.ts:49` |
| Place d'un ajout | `C/lists/shelves.rs:241-247` | `packages/shared/src/octave/lists/addPlace.ts:17-19` |

**Écarts trouvés** :

1. **Rapports de progression, app derrière.** `C/player/reports.rs:10` n'a QUE `PROGRESS_EVERY_MS = 15_000`
   (aucun « background », `rg` : 0). `packages/shared/src/octave/playbackReports.ts:33-41` a 15 s au premier
   plan, **60 s** app derrière (`BACKGROUND_PROGRESS_EVERY_MS`), et des battements (55 s, 45 s, 95 s). Un mobile
   branché sur `core/` rapporterait toutes les 15 s écran éteint : la batterie du lot « bat » (08/11) reperdue.
2. **Tenue à jour : quand.** `packages/offline-core/src/music/autoSync.ts:7-12`, `:32-34` : relevé complet au
   démarrage ET à la reconnexion, arrêt hors ligne (`connectivity === "online"`), réveil par `music:*`
   (`syncSignals.ts:22-36`). Bureau Rust (`O/data/offline_sync.rs:54-62`, `:85-92`) : ni reconnexion, ni test de
   connectivité, ni `music:*`. `core/` : rien (le pilote n'y est pas). L'utilisateur voit : un titre ajouté
   depuis le téléphone à une playlist gardée sur le bureau n'y arrive qu'au lancement suivant ; un cœur posé sur le
   bureau n'entre pas dans « Titres likés » gardée avant ce même relevé.
3. **Attentes de l'extension dans la tenue à jour.** `C/door/offline_sync.rs:13-15` le dit lui-même : « Pas
   encore : les attentes de l'extension […] et les jumeaux Jellyfin ». Le TypeScript les lit
   (`autoSync.ts:51-54` : `readPending`, `readTwins`). Une playlist gardée qui contient des titres d'extension
   reste telle quelle côté Rust ; une copie d'extension n'est jamais remplacée par sa version de la bibliothèque.
4. **Reprise du lecteur** : TypeScript, sauvegarde toutes les 30 s en lecture et 800 ms après un changement
   (`packages/api-client/src/music/player/playerResume.ts:20`, `:22`) ; Rust : règle sans pilote ni clé (n° 3).
5. **Résultats montrés** : le bureau recopie 6 artistes (`O/views/search_results.rs:26`) comme le web
   (`apps/web/src/music/octave/search/SearchAllView.tsx:21`) ; le mobile en montre 8
   (`apps/mobile/src/octave/pages/search/SearchAllView.tsx:26`). Écart déjà présent entre deux TypeScript : à
   trancher en le montant dans `core/`.

**Règles de `core/` sans cas de parité** (aucun fichier de `core/parity/octave/` ou `core/parity/offline/` ne
contient le mot ; noms de fichiers et `rg` seulement, contenus non ouverts) : le fondu (`C/pages/crossfade.rs`,
`C/player/fade.rs` — `rg crossfade` : 0), la phrase d'accueil (`C/pages/greeting.rs`), les visites
(`C/pages/visits.rs`), l'historique d'appareil (`C/search_history_device.rs`), la mémoire de l'aléatoire
(`C/shuffle_memory.rs`), le plan de tenue à jour (`C/offline/sync_plan.rs` — `rg syncPlan|plan_sync` : 0 ; peut-être
sous un autre nom dans `offline.cases.json`, non ouvert), les groupes de parutions (`C/pages/releases.rs`), la
portée hors ligne (`C/mode/scope.rs`), les rapports d'écoute (`C/player/reports.rs`), l'expiration des sources
(`C/player/sources.rs`), la teinte et la mosaïque (`C/pages/tint.rs`, `C/library/mosaic.rs`), l'import
(`C/import/links.rs`, `flow.rs` — seul `import-report` existe). Couverts par un fichier nommé : file, reprise
(`resume-save`, `resume-revive`), ordres (`order-*`, `list-*`), sélection, retrait, doublons (`bulk-add`,
`track-twins`), jouabilité, droits, mode, énergie, mise en page de la recherche, clés, hors ligne (`offline-keep`).

## 7. Ce qui ne passe par aucune règle testée

- Tous les pilotes de `O/data/` : `offline_sync.rs` (n° 1), `order_outbox.rs` (n° 5), `kept_sources.rs` (n° 6),
  `search_history.rs` sauf `query_of_context` (n° 7), `playlist_pending.rs`, `playlist_removal.rs` (n° 17, 18),
  `import_into.rs` (n° 19), `offline.rs` (n° 16), `likes.rs`, `shelves.rs`, `list_view.rs` — aucun essai.
- `O/prepare.rs` : relances et `config_known` (n° 9) — aucun essai.
- `O/views/search_flow.rs` : la machine de révélation (n° 8) — aucun essai (seules `next_cursor`, `to_announce`,
  `showable` en ont, `O/data/search_external.rs:196-229`).
- `O/views/resume_card.rs` (n° 25), `O/views/import_playlist.rs` (n° 26), `O/shell/first_visit.rs` (n° 36),
  `O/player/energy.rs` (n° 32), `O/player/runtime.rs` (attache, sortie d'Octave : n° 4, 33) — aucun essai.
- `O/data/bulk_add.rs:86-98` : le repli par élément Jellyfin (n° 14) — non testé (le seul essai vérifie qu'une
  intention se lit).
- `O/audio/control.rs` : les options de mpv (n° 31) — non testées.
- Testés dans la crate : `launch.rs` (`mode_after`), `paths.rs`, `data/scope.rs` (noms de page),
  `data/offline_release.rs`, `data/playlist_manage.rs` (`details_change`), `data/pending_totals.rs`,
  `data/first_screen.rs`, `audio/level.rs`, `audio/desktop_fade_tests.rs`, `audio/desktop_audio_tests.rs`
  (contenu des deux derniers non lu).
