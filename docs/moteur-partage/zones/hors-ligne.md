# Zone « hors ligne VIDÉO et connectivité » — ce qui décide dans le bureau au lieu de `core/`

Dépôt W = `…/Tentacle-TV/.claude/worktrees/v4k-coeur-0eea55`. Chemins depuis W. Lecture seule, rien compilé.

Verdict en une phrase : la MACHINE (sondeur, hystérésis, file, relances, reprises, droits purs, catalogue) est bien
dans `core/` ; ce qui reste dans le bureau, ce sont (1) le pilote de transfert et une photo en DOUBLON, (2) la feuille
« garder » en mode saison/série, qui recompose un lot à la main et diverge du TypeScript, (3) la PORTE du hors ligne
vidéo (profil, droit `keepOffline`), que le moteur ne calcule en direct que pour Octave, (4) l'orchestration autour de
la connectivité (avis, retour au compte, resynchronisation), faite d'observateurs dans la coquille.

## 1. Couverture

**Lus en entier**
- `apps/desktop/crates/tentacle-gpui-offline/` : `Cargo.toml`, `src/lib.rs`, `ask.rs`, `format.rs`, `settings.rs`,
  `settings_controls.rs`, `driver/{mod,plan,disk,snapshot,transfer}.rs`, `keep/{mod,ask,scope,season,checklist,sheet}.rs`,
  `catalog/{mod,data,billboard,detail}.rs`, `pages/{mod,mode,downloads,bulk}.rs`, `pages/row.rs` (l. 1-120).
- `apps/desktop/crates/tentacle-gpui-shell/src/` : `offline_mode.rs`, `offline_nav.rs`, `offline_notice.rs`,
  `offline_resync.rs`, `avatar_offline.rs`.
- `apps/desktop/crates/tentacle-gpui-kit/src/` : `connectivity.rs`, `connectivity/device_network.rs`, `arrival.rs`,
  `session.rs`.
- `apps/desktop/crates/tentacle-gpui-accounts/src/profiles/fallback.rs` (entier), `profiles/unreachable.rs` (l. 1-110).
- `core/crates/tentacle-core/src/` : `connectivity/{mod,monitor,view}.rs`, `library/health/connectivity.rs`,
  `offline/rules/retry/network_retry.rs`, `offline/rights/{offline_hidden,keep_right_memory}.rs`,
  `offline/rights/offline_owner.rs` (l. 60-174), `offline/photo/mod.rs`, `offline/intents/title.rs` (l. 180-262).
- TypeScript : `packages/api-client/src/net/useConnectivityNotice.ts`, `packages/offline-core/src/core/networkRetry.ts`,
  `apps/web/src/offline/connectivityStore.ts` (l. 140-200), `apps/web/src/downloads/useDownloadDialogState.ts`
  (l. 72-80, 124-142).

**Parcourus par `rg` / extraits seulement**
- Bureau : `keep/{parts,frame}.rs`, `pages/{parts,confirm,thumb}.rs`, `catalog/{parts,tiles,detail_parts}.rs`,
  `driver/tests.rs` (en-tête), `tentacle-gpui-detail/src/media/keep.rs` (l. 50-120), `tentacle-gpui-kit/src/cards/
  {shared,overlay_set,prefetch}.rs`, `tentacle-gpui-shell/src/{queue_ring,top_nav,nav_menu}.rs`,
  `shell/src/profile_import/offline.rs` (l. 1-60), `tentacle-gpui/src/main.rs:68`.
- `core/` : `connectivity/probe.rs`, `offline/engine/{engine_types,enqueue,paths,retry}.rs`, `offline/intents/
  {engine_types,rights,store,catalog,title_build}.rs`, `offline/photo/{parts,fetch}.rs`, `offline/rules/catalog/
  {offline_highlights,offline_groups,queue_lot,selection}.rs`, `offline/runtime/resync.rs` (l. 1-60).
- TypeScript : `packages/offline-core/src/core/{retry,engine,transfer}.ts`, `packages/shared/src/connectivity/
  connectivityCase.ts`, `apps/web/src/downloads/{presets,DownloadChecklists,useDownloadState,home/useOfflineHome}.ts(x)`,
  `apps/web/src/offline/{ConnectivityBinding,ConnectivityChip,accountFallback}.ts(x)`, `apps/mobile/src/offline/
  connectivityStore.ts`.

**Non lus**
- Le reste de `core/…/offline/` (≈ 30 000 lignes : `engine/` hors les fichiers cités, `local_server/`, `direct/`,
  `runtime/` hors `resync.rs`, `resume_snapshot.rs`, tous les essais) ; `core/…/net/` (seulement listé).
- `packages/offline-core/src` hors les fichiers cités (`sync/`, `rights/`, `playback/`, `music/`, `live/`).
- Les 40 autres fichiers du bureau qui citent `offline`/`connectivity` à 1-4 occurrences (fiche `media/*.rs`, lecteur
  `stage/problem/*`, `session/local.rs`, admin, social, nouveautés) : non ouverts — zones d'autres agents pour la
  plupart. `tentacle-gpui-octave` : exclu par la consigne.
- Je n'ai PAS vérifié le TypeScript du mobile pour la feuille « garder » ni pour la page de gestion (seul le web l'a été).

## 2. Constats A / A-bureau

| n° | fichier:ligne | ce qui décide | déjà dans `core/` ? | place visée | coût |
|---|---|---|---|---|---|
| 1 | `apps/desktop/crates/tentacle-gpui-offline/src/keep/season.rs:138` (appelée `keep/sheet.rs:131`) | **A.** Saison/série : UN `KeepTitle` PAR épisode (ou par saison) coché, tous avec le MÊME `free` ; le « refusé en bloc faute de place » devient « les k premiers partent, les suivants sont refusés », et la feuille affiche alors le refus sans se fermer alors que des titres sont en file (`sheet.rs:135`). | Non : `KeepTitle` ne prend qu'UN `item_id` (`core/…/offline/intents/title.rs:224`) ; le lot unique existe (`enqueue_batch`, `engine/enqueue.rs:128-146`). Le TS envoie UN lot (`apps/web/src/downloads/useDownloadDialogState.ts:132-133`). | `offline/intents/title.rs` : `KeepTitles { item_ids, … }` (un lot, une photo) | moyen |
| 2 | `…/tentacle-gpui-offline/src/keep/checklist.rs:66-70` | **A.** « Déjà sur l'appareil » = TOUTE entrée de `List`, quel que soit son statut (en file, en pause, en erreur, annulé) : l'épisode est verrouillé, badgé « Téléchargé » et ne peut plus être redemandé ; `kept_by_season` compte de même. Le TS ne compte que `status === "complete"` (`useDownloadDialogState.ts:75-78`). | Non (aucune règle « enfant déjà gardé » dans le plan). | `OfflineTitlePlan` : par enfant `{ id, bytes, kept }` | petit |
| 3 | `…/keep/checklist.rs:31-43`, `:79-89` ; `keep/season.rs:43-75` | **A.** Verrou d'une saison (« tous ses épisodes gardés », par soustraction `episode_count − gardés`), sélection, compte d'épisodes et taille du lot recalculés dans la vue ; un `KeepTitlePlan` PAR épisode pour les tailles (N requêtes en série). | Partiel : `batch_size_bytes` et `titles_of` (`intents/title.rs:198-199`) font le lot entier, pas un sous-ensemble. | avec le n° 1 : le plan rend les enfants et leurs tailles | (avec 1) |
| 4 | `…/tentacle-gpui-offline/src/driver/snapshot.rs:38-112` (lancé `driver/mod.rs:142-151`, `:170-205`) | **A.** La « photo » d'un titre prise par l'HÔTE : champs (`:11-13`), adresses et tailles d'images, « déjà prise si `item.json` existe » (`:73-75`), 8 Mio max (`:16`). | **DOUBLON de `core/…/offline/photo/mod.rs:41`** (`after_keep`, appelé `intents/title.rs:252`). Ils NE disent PAS la même chose : le bureau lit `/Items/<id>?fields=…` SANS compte (le moteur : `/Users/<uid>/Items/<id>` + `EnableUserData`, « sans lui Jellyfin 10.11 refuse », `photo/mod.rs:4`), sans personnes, trickplay ni passages, et ne pose pas `meta_version`. Deux écrivains sur les mêmes fichiers. | supprimer du bureau | petit |
| 5 | `…/driver/transfer.rs:62-149` ; `driver/plan.rs:21-37` | **A.** Le pilote générique : `Range: bytes=N-`, « 206 sur reprise = à la suite, 200 = repartir de zéro, autre statut = rendu tel quel au moteur », quelle fin pour quelle erreur (`Network`, `Io`, `DiskFull`, `Threw`), arrêt vu avant le corps. Pur et testé (`plan.rs`, `driver/tests.rs`), mais dans une crate GPUI : tout hôte Rust sans téléchargeur natif (TV, bureau) le réécrira. | Non (le moteur émet `OfflineEvent::Transfer`, l'hôte fait le HTTP). | `offline/runtime/` : un pilote par défaut sur `host.http` en flux ; au minimum `body_plan`/`expected_total` dans `offline/rules/` | moyen |
| 6 | `…/driver/mod.rs:67-76` | **A ?** Réglages du moteur choisis par le bureau : `parallel: 2`, `music_parallel: 2`, `immediate_network_retries: 0`, `retry_delays_ms: [5 000, 15 000, 60 000]`, `finalizes_light: false`. Doute : c'est un paramètre de plateforme voulu, mais la valeur n'est ni testée ni tabulée. | Défauts : `core/…/offline/engine/engine_types.rs:49-59` (`MAX_PARALLEL = 1`, `:14`). `retry_delays_ms` = DOUBLON identique de `engine/retry.rs:15`. `parallel` DIFFÈRE du TS (`packages/offline-core/src/core/engine.ts:47` : 1, « Absente (bureau) : MAX_PARALLEL »). | table de profils de plateforme dans `offline/engine/engine_types.rs` (comme `variants::ios_local_support`) | petit |
| 7 | `…/driver/mod.rs:95-98` | **A.** Délai de connexion du pilote : 15 s ; AUCUN délai de lecture ni garde de flux figé — un serveur muet en plein corps ne rend jamais `Network`, donc l'échelle de relances du moteur ne part pas. | Non. | avec le n° 5 | petit |
| 8 | `…/driver/plan.rs:7` | **A ?** Au plus un rapport d'octets par 250 ms et par fichier (cadence de la progression vue). Doute : étranglement d'adaptateur. | Non (TS : `PERSIST_EVERY_MS = 700`, `packages/offline-core/src/core/transfer.ts:39`, autre sujet). | avec le n° 5 | petit |
| 9 | `…/driver/mod.rs:126-129` | **A ?** Le moteur hors ligne s'ouvre au lancement, puis est retenté à CHAQUE évènement de session tant qu'il n'est pas ouvert. Doute : cycle de vie d'hôte. | Non. | `offline/runtime/open.rs` (s'ouvrir seul dès qu'une session existe) | petit |
| 10 | `…/tentacle-gpui-offline/src/catalog/data.rs:77-87` | **A.** La bannière du catalogue : le 1er « Reprendre », sinon le dernier gardé (`created_at`), vu ou non ; UNE diapositive. | **DOUBLON divergent de `core/…/offline/rules/catalog/offline_highlights.rs:119`** (`pick_hero_entries` : reprises, puis non vus récents, puis vus ; une par série ; `OfflineHighlight::Hero` existe, `intents/catalog.rs:24`). Le web : `pickHeroEntries(complete, 5)` (`apps/web/src/downloads/home/useOfflineHome.ts:94`). | appeler `Highlights { pick: Hero }` | petit |
| 11 | `…/catalog/data.rs:58-96` (et `:34-38`) | **A.** L'accueil hors ligne assemblé par la vue : filtre `Complete`, 12 au plus pour « Reprendre » et « Épisode suivant », trois questions où les entrées font l'aller-retour (reconversion `OfflineListEntry → OfflineCatalogEntry` par JSON). | Les règles oui (`GroupEntries`, `Highlights`), l'assemblage non. | `offline/intents/catalog.rs` : `OfflineHome` (une réponse) | petit |
| 12 | `…/pages/downloads.rs:130-132`, `:153`, `:166-181` | **A.** La page de gestion range elle-même : en cours / prêts, films = « sans `series_name` », séries groupées par NOM (égalité de chaîne), triées par octets (`sort_unstable`). | **DOUBLON divergent de `core/…/offline/rules/catalog/offline_groups.rs:83`** (`group_offline_entries`, clé de série par identifiant `:186`, ordre par collation). | `GroupEntries` | petit |
| 13 | `…/pages/row.rs:79-117` (et `tentacle-gpui-detail/src/media/keep.rs:72-77`) | **A.** Quel geste pour quel état : pause si `Queued|Downloading`, reprise si `Paused`, « Réessayer » si `Error` (= `Resume`, `:106`), annuler si actif, lire si `Complete` ; « actif » inclut `Error`. | Non. | `offline/rules/catalog/` : `row_actions(status)` | petit |
| 14 | `…/catalog/data.rs:158-161`, `catalog/billboard.rs:54-69`, `:184`, `catalog/data.rs:105-110` | **A.** « Entamé » (`position > 0 && !played`), part vue, minutes restantes, « est un épisode » (casse ignorée) recalculés dans la vue. | DOUBLON, même règle : `offline_highlights.rs:20` (`is_in_progress`), `:25` (`remaining_ticks`), `rules/catalog/entry.rs:43` (`is_episode`). | champs calculés dans `OfflineCatalogEntry` | petit |
| 15 | `…/catalog/detail.rs:129-133`, `:156` | **A.** `/offline/item/:id` : « Reprendre » décidé d'après `UserData.PlaybackPositionTicks` du `item.json` FIGÉ au moment de garder, pas d'après la position locale du moteur. | La position locale est au moteur (`rules/local_playback/progress.rs:45`). | lire l'entrée du moteur (ou retirer la page, la fiche `/media/` la remplace) | petit |
| 16 | `…/tentacle-gpui-offline/src/format.rs:5-23` | **A.** Tailles écrites « Gio / Mio / Kio », entier au-delà de 10 Gio, virgule si `fr`. | **DOUBLON divergent de `core/…/offline/intents/title_build.rs:184`** (`size_text` : « Go / Mo », « GB / MB » en anglais, toujours une décimale, plancher 1 Mo). Les DEUX s'affichent dans la même feuille (pied : bureau ; refus `needed_text`/`free_text` : moteur, `keep/sheet.rs:136`, `:169-173`). | une seule fonction dans `core/` | petit |
| 17 | `…/keep/parts.rs:13-19` | **A.** Les délais de « Supprimer après visionnage » offerts : 0, 60, 360, 720, 1440 min. | Non (TS : `apps/web/src/downloads/AutoDeleteSelect.tsx:4`, mêmes valeurs). | constante dans `offline/intents/title.rs` (dans le plan) | petit |
| 18 | `…/keep/sheet.rs:96-102` | **A.** Allégé choisi sans palier : le PREMIER de `light_presets`. | Non (l'ordre vient du moteur, pas le défaut). | `OfflineTitlePlan.default_preset` | petit |
| 19 | `…/keep/sheet.rs:16`, `:126` | **A.** Espace libre inconnu → `i64::MAX / 4` : le moteur ne refuse jamais pour la place. | Non (`free_bytes: i64` obligatoire). | `free_bytes: Option<i64>` | petit |
| 20 | `apps/desktop/crates/tentacle-gpui-kit/src/cards/shared.rs:80-82` ; aussi `tentacle-gpui-shell/src/queue_ring.rs:20`, `shell/src/offline_nav.rs:22`, `shell/src/offline_mode.rs:62`, `tentacle-gpui-offline/src/catalog/mod.rs:196`, `tentacle-gpui-detail/src/media/keep.rs:105-109` | **A.** La PORTE du hors ligne vidéo : `capacité offline.keep && pas de séance de profil` (la fiche ajoute `sees`). Le droit `keepOffline` du compte et son dernier mot retenu (`tentacle_offline_keep_right`) ne sont JAMAIS lus : un compte à qui le serveur refuse `keepOffline` voit boutons, page, onglets et « Passer hors ligne ». | Règle pure oui : `core/…/offline/rights/offline_owner.rs:120` (`offline_surface_of`, parité `rights.offlineSurface`) ; en DIRECT, seul Octave la calcule (`core/…/octave/door/offline_live.rs:87-105`). Le TS : `apps/web/src/downloads/useDownloadState.ts:104`. | `offline/runtime/` : la surface vidéo tenue par le moteur (dans `OfflineEngineStatus` ou un évènement) | moyen |
| 21 | `apps/desktop/crates/tentacle-gpui-accounts/src/profiles/unreachable.rs:48-52` (et `:33-44`) | **A.** « Continuer hors ligne » de « Qui regarde ? » : `keep_right` passé en dur à `Unknown`, `offline_supported: true`, `has_content` recalculé par la vue (un `Complete` dans `List`). | La règle est appelée (`PickerUnreachableExits`), ses ENTRÉES sont fabriquées par la vue. | l'intention sans entrée (le moteur sait tout) | petit |
| 22 | `apps/desktop/crates/tentacle-gpui-shell/src/offline_mode.rs:94-105` | **A.** Séance de profil sans réseau : manuel → annulé ; subi → retour au compte si la zone des profils le fournit. | **DOUBLON de `core/…/offline/rights/offline_owner.rs:164`** (`offline_session_fallback`) : mêmes cas, sauf `Stranded` (jamais nommé ici ; le bureau ne fait alors rien, ce qui revient au même). La règle du moteur n'est PAS appelée. | appeler `SessionFallback`, ou mieux le n° 23 | petit |
| 23 | `apps/desktop/crates/tentacle-gpui-accounts/src/profiles/fallback.rs:48-96` ; `tentacle-gpui-kit/src/connectivity.rs:196-212` | **A.** L'orchestration du retour au compte : interroger le moteur une fois par passage hors ligne (`asked`), rattraper une séance de profil connue APRÈS la bascule, « une seule fois par passage » (`fell_back`, garde née d'une boucle infinie vécue). | Le geste oui (`FamilySessionIntent::ProfileFallback`), le QUAND non. | `connectivity/monitor.rs` : à la bascule `OfflineAuto`, le moteur rend la session et l'annonce (évènement + drapeau dans `ConnectivityView`) | moyen |
| 24 | `apps/desktop/crates/tentacle-gpui-kit/src/connectivity.rs:95-101` | **A.** Le compteur des passages hors ligne (`episode`) tenu dans le kit. | DOUBLON, même règle : `core/…/library/health/connectivity.rs:111` (`next_connectivity_episode`), non appelée. | `episode` dans `ConnectivityView` | petit |
| 25 | `apps/desktop/crates/tentacle-gpui-shell/src/offline_notice.rs:46-116`, `:194` | **A.** L'avis temporaire : l'occasion déjà dite (`done`), le compte à rebours (pas de 250 ms, `:17`), « jamais sur `/watch/` ». La suspension au survol est du bureau (A-bureau). | La règle pure oui (`connectivity_notice_of`, `health/connectivity.rs:85`, 10 s `:66`) — appelée EN DIRECT (`offline_notice.rs:10-12`), pas par la porte ; l'état (`done`) non. | `ConnectivityView.notice` + intention `NoticeDone` | petit |
| 26 | `apps/desktop/crates/tentacle-gpui-shell/src/offline_nav.rs:121-124` | **A.** Cause inconnue → les mots du cas « serveur ». | Non (TS : `apps/web/src/offline/ConnectivityChip.tsx:25`, même repli). | `connectivity/view.rs` : `copy` jamais vide hors ligne | petit |
| 27 | `apps/desktop/crates/tentacle-gpui-shell/src/offline_resync.rs:15-28`, `:37-39`, `:53-65` | **A.** QUAND resynchroniser les lectures et préparer le hors ligne : une fois en ligne au démarrage, puis à chaque retour du réseau, au plus une fois par 5 s, jamais pendant `/watch/` ; `SyncPlaybackState(All, force)` PUIS `PrepareOffline`. Pur et testé, dans la coquille. | Les deux gestes oui (`offline/intents/sync.rs:54`, `runtime/resync.rs`), le déclencheur non. TS : `apps/web/src/offline/ConnectivityBinding.tsx:25` (5 000). | `connectivity/monitor.rs` à la bascule « en ligne » (l'hôte ne dit que « lecture en cours ») | petit |
| 28 | `apps/desktop/crates/tentacle-gpui-kit/src/connectivity.rs:21` | **A ?** Cadence de la sonde en ligne : 90 000 ms, passée au moteur. Doute : paramètre de plateforme voulu (`Start { online_interval_ms }`). | Défaut du moteur 300 000 (`core/…/connectivity/mod.rs:28`). TS : 90 000 bureau ET mobile (`apps/web/src/offline/connectivityStore.ts:63`, `apps/mobile/src/offline/connectivityStore.ts:63`). | table par plateforme dans `connectivity/mod.rs` | petit |
| 29 | `apps/desktop/crates/tentacle-gpui-kit/src/connectivity.rs:69-91` ; `connectivity/device_network.rs:14` | **A-bureau** (geste natif : C). Réseau de l'appareil relevé toutes les 2 s, seul un changement part, départ « avec réseau ». Non testé. Windows : `None` (`device_network.rs:90-93`) — le cas « Vous êtes hors ligne » n'existe pas sur Windows. | — | reste dans le kit, à rendre pur/testé | — |
| 30 | `apps/desktop/crates/tentacle-gpui-shell/src/offline_mode.rs:28-55` | **A-bureau.** Les pages qui vivent hors ligne (8 préfixes) et la redirection vers `/on-device` ; pure et testée (3 essais). Le « garé » (`:68-88` : retour à `/` au retour du réseau) n'est pas testé. | — | reste | — |
| 31 | `…/tentacle-gpui-offline/src/settings.rs:45-66` ; `settings_controls.rs:49-51` | **A-bureau.** Changer de dossier : refusé si l'ancien garde des titres (`media/` non vide), sonde d'écriture, pris au lancement SUIVANT ; jamais sur macOS. `holds_titles`/`writable` testés, `set_root` non. Voir § 4 : la clé double celle du moteur. | Clé `storage_root` : `core/…/offline/engine/paths.rs:12` (règle du refus : seulement en TS, `packages/offline-core/src/core/paths.ts:5`). | `offline/intents/store.rs` si on veut UNE clé | petit |
| 32 | `apps/desktop/crates/tentacle-gpui-shell/src/avatar_offline.rs:24-34`, `:43-72` | **A ?** La photo du compte copiée pour le hors ligne (quand recopier, laquelle montrer), par `reqwest` hors de la porte. Doute : confort d'affichage. | Non (le moteur photographie déjà les titres et les personnes). | `offline/photo/` | petit |
| 33 | `…/tentacle-gpui-offline/src/pages/bulk.rs:26-30` | **A.** « Tout sélectionner » d'un GROUPE (les lignes hors du groupe restent). Pure, testée. | Compose `toggle_all_selection` (`rules/catalog/selection.rs:82`) ; la variante « groupe » n'y est pas. | `rules/catalog/selection.rs` | petit |

Total : **30 A** (dont 5 « A ? » : n° 6, 8, 9, 28, 32) — **4 moyens (n° 1, 5, 20, 23), 25 petits, 1 fondu dans le n° 1 (n° 3), 0 gros** — et **3 A-bureau** (n° 29, 30, 31).

## 3. Appels hors de la porte

| fichier:ligne | ce qu'il fait | classe |
|---|---|---|
| `…/tentacle-gpui-offline/src/driver/mod.rs:95-98` | construit le `reqwest::Client` du pilote (connexion 15 s) | A (n° 7) |
| `…/driver/transfer.rs:71-79` | `GET` du média avec les en-têtes du moteur (jeton) et `Range` | A (n° 5) ; le flux vers le disque est C |
| `…/driver/transfer.rs:50-60`, `:121`, `:141` | crée/ouvre le `.part`, écrit, `sync_all` | C |
| `…/driver/snapshot.rs:90-110` | `GET` fiches et images de Jellyfin, écrit `meta/<id>/*` | A (n° 4, doublon) |
| `…/driver/mod.rs:88`, `:118`, `:134`, `:183` | `client.ask_raw(Intent)` : la porte, mais non typée | C (contrat du pilote) |
| `…/driver/mod.rs:35-39`, `:172`, `:188-190` ; `driver/transfer.rs:11-12` | `tentacle_core::door::{Event, Intent}`, `OfflineEvent`, `OfflineEngineIntent`, `OfflineDriverOutcome`, `OfflineEngineLimits`, `OfflineTransferRequest` : des TYPES que `tentacle-client` ne réexporte pas | C (mais c'est la raison de la dépendance) |
| `…/pages/bulk.rs:8-10` | appelle EN DIRECT les règles `tentacle_core::offline::rules::catalog::{prune_selection, selection_state, toggle_all_selection, toggle_selection}` | la règle est partagée ; l'accès contourne `ask` |
| `…/driver/disk.rs:29-54` | `statvfs` / `GetDiskFreeSpaceExW` | C |
| `…/settings.rs:45-55` | `read_dir(media/)`, fichier sonde `.tentacle-ecriture` | C (règle : n° 31) |
| `…/catalog/data.rs:99-102`, `:130-137` ; `catalog/detail.rs:28-34` ; `pages/thumb.rs` | lit `meta/<id>/item.json` et les images sur le disque, sans le moteur | A ? : le moteur a un serveur local (`offline/local_server/`) pour cela ; la disposition de `meta/` est connue de la vue |
| `apps/desktop/crates/tentacle-gpui-shell/src/offline_notice.rs:10-12` | `tentacle_core::library::health::connectivity::{connectivity_notice_of, connectivity_copy_here, CONNECTIVITY_OFFLINE_MODE_KEY}` en direct | règle partagée ; accès hors `ask` (n° 25) |
| `apps/desktop/crates/tentacle-gpui-shell/src/avatar_offline.rs:59-72` | `reqwest` : télécharge la photo du compte, l'écrit dans `<données>/avatars/<id>.img` | A ? (n° 32) |
| `apps/desktop/crates/tentacle-gpui-shell/src/profile_import/offline.rs:17` | `tentacle_core::offline::engine::profile_merge` en direct (fusion de bases à la reprise) | C (migration de bureau) |
| `apps/desktop/crates/tentacle-gpui-kit/src/connectivity/device_network.rs:20-88` | `SCNetworkReachability`, `getifaddrs` | C |

**Pourquoi `tentacle-gpui-offline` dépend de `tentacle-core` et de `reqwest`** : `reqwest` pour le pilote (n° 5) et la
photo en doublon (n° 4) ; `tentacle-core` pour les types du contrat du pilote, absents de la façade, pour `ask_raw`,
et pour quatre règles de sélection appelées en direct. Retirer le n° 4, réexporter les types du pilote dans
`tentacle-client` et passer la sélection par la porte ramène la crate à la règle des zones ; déplacer le pilote
(n° 5) lui retire `reqwest`.

## 4. Clés de stockage

| clé | fichier:ligne | format | le TypeScript ? |
|---|---|---|---|
| `tentacle_downloads_root` | `…/tentacle-gpui-offline/src/settings.rs:19` (lue `:25`, écrite `:63`) ; relue `tentacle-gpui-shell/src/profile_import/offline.rs:23` | chemin absolu en clair ; absente ou vide : `<données>/downloads` | **Non** : aucune occurrence dans `packages/` ni `apps/{web,mobile,tv}/src`. Le TS et le moteur rangent la racine dans la base locale, `settings.storage_root` (`packages/offline-core/src/core/paths.ts:23`, `core/…/offline/engine/paths.rs:12`). Deux sources. |
| `tentacle_downloads_background` | `…/settings.rs:21` (lue `:75`, écrite `:79`) | « 1 » / « 0 » ; absente : allumé. Effet NON branché (`settings.rs:8-9`) | **Non** : le moteur cite le réglage de base `background_transfers` (`core/…/offline/intents/store.rs:10`) ; le web passe par le pont (`apps/web/src/downloads/backgroundTransfersStore.ts`). |
| `tentacle_offline_manual` | écrite par le MOTEUR (`core/…/connectivity/monitor.rs:20`) ; le bureau ne la touche pas (citée en commentaire `kit/src/connectivity.rs:3`, `pages/mode.rs:3`) | « 1 », sinon retirée | Oui, même clé (`apps/web/src/offline/connectivityStore.ts:52`, `apps/mobile/src/offline/connectivityStore.ts:57`) ; format non comparé ligne à ligne. |
| `tentacle_offline_keep_right` | **jamais lue par la zone** (n° 20) ; le moteur ne l'écrit que pour Octave (`core/…/octave/door/offline_live.rs:87-96`) | `{ [compte]: bool }` | Oui (`packages/offline-core/src/rights/keepRightMemory.ts:13`). |
| `tentacle_offline_account_fallback` | absente du bureau : drapeau en mémoire (`kit/src/connectivity.rs:33`) | — | Web seulement, `sessionStorage` (`apps/web/src/offline/accountFallback.ts:21`). |
| Fichiers | `<données>/tentacle-local.db` (`driver/mod.rs:84`), `<racine>/meta/<id>/{item,series,season}.json`, `primary.jpg`, `backdrop.jpg`, `logo.png`, `series-primary.jpg` (`driver/snapshot.rs:40-67`), `<données>/avatars/<id>.img` (`shell/src/avatar_offline.rs:20`) | — | Disposition de `meta/` : celle d'`offline-core` (`core/snapshot.ts`), non comparée champ à champ. `avatars/` : propre au bureau. |

## 5. B et C (une ligne par module)

- `keep/frame.rs`, `keep/scope.rs` (hors le changement de cible), `keep/parts.rs` (hors `DELAYS`) : présentation.
- `catalog/mod.rs`, `catalog/tiles.rs`, `catalog/parts.rs`, `catalog/detail_parts.rs`, `catalog/billboard.rs` (mise en page, formatage) : présentation.
- `pages/parts.rs` (jauge d'espace), `pages/confirm.rs`, `pages/mode.rs`, `pages/thumb.rs` (cache de vignettes, nouvel essai 5 s d'un fichier absent) : présentation.
- `settings_controls.rs` : présentation (dialogue de dossier : C).
- `ask.rs`, `keep/ask.rs` : passe-plats vers `ask` — rien n'y décide.
- `driver/disk.rs` : C. `driver/transfer.rs` (flux, fichier) : C, sa règle est le n° 5.
- `shell/offline_nav.rs` : présentation (hors n° 20 et 26). `kit/arrival.rs` : présentation (âges 1,2 s / 5 s, survol 150 ms : animation et souris). `kit/session.rs` : miroir de la session du moteur, rien n'y décide.
- `kit/connectivity/device_network.rs` : C.

## 6. Rust ≠ TypeScript

**Écarts trouvés entre `core/` et le TypeScript**
1. **La cause d'un Jellyfin qui ne répond pas à temps.** `core/crates/tentacle-core/src/connectivity/probe.rs:51-57`
   (appliquée `:127`) : derrière un Tentacle qui vient de répondre, un délai dépassé vaut `Jellyfin`. Contre
   `apps/web/src/offline/connectivityStore.ts:152-153` et `:172` : `failure("jellyfin")` rend `"timeout"`, donc le cas
   `server`. L'utilisateur lirait « Jellyfin est injoignable » sur le bureau Rust et « Le serveur Tentacle est hors
   ligne » sur le web et le mobile, pour la même panne. Voulu (H-9, commenté), mais c'est un écart tant que le TS vit.
2. **Le budget de la sonde.** `probe.rs:74` puis `:124` : 5 s pour CHAQUE étape (jusqu'à 10 s). TS : un seul
   `AbortController` de 5 s pour les deux requêtes (`connectivityStore.ts:147-148`). Bascule jusqu'à 5 s plus tard.
3. **Les tailles écrites.** `core/…/offline/intents/title_build.rs:184-196` (« 1,4 Go », « 820 Mo », anglais « GB »,
   plancher 1 Mo) contre `apps/web/src/downloads/presets.ts:26-33` (« 1,4 Gio », « 12 Gio » au-delà de 10, « Kio »).
   Le refus « pas assez de place » ne s'écrit pas pareil ; aucun cas de parité ne couvre `size_text`.

**Égalités vérifiées** : `NETWORK_RETRY_DELAYS_MS` (`rules/retry/network_retry.rs:20` = `core/retry.ts:32`),
`RETRY_DELAYS_MS` (`engine/retry.rs:15` = `retry.ts:21`), `MAX_PARALLEL = 1` (`engine/engine_types.rs:14` =
`engine.ts:47`), sonde 5 000 / hors ligne 15 000 / confirmation 3 000 / anti-rafale 2 000 / hystérésis 2 et 10 000
(`connectivity/monitor.rs:21-27`, `probe.rs:15` = `connectivityStore.ts:54-69`), avis 10 000
(`health/connectivity.rs:66` = `connectivityCase.ts:60`), clé `tentacle_offline_manual`.

**Bureau ≠ TypeScript (la règle n'est pas dans `core/`)** : n° 1 (lot unique contre un par épisode), n° 2 (« déjà sur
l'appareil » : `complete` seul contre tout statut), n° 6 (2 transferts contre 1), n° 10 (bannière), n° 20 (droit
`keepOffline` ignoré).

**Règles de `core/` sans cas de parité** (`core/parity/offline/`, `core/parity/library/`) : `size_text` ; la cause
d'une sonde (`probe.rs:37-58`, essais Rust seuls) ; les cadences et minuteries du sondeur (`monitor.rs`) ;
`offline_now` (`connectivity/mod.rs:78`) ; `connectivity_copy_here` (mode direct, sans équivalent TS) ; la photo
(`offline/photo/`, champs et tailles contre `core/snapshot.ts`) ; `resume_snapshot.rs` ; `has_capacity` et la marge
de 2 Gio (`engine/paths.rs:15`, non vérifié contre le TS). Couverts : hystérésis, lien réseau, Wi-Fi seul, échelle et
délai de relance, `retryAfter`, `engineHold`, `preparePhase`, sélection, groupes, mises en avant, lot de file, et les
sept règles de `rights.*`, `connectivity-case/episode/notice`.

## 7. Ce qui ne passe par aucune règle testée

- `keep/season.rs:138-156` (`keep_each`) et `keep/sheet.rs:117-182` (`start`) : aucun essai ; c'est là que le lot diverge.
- `keep/checklist.rs:47-76` (`episodes` : `on_device`, `kept_by_season`) : seul `locked` est testé, pas ce qui le nourrit.
- `keep/season.rs:43-75`, `:84-102` (sélection, compte, total, sélection venue de la fiche) : aucun essai.
- `driver/mod.rs:67-76` (`limits`), `:94-166` (`drive` : ouverture, ordre média puis images) : aucun essai.
- `catalog/data.rs:58-96` (`load`, bannière) : seuls `detail_route` et `is_episode` sont testés.
- `pages/downloads.rs:130-182` (rangement de la page), `pages/row.rs:79-117` (gestes par état) : aucun essai.
- `settings.rs:58-66` (`set_root`), `:24-29` (`startup_root`) : non testés.
- `shell/offline_mode.rs:68-88` (« garé »), `:94-105` (`fall_back`) ; `shell/offline_notice.rs` (tout) ;
  `shell/avatar_offline.rs` (tout) ; `shell/offline_nav.rs` (tout).
- `kit/connectivity.rs:69-112` (veille du réseau, `set_view`, compteur des passages) ; `kit/connectivity/
  device_network.rs` (tout) ; `accounts/profiles/fallback.rs` (tout).
- Relevé, sans classe : `keep/ask.rs:64` envoie `audio_stream_index: None` alors que le plan rend les pistes
  (`OfflineTitlePlan.audio`) — la feuille n'offre pas le choix ; `driver/transfer.rs:3` cite
  `apps/mobile/src/offline/core/transferPilot.ts`, qui n'existe pas dans W.
