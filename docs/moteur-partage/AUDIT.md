# Audit K-19 — le bureau GPUI utilise-t-il le moteur Rust partagé ?

Vague 4K, axe `coeur` · 4 déc. 2026 · base `dev` @ `47181a2f2` · **version 2 (2 h 35)** — les douze zones du bureau et
l'inventaire du TypeScript (§ 6). Complète ; s'enrichira des relectures de la nuit (§ 10).

> Les mots de Damien : « analyser si le desktop utilise bien le cœur Rust partagé, pour que, quand on l'implémente sur
> TV et mobile, le comportement soit identique partout. »

Méthode : lecture seule (rg, lecture de fichiers), aucune compilation. Douze relevés de zone (un par domaine), chacun
avec sa table complète en `fichier:ligne` : `zones/<zone>.md` (à côté de ce fichier). Ce document en est
la SYNTHÈSE ; chaque constat cité ici a été **relu sur pièces** par moi (marqué ✔) ou repris tel quel du relevé.
Classes : **A** — à déplacer dans `core/` avant la TV et le mobile ; **A-bureau** — vraie règle, mais propre aux trois
bureaux (fenêtre, souris, mpv) : doit être pure et testée, pas forcément dans `core/` ; **A-admin** — règle de
l'administration (qui n'ira sans doute ni sur TV ni sur mobile) ; **B** présentation ; **C** adaptateur de plateforme.

## 0. Le verdict, en dix lignes

1. **Oui pour les RÈGLES, non pour les FILS.** Les décisions « de fond » sont au moteur et le bureau les lit par la porte :
   choix du flux et des pistes, plan de lecture, passages, « Toujours là ? », panne de Jellyfin, synchronisation de
   Watch Together (dérive, « tous prêts », arrivée, chat — 48 constantes égales au TypeScript), modèle des cartes,
   accueil, barre, catalogue des réglages, tableau de bord, règles des mises à jour, PiP (pur et testé).
2. **Ce qui manque au moteur, ce sont les PILOTES** : QUAND on demande, dans quel ordre, ce qu'on garde entre deux
   demandes, quand on relance. Ces fils sont écrits dans les crates GPUI — machine d'ouverture d'une lecture, sondes
   d'un échec, tenue à jour d'Octave hors ligne, porte des nouveautés et ordre des fenêtres du démarrage, cache des
   réponses, « Qui regarde ? ». Une TV ou un mobile branchés demain sur `core/` devront tous les réécrire.
3. **Volume** : **≈ 285 constats A** sur les douze zones (≈ 225 petits, ≈ 55 moyens, 3 gros), ≈ 88 A-bureau, 23 A-admin.
   Aucun n'est un écart de RÈGLE avec le TypeScript : ce sont des règles QUE LE MOTEUR N'A PAS, ou qu'il a et que le
   bureau recopie (≈ 45 doublons, dont une dizaine qui disent déjà autre chose).
4. **La porte n'est pas la seule entrée** : 40 règles du moteur appelées en fonction depuis le bureau, 81 règles et
   constantes réexportées par la façade (qui dit pourtant « jamais une fonction »), 11 fichiers qui ouvrent le réseau
   eux-mêmes, 69 clés de stockage écrites dans les crates. **73 de ces 90 règles n'ont AUCUNE intention** : un client
   JSON (TV, mobile) ne peut pas les obtenir (§ 3). Garde écrite et commitée pour que la liste ne grandisse plus (§ 8).
5. **Défauts VISIBLES trouvés en passant** (bureau ≠ référence, aujourd'hui) — § 7 : réglages de lecture du compte
   jamais passés au lecteur, préférence « Toujours là ? » mal lue,
   « déjà sur l'appareil » trop large, tri du texte sans accents, verre d'Octave allumé contre le réglage.

## 1. Par zone : ce qui décide hors du moteur

Coûts : **p** petit (< ½ j), **m** moyen (½–2 j), **g** gros (> 2 j). `P/` = `apps/desktop/crates/`, `C/` =
`core/crates/tentacle-core/src/`. Le relevé de chaque zone a la table COMPLÈTE ; ici, ce qui pèse.

### 1.1 Hors ligne vidéo et connectivité — 30 A (4 m, 25 p, 0 g) · 3 A-bureau · `zones/hors-ligne.md`

La machine est au moteur (sondeur, hystérésis, file, relances, droits purs, photo, « Jellyfin local »).

| Constat | `fichier:ligne` | Place dans `core/` | Coût |
|---|---|---|---|
| ✔ « Déjà sur l'appareil » = TOUT statut (en file, erreur, annulé) ; le TS ne compte que `complete` — un épisode en erreur ne se redemande plus (**K-3**) | `P/tentacle-gpui-offline/src/keep/checklist.rs:66-70` | `offline/rules/` : une fonction « gardé / en cours / à refaire » lue par fiche, liste, carte, page | p |
| ✔ « Garder hors ligne » offert = capacité + pas de profil ; ni le droit `keepOffline`, ni `tentacle_offline_keep_right` (le moteur a `offline_surface_of`) | `P/tentacle-gpui-kit/src/cards/shared.rs:80-82` (+5 endroits) | `offline/rights/offline_owner.rs` (existe) : intention « surface » | m |
| ✔ Saison / série : un `KeepTitle` PAR épisode (refus « faute de place » épisode par épisode ; le web envoie un lot) | `P/tentacle-gpui-offline/src/keep/season.rs:138` | `offline/intents` : `KeepTitles` à plusieurs titres | m |
| ✔ Photo d'un titre gardé REFAITE par le bureau (sans le compte, moins de champs, mêmes fichiers) alors que le moteur la prend | `P/tentacle-gpui-offline/src/driver/snapshot.rs:38-112` contre `C/offline/photo/mod.rs:41` | supprimer côté bureau | p |
| Pilote des transferts en `reqwest` (15 s de connexion, aucune garde de flux figé, 2 transferts contre 1 en TS) | `P/tentacle-gpui-offline/src/driver/transfer.rs:62-149` | C pour l'octet, mais seuils et parallélisme → `offline/engine` | m |
| Retour au compte quand le réseau tombe en séance de profil, sans `CancelManual` ni `Stranded` | `P/tentacle-gpui-accounts/src/profiles/fallback.rs:48-96` contre `C/offline/rights/offline_owner.rs:164` | appeler la règle du moteur | m |
| Resynchronisation au retour du réseau (5 s), état de l'avis temporaire, compteur des passages | `P/tentacle-gpui-shell/src/offline_resync.rs`, `offline_notice.rs` | `connectivity/` | p |
| Doublons divergents : bannière hors ligne, rangement de la page, tailles « Gio » contre « Go » du moteur | `P/tentacle-gpui-offline/src/catalog/data.rs:77-87`, `pages/downloads.rs:166-181` | appeler `pick_hero_entries`, `group_offline_entries`, `size_text` | p |

### 1.2 Octave — 33 A (19 p, 4 p-m, 9 m, 1 m-g) · 5 A-bureau · `zones/octave.md`

Aucun appel hors de la porte ; les règles pures sont au moteur. **Ce qui manque, ce sont les pilotes**, tous dans
`P/tentacle-gpui-octave/src/data/`.

| Constat | `fichier:ligne` | Place dans `core/` | Coût |
|---|---|---|---|
| QUAND la tenue à jour des playlists gardées tourne : première lecture, puis 2 s après un geste LOCAL ; ni reconnexion, ni évènement serveur (**K-4, K-5**) | `P/…octave/src/data/offline_sync.rs:54,65,85` | `octave/door/offline_sync.rs` (le passage y est déjà, `:187`) : le déclencheur aussi | m |
| Les évènements `music:*` du serveur ne vont nulle part : un ajout fait sur un autre appareil n'arrive qu'au lancement suivant | `P/…octave/src/player/runtime.rs:181-210` ; le moteur ne connaît que `music:resolved`, `music:provider` (`C/octave/door/extension.rs:226`) | `octave/` abonné à la socket de session | m |
| La reprise du lecteur n'existe pas au bureau : `liveSave` / `liveRestore` jamais appelés, pas de clé `tentacle_octave_player` (TS : 30 s / 800 ms) ; `declaredPlayback` (sessions, pilotage à distance) et `musicRights` jamais appelés non plus | `C/octave/door/live.rs:202,231` — aucune crate | pilote dans le moteur | m |
| Carnet de l'ordre (par identité, refus contre panne, couloirs, rejeu au retour) et navette des copies gardées vers le lecteur | `P/…octave/src/data/order_outbox.rs`, `kept_sources.rs` | `octave/lists`, `octave/offline` | m-g |
| Seuils du fondu dans l'adaptateur mpv (départ à durée − fondu, bascule à la moitié) | `P/…octave/src/audio/desktop_fade.rs:46,94` | `octave/player` (le mobile sous mpv les refera) | p |
| 7 réglages d'appareil relus par les vues alors que `deviceSettings` les sert ; `add_place` recopié | `P/…octave/src/data/playlist_pick.rs:69-71` contre `C/octave/mode/settings.rs` | appeler le moteur | p |

### 1.3 Watch Together — 25 A (22 p, 3 m) · 6 A-bureau · `zones/watch-together.md`

La synchronisation est au moteur, et **les 48 constantes de `C/watch_together/constants.rs` sont égales au TypeScript**,
de même `drift`, `ready_gate`, `room_notices`, `chat_rate`, `reaction_bursts`, `schedule`.

| Constat | `fichier:ligne` | Place dans `core/` | Coût |
|---|---|---|---|
| ✔ Où Watch Together est OFFERT : fonction `watchTogether.session` + exclusion de l'invité de la Famille, que le moteur ne connaît pas (**K-11** : si « pas en connexion directe », c'est ici que ça ne doit PAS s'écrire) | `P/tentacle-gpui-social/src/wt/mod.rs:126-140` | `watch_together/features.rs` (`FEATURES`) | p |
| La vue ouvre la séance et n'envoie jamais `SessionClose` | `P/…social/src/wt/mod.rs:177-198` | `watch_together/server` | m |
| ✔ Boîte des invitations : se rouvre à chaque lancement (pas de `tentacle_wt_invites_shown`, que le TS tient : `packages/shared/src/watchTogether/ui/inboxShown.ts`) | `P/…social/src/wt/inbox.rs:27-39` | `watch_together/lobby` | m |
| ✔ Port du lecteur : cadence 50 / 500 ms, écho d'un ordre à 1 500 ms (qui se cumule aux 400 ms du moteur), saut « explicite » par un booléen — sans essai | `P/tentacle-gpui-player/src/stage/wt_port/mod.rs:28-31`, `gestures.rs:81-98` | `watch_together/transport.rs` | p |
| Pilule « lecture de groupe en cours » écrite deux fois ; bouton de la fiche ; suivi du titre lancé | `P/…social/src/wt/mod.rs:89-90`, `notices.rs:86-87`, `P/tentacle-gpui-detail/src/media/together.rs:61-70` | `watch_together/ui_model.rs` | p |
| Anti-rebond GIF 350 ms, coupe à 100 ; recherche d'invités relue à chaque frappe (TS : cache 15 s / 30 s) | `P/…social/src/wt/gif_tab.rs:20,61`, `room.rs:96-102` | `watch_together/chat`, `server/actions.rs` | p |

### 1.4 Mises à jour, versions, nouveautés — 8 A (5 p, 3 m) · 14 A-bureau · `zones/mises-a-jour.md`

La RÈGLE (existe / obligatoire / canal `dev` / geste par installation) est bien dans `C/app_update/rule.rs`.

| Constat | `fichier:ligne` | Place dans `core/` | Coût |
|---|---|---|---|
| ✔ « Lecture en cours : l'avis attend » décidé au rendu ; le moteur a la même règle mais `AppUpdateIntent::SetPlaying` n'est envoyé par AUCUNE crate | `P/tentacle-gpui-shell/src/update_ui/mod.rs:210` contre `C/app_update/rule.rs:210,231` | envoyer `SetPlaying` | p |
| Politique de l'avis SERVEUR dans la vue : 6 s, « fermé = plus de ce lancement », pages muettes, « masqué → Annuler » ; rappel `"serverUpdate"` en dur (doublon) | `P/…shell/src/update_ui/server_notice.rs:28,100-116,130,178` | `app_update/server_notice.rs` (ne dit que « lequel ») | m |
| QUAND la porte des nouveautés tranche, et l'ORDRE des fenêtres du démarrage (nouveautés, invitation d'avatar, avis) — trois ordres existent (web, mobile, bureau) | `P/tentacle-gpui-accounts/src/whats_new/mod.rs:61-88`, `avatars/invite.rs:19` | `library/whats_new` + une « file des fenêtres du démarrage » | m |
| Sondage du flux : 6 h, premier contrôle à 8 s, relance 300 s × 2ⁿ plafonnée — ni pur ni testé (A seulement si TV/mobile lisent un flux : A-bureau sinon) | `P/…shell/src/update/driver.rs:23,202-203`, `start.rs:122` | `app_update/` | m |

Signature et empreinte (`P/tentacle-updater`) : A-bureau, pures et testées. Reste sans essai : `feed.rs:123-180`
(téléchargement vérifié), `check_probation`, `driver.rs`, `start.rs`, tout `update_ui/`.

### 1.5 Famille, profils, comptes — 44 A (37 p, 6 m, 1 g) · 10 A-bureau · `zones/famille-comptes.md`

Tout passe par `ask`, mais la vue recalcule ou réécrit beaucoup de ce que le moteur sait.

| Constat | `fichier:ligne` | Place dans `core/` | Coût |
|---|---|---|---|
| **Gros** : la Famille des Réglages écrit elle-même NOM DE ROUTE et CORPS JSON de chaque geste (`setOwnPin`, `tvManageUnlock`, `createGuest`, `invite`…) via `ServerCall`, et relit `overview[...]` en JSON brut | `P/…accounts/src/settings/own_pin.rs:101-133`, `family_locked.rs:119-124`, `guest_dialog.rs:80-85`, `family_rights.rs:122-131` | une intention TYPÉE par geste dans `family/` (le contrat y est déjà : `family/routes/`) | g |
| ✔ « Qui regarde ? » : machine de l'ouverture, table refus → effet, « une fois par processus », et le profil en cours RÉÉCRIT par la vue (contraire au moteur) | `P/…accounts/src/profiles/screen.rs:60-143`, `ops.rs:183-273`, `mod.rs:44`, ✔ `model.rs:96-115` contre `C/family/picker_launch.rs:25` | `family/picker_*` | m |
| ✔ Rappel « code PIN conseillé » : au moteur (`FamilyIntent::PinReminder`, `C/family/intents.rs:103`), jamais appelé par le bureau (**K-18**) | — | appeler | p |
| ✔ Plafond « x / 6 profils » en dur ; le moteur a la limite réglée par l'administration | `P/…accounts/src/settings/family_card.rs:212` contre `C/family/client/types.rs:148` | appeler | p |
| Droit hors ligne passé `Unknown` en dur : un compte refusé se voit offrir « Continuer hors ligne » | `P/…accounts/src/profiles/unreachable.rs:51` contre `C/offline/rights/offline_owner.rs:80` | appeler | p |
| La liste des clés SECRÈTES est décidée par l'hôte (4 au bureau, 3 au mobile) : le moteur écrit `tentacle_token` par le stockage ordinaire | `P/tentacle-gpui-shell/src/secure.rs:22-27` contre `apps/mobile/src/storage/RNStorageAdapter.ts:94` | `session/store` : le moteur nomme ses secrets | p |
| Langue au premier lancement : français d'office, sans la langue du système (web : `apps/web/src/main.tsx:86`) | ✔ `P/…shell/src/engine_boot.rs:100-108`, `P/tentacle-gpui-kit/src/i18n/mod.rs:22` | `accounts/` (règle « langue de départ ») | p |
| « Se déconnecter » offert en séance de profil (le web le tait) ; touche de jumelage qui renvoie le même code refusé | `P/…shell/src/account_menu.rs:99`, `P/…accounts/src/pair/mod.rs:186-198` | `family/profile_session`, `accounts/pair_entry` | p |

### 1.6 Lecteur — la séance — 25 A (1 g, 6 m, 18 p) · 8 A-bureau · `zones/lecteur-seance.md`

> **FAIT le 26/12/2026 (Mue mobile, axe `lecture`).** Le fil est descendu : `core/crates/tentacle-core/src/playback/session/`
> tient la séance entière, par la porte (`openSession`, `sessionReport`, `sessionGesture`, `closeSession`, l'évènement
> `session`). Le bureau n'en garde que ses deux bouts (`session/obey.rs`, `session/tell.rs`) et son image. Reste ouvert :
> D1 (le moteur sait lire les réglages du compte, le bureau demande encore ceux d'office), le « vu » d'un titre gardé à 90 %.
> Les constats ci-dessous sont ceux du 04/12, gardés tels quels.

Le CHOIX (flux, palier, débit, pistes, reprise, passages, « Toujours là ? », panne, diagnostic) est au moteur. Le FIL ne
l'est pas.

| Constat | `fichier:ligne` | Place dans `core/` | Coût |
|---|---|---|---|
| **Gros** : la machine d'ouverture et de renégociation (états, numéro de négociation, l'ORDRE des huit demandes : arrêt, plafond, ouverture, rapport, pistes, chargement, échelle, raison) — propre au bureau | `P/tentacle-gpui-player/src/session/watch.rs:147-238`, `opening.rs:13` | `playback/open` : une séance d'ouverture qui rend la suite des effets | g |
| ✔ Réglages de lecture du COMPTE passés VIDES au moteur (`settings: {}`) | `P/…player/src/session/overlay.rs:159` | le moteur les lit lui-même (`C/accounts/playback_prefs.rs:137`) | p |
| ~~`group_session`… à `None`~~ — **CORRIGÉ 4 h 05** (relecture wt) : voulu ; le moteur remplit lui-même les faits de groupe quand le lecteur n'en dit rien (`C/playback/intents/overlay.rs:74-82` → `watch_together::playback_link::fill_overlay_facts`). Pas un constat. | `P/…player/src/session/overlay.rs:152-155` | — | — |
| Séance LOCALE filée par le bureau : 1,5 s d'attente du moteur hors ligne (sans équivalent TS), progression toutes les 10 s, « vu » à 90 % sans le `MaxResumePct` du serveur | `P/…player/src/session/local.rs:30,166` | `offline` : `SavePlaybackState` reçoit secondes + durée | m |
| Sondes d'un échec en `reqwest` (`Range: bytes=0-0`, suivi HLS, corps du 403) ; codes mpv → liste fermée sans essai | `P/…player/src/stage/problem/probes.rs:74-130`, `report.rs:18-118` | sondes : C ; traduction : `playback/recovery/player_errors.rs` (porte déjà AVPlayer) | m |
| Fil du portillon de panne : `OutageGate` tenu dans la vue, appels directs (**K-1** : « fichier local ⇒ aucun avis » doit sortir du moteur) | `P/…player/src/stage/outage.rs:108-216` | `playback/recovery` | m |
| Doublons : titres de l'attente, débit « 3.5 Mbps », code « S03E07 » | `stage/waiting.rs:70`, `chrome/quality.rs:39`, `stage/end_rating.rs:92` | appeler `playback_titles`, `format_bitrate_mbps`, `format_episode_code` | p |

### 1.7 PiP et natif de la vidéo — 8 A (p) · 4 « A ? » (p) · 10 A-bureau · `zones/pip-video.md`

Le lecteur ne décide d'aucun transcodage ni repli : il se DÉCLARE (`PlaybackProfileRequest::Mpv`, `session/watch.rs:184`)
et `core/` en tire le plan. **PiP : règles pures, testées, hors de la vue, communes aux trois systèmes** (45 %, 10 % par
cran, ratio, coin d'en face) — A-bureau conforme. Clés `tentacle_pip_video_width`, `tentacle_hw_decode*`,
`tentacle_hdr_auto` : mêmes noms et formats que le TS.

| Constat | `fichier:ligne` | Place | Coût |
|---|---|---|---|
| Options de mpv hors de `core/` : réserve 64 / 32 Mio et 20 s, reprises réseau 15 s / 30 s / 8 fois — quatre budgets existent déjà (Android TV, Lite, Octave iOS) | `P/…player/src/video/reserve.rs:41-61`, `video/options.rs:68-74` | `playback/engines` (« budget de lecture de cet appareil ») | p (A ?) |
| Horloge datée de Watch Together (son si < 400 ms et < 1 s de l'image), garde d'après-saut (4 s, 0,25 s) : pures, testées, mais dans l'adaptateur mpv | `P/…player/src/video/mpv/clock.rs:22-56`, `seek_guard.rs:18-22` | `watch_together/transport` | p |
| Codes d'erreur de mpv → liste fermée, sans essai | `P/…player/src/video/ending.rs:45` | `playback/recovery/player_errors.rs` | p |
| Bandes-annonces : reprises 3 × 4 s contre 2 × 10 s dans la machine du moteur ; composition de la liste ; adresse YouTube en doublon | `P/…player/src/trailer/source.rs:16-18`, `mod.rs:98,121` contre `C/discovery/preview/timing.rs:66-69` | appeler le moteur | p |
| A-bureau à corriger : politique HDR auto ni pure ni testée ; `initial_width` testée mais jamais appelée ; place libre du PiP ancré et `tentacle_pip_docked_spot` sous Linux seulement (**K-8**) | `hdr/mod.rs:103`, `pip/geometry.rs:125` contre `stage/pip.rs:21`, `pip/mod.rs:33` | reste au bureau | p |

### 1.8 Parcourir et la fiche — 42 A (33 p, 9 m) · 7 A-bureau · `zones/parcourir-fiche.md`

Le modèle de la carte, l'accueil, la rotation de la bannière, « Tendances actuelles », la barre des bibliothèques, les
seuils d'Affiner, les droits de suppression viennent du moteur.

| Constat | `fichier:ligne` | Place dans `core/` | Coût |
|---|---|---|---|
| Survol des cartes demandé avec `in_library: true`, `playable: true`, `request: None`, `local: None` figés : aucune carte n'a « Demander » d'une série à compléter ; reprise et « notable » calculés par la carte | `P/tentacle-gpui-kit/src/cards/overlay_set.rs:15` | `library/cards` : le survol PAR TITRE | m |
| Recherche : ordre des sections, plafonds 12 / 60 / 8 / 40, 6 épisodes, `withTop` remis par le client | `P/tentacle-gpui-browse/src/search/results.rs:117`, `load.rs:11,130` contre `C/library/search/shape.rs:108` | `library/search` : la page entière | m |
| « Pour vous » : démarrage à froid (machine entière) et état de la visite dans la vue ; « Ne plus me proposer » en trois copies | `P/…browse/src/reco/cold/mod.rs:90`, `reco/visit.rs:23,40` | `discovery/` (`reco_visit` existe, `door_cold`) | m |
| Fiche : la saison ouverte, le plan des sections et des rangées | `P/tentacle-gpui-detail/src/media/seasons_state.rs:69`, `sections.rs:14`, `rows.rs:94` | `library/detail` | m |
| Identité de notation en deux copies (celle du kit accepte une clé TMDB 0, négative ou NaN) ; « même note recliquée = retirée » en trois copies | `P/tentacle-gpui-kit/src/cards/…`, cf. relevé, contre `C/library/detail/ratings.rs:147` | appeler | p |
| ✔ Fraîcheur de « Pour vous » 60 s au bureau contre 5 min dans le moteur, qui a la constante | `P/…browse/src/reco/mod.rs:43` contre `C/discovery/reco_query.rs:15` | cache au moteur (§ 1.10) | p |

### 1.9 Réglages, notifications, statistiques — 32 A (29 p, 3 m) · 4 A-bureau · `zones/reglages-social.md`

Le CATALOGUE des réglages (`wide.json`, parité `settingsCatalog`) et le guide des bandes-annonces sont lus du moteur.

| Constat | `fichier:ligne` | Place | Coût |
|---|---|---|---|
| ✔ « Toujours là ? » : la vue lit `enabled / afterMs / countdownMs` à la RACINE d'un document que le moteur rend en `{ stored, settings }` → défauts toujours affichés (et écriture sans doute refusée) ; les intentions dédiées existent | `P/tentacle-gpui-accounts/src/settings/still_watching.rs:35-40` contre `C/accounts/pref_shapes.rs:60-66`, `C/playback/intents/still_watching.rs:42-59` | appeler les intentions | p |
| ✔ Verre d'Octave, clé absente : kit → allumé ; moteur et Réglages → valeur de Tentacle. L'interrupteur peut dire « coupé » avec Octave en verre | `P/tentacle-gpui-kit/src/glass/setting.rs:44-49` contre `C/octave/mode/settings.rs:98` | appeler le moteur | p |
| Réglages « Cet appareil » : TOUS écrits par la vue (`kit::device`), jamais par une intention ; `tentacle_theme_mode`, `tentacle_liquid_glass` (et sa migration « un coupé d'avant oublié une fois ») inconnus du moteur — clés, formats et défauts égaux au TS | relevé § 4 (10 clés) | `accounts/device_settings` (le catalogue y est déjà) | m |
| Statistiques : seuils et calculs dans la vue (records ≥ 60 s / 2 j, « autres » < 1 %, animés ≥ 5 %, « peu d'historique » < 7 200 s), ni dans `core/` ni dans `shared` (dans les composants du web) | `P/tentacle-gpui-social/src/stats/sections/records.rs:103-140`, `languages.rs:15-163`, `distributions.rs:92-165` | `community/stats_view` | m |
| Notifications : sondage de 30 s par minuterie DANS la vue ; « mène quelque part » décidé dans la vue | `P/…social/src/notifications/mod.rs:27`, `destination.rs:18-20` | `community/` | p |

### 1.10 Kit, façade, binaire — 10 A (6 p, 4 m) · 11 A-bureau · `zones/kit-facade.md`

| Constat | `fichier:ligne` | Place | Coût |
|---|---|---|---|
| **Le cache des réponses vit dans le kit** : fraîcheur donnée page par page (37 `cached`, de 8 s à 1 h), invalidation vue par vue, sans essai ; contredit déjà le moteur (60 s contre 5 min, ✔ § 1.8) | `P/tentacle-gpui-kit/src/engine/cache.rs:43`, `resource.rs:104` | une politique de fraîcheur PAR INTENTION au moteur (le TS a ses `staleTime` : à recopier) | m (g si le cache entier entre) |
| ✔ Tri du texte prêté au moteur = `PlainCollator` (point de code) : « Élite » après « Zorro » (favoris, utilisateurs, candidats de la Famille, Octave) — le contrat `host/collation.rs` dit « comme `Intl.Collator` » | `P/tentacle-client/src/bridge/collate.rs:34`, `P/tentacle-gpui-shell/src/host.rs:106` | C, mais FAUX : une collation ICU-lite ou `icu_collator` côté hôte | m |
| Images : seul `reqwest` du kit, sa politique (6 connexions, 30 s) et ses relances (2 s, 8 s, 30 s puis 60 s ; le web abandonne après 8 s) | `P/tentacle-gpui-kit/src/images/loader.rs:139` | C pour l'octet ; la politique de relance → `net/policy` | p |
| Avis d'erreur 4 s et trois visibles, contre 6 s et quatre (web) | `P/tentacle-gpui-kit/src/components/toast.rs:20` contre `Toast.tsx:33` | B, mais à aligner | p |

### 1.11 Coquille — 9 A (7 p, 2 m) · 9 A-bureau · `zones/coquille.md`

| Constat | `fichier:ligne` | Place | Coût |
|---|---|---|---|
| La barre affichée = barre du moteur + pages d'extension collées à la fin par la vue ; l'éditeur ne les connaît pas ; « Réinitialiser » ne désépingle pas Ma liste / Mes favoris | `P/tentacle-gpui-shell/src/top_nav.rs:174`, `bar_editor.rs:30` contre `C/library/nav_bar/mod.rs:146,207-210`, `C/extensions/pages/nav.rs:149` | `library/nav_bar` : une seule liste ordonnée | m |
| Ce que la barre offre (recherche, Watch Together, cloche, « Plus ») selon hors ligne et fonctions : combiné dans la vue | `P/…shell/src/nav_menu.rs:147-190`, `top_nav.rs:168-176,209,290` | `library/nav_bar` | m |
| Séquence de démarrage `Configure → Restore → Features` et délai de 12 000 ms (moteur : 30 000) écrits dans la coquille | `P/…shell/src/engine_boot.rs:60,65` contre `C/net/policy.rs:19` | `door::boot` | p |
| Gardes de route écrites dans cinq crates de vue (`/admin` : `P/tentacle-gpui-admin/src/lib.rs:62`) | cf. relevé | `session` : « cette route est-elle ouverte à cette séance ? » | p |

### 1.12 Administration et extensions — 17 A (1 g, 5 m, 11 p) · 23 A-admin · `zones/admin-extensions.md`

Le tableau de bord vient du moteur (`admin.overview`, parité avec `attentionModel.ts`). Le **contrat** des vues
d'extension (nœuds, champs) est dans `C/extensions/views/` ; leur **comportement d'hôte**, non.

| Constat | `fichier:ligne` | Place | Coût |
|---|---|---|---|
| **Gros** : l'hôte des vues d'extension — vie d'un volet (file des changements d'état, vue perdue relancée après 5 s), effets d'une réponse de geste, anti-rebond 250 ms — n'existe que dans la crate GPUI, sans essai. Une TV ou un mobile qui affichent une page d'extension devront TOUT refaire | `P/tentacle-gpui-extensions/src/pane/life.rs`, `act.rs:139`, `pane/forms.rs:80` | `extensions/views/host` | g |
| Second étage d'état client : registre (30 s, 2 s, relances 2 / 5 / 15 s), cache des vues (48), préchauffage (8 s) | `P/…extensions/src/registry_state.rs:8-12`, `cache.rs:15`, `warm.rs:21` | `extensions/` | m |
| Cache des notes `SCORES` jamais vidé au changement de session (probable : la note du compte précédent reste) | `P/…extensions/src/nodes/card_stars.rs:24` | défaut, à vider | p |
| A-admin : accès à distance et migration recomposés dans la vue alors que `remote_plan`, `remote_verdict`, `migration_view` existent (intentions jamais appelées) ; `admin.call` générique pour onze pages qui nomment leurs routes | cf. relevé | appeler | m |

## 2. Synthèse chiffrée

| Zone | A (p / m / g) | A-bureau | Doublons de `core/` | Le plus lourd |
|---|---|---|---|---|
| Hors ligne, connectivité | 30 (25 / 4 / 0) | 3 | 5 | porte « garder » et droits |
| Octave | 33 (≈23 / ≈10 / 0) | 5 | 3 | pilotes de la tenue à jour et de la reprise |
| Watch Together | 25 (22 / 3 / 0) | 6 | 2 | où c'est offert, boîte des invitations |
| Mises à jour, nouveautés | 8 (5 / 3 / 0) | 14 | 2 | ordre des fenêtres du démarrage |
| Famille, comptes | 44 (37 / 6 / 1) | 10 | 6 | gestes de la Famille en JSON brut |
| Lecteur (séance) | 25 (18 / 6 / 1) | 8 | 3 | machine d'ouverture |
| PiP, vidéo native | 8 (8 / 0 / 0) + 4 ? | 10 | 2 | budgets mpv |
| Parcourir, fiche | 42 (33 / 9 / 0) | 7 | 6 | survol figé, recherche |
| Réglages, social | 32 (29 / 3 / 0) | 4 | 9 | réglages d'appareil écrits par la vue |
| Kit, façade | 10 (6 / 4 / 0) | 11 | 1 | cache des réponses, tri |
| Coquille | 9 (7 / 2 / 0) | 9 | 2 | barre ordonnée en deux moitiés |
| Admin, extensions | 17 (11 / 5 / 1) + 23 A-admin | 1 | 4 | hôte des vues d'extension |
| **Total** | **≈ 287 (≈ 229 / ≈ 55 / 3)** | **≈ 88** | **≈ 45** | |

Un « A ? » compte comme A. Les comptes des relevés sont honnêtes mais pas exhaustifs : chaque relevé dit ce qu'il n'a
pas lu (§ 1 de chaque fichier) — ≈ 30 % des fichiers de vue n'ont été que parcourus par `rg`.

## 3. Ce que le bureau obtient du moteur HORS de la porte

Relevé mécanique (`node apps/desktop/tools/engine-door-check.mjs --list`, § 8) :

| Chemin | Nombre | Ce que ça coûte à la TV et au mobile |
|---|---|---|
| Règles du moteur appelées en FONCTION depuis une crate (`tentacle_core::…`, hors types) | 40 (27 règles, 6 constantes…) | rien de moins si la même règle a une intention ; sinon, inaccessible |
| Règles et constantes réexportées par la façade (`tentacle-client/src/types/`) — son en-tête dit « jamais une fonction » | 81 (59 règles, 22 constantes) | idem |
| Fichiers qui ouvrent le réseau eux-mêmes (`reqwest`, `std::net`) | 11 | C pour la plupart (octets, images, mises à jour) ; `probes.rs` porte des règles |
| Clés `tentacle_*` écrites en toutes lettres dans une crate du bureau | 69 (34 coquille, 10 Octave, 8 comptes, 8 lecteur…) | la clé et son FORMAT se décident hors du moteur |

**Sur les 90 règles distinctes atteintes hors de la porte, 73 ne sont citées par AUCUN fichier de porte du moteur**
(recherche du nom dans `door*`, `intents/`, `handle*`, `answers*`) : un client JSON n'a aucun moyen de les obtenir.
Les plus lourdes : tout le diagnostic d'un échec de lecture (`playback::problems::*`, `playback::recovery::*` — 13
règles), le texte des dates et durées (`text::when::*`, `text::clock::*`, `text::calendar::*`), la rotation de la
bannière (`billboard_activity`, `billboard_idle`, `remaining_in_cycle`), la recherche (`highlight`, `search_labels`),
le contrôle parental (`parental_model`), les statistiques (`analyze_rhythm`, `heat_level`…), la connexion par code
(`pair_entry`), la sélection hors ligne (`toggle_selection`…). Pour le web en WebAssembly ce n'est pas un problème (il
lie le moteur) ; **pour la TV et le mobile (React Native derrière la bibliothèque native, `core/README.md`), si** : ils
n'auront que la porte JSON. Chacune demande une intention de plus (petit, souvent < 1 h : la règle est pure).

À l'inverse (relevé kit-façade, recherche littérale, à confirmer) : ≈ 550 variantes d'intentions sur ≈ 940 ne sont
jamais employées par le bureau — la plupart sont des règles pures offertes à un client JSON. À regarder parce que leur
absence est un DÉFAUT et pas un choix : `SessionIntent::NetworkChanged`, `JellyfinRouteFailed`,
`CapabilitiesIntent::Refresh`, `AppUpdateIntent::SetPlaying` (✔ zéro appel), `FamilyIntent::PinReminder` (✔),
`octave` `liveSave` / `liveRestore` / `declaredPlayback` / `musicRights`, `admin` `RemotePlan` / `DatabaseMigration` /
`Remigrate`.

## 4. Les clés de stockage

69 clés écrites par les crates du bureau, 85 occurrences dans la coquille seule. **Noms et formats : égaux à ceux du
web et du mobile** partout où les relevés ont comparé (lecteur : `tentacle_player_volume` entier 0-100,
`tentacle_player_muted` « 1 » / « 0 » ; PiP ; décodage ; aperçus ; économie de données ; Octave ; réglages d'appareil).
Ce qui ne l'est pas :

- `tentacle_downloads_root` et `tentacle_downloads_background` : inconnues du TS, en doublon de `storage_root` /
  `background_transfers` de la base du moteur ; l'effet « arrière-plan » n'est pas branché.
- `tentacle_wt_invites_shown` (TS) et `tentacle_octave_player` (TS : la reprise d'Octave) : absentes du bureau.
- Le bureau ÉCRIT la valeur par défaut là où le web et le mobile RETIRENT la clé (bénin aujourd'hui, mais une
  migration future « clé absente = nouveau défaut » ne jouera pas au bureau).
- La liste des clés SECRÈTES (coffre plutôt que stockage) est choisie par chaque hôte : 4 au bureau, 3 au mobile.

**La règle à poser** : une clé `tentacle_*` lue pour DÉCIDER est une clé du moteur (`context.services.store`), déclarée
avec son format et son défaut dans le domaine qui la lit ; une crate du bureau ne nomme que les clés purement
d'interface (taille d'une fenêtre, place du PiP).

## 5. Ce qui ne passe par aucune règle testée

Sans un seul essai côté bureau : `update_ui/`, `update/driver.rs`, `start.rs` ; `notifications/`, `stats/` ;
`profiles/screen.rs`, `ops.rs` ; `stage/problem/*` (diagnostic, traduction des codes mpv) ; `stage/outage.rs` ;
`wt_port/` (cadences, écho) ; `engine/cache.rs` (fraîcheurs) ; `pane/life.rs`, `act.rs` (hôte des extensions) ;
`cards/preview/warm.rs` ; `video/ending.rs` ; `hdr/mod.rs`.
Règles du moteur sans aucun cas de parité avec le TypeScript (par nom, à confirmer au contenu) : `octave/player/reports`,
fondu, plan de tenue à jour, portée hors ligne d'Octave ; `watch_together/transport`, `chat/thread`, `chat/state`,
`playback_link` ; `family/pin_reminder`, `picker_setting`, `session/pairing`, `quick_connect`, `session/store` ;
`app_update/server_notice`, `library/whats_new` ; `library/nav_bar` ; `size_text` (tailles) ; le tri du texte.

## 6. Rust ≠ TypeScript : là où le comportement cessera d'être identique

**Fait de structure, d'abord.** Le moteur a été porté dans un clone (`Tentacle-Coeur`) dont la base commune avec ce dépôt
est `0660079d1` (12/11/2026). Les tests TypeScript `*.parity.test.ts` qui ÉCRIVAIENT les cas communs vivent dans le
clone (214 fichiers) : **ce dépôt n'en a aucun**. `core/parity/**/*.cases.json` est donc un INSTANTANÉ du 12/11 au
29/11, que seuls les essais Rust relisent : **une règle TypeScript qui change ici ne casse plus rien côté Rust**. Depuis
la base, 28 fichiers TypeScript de règles ont bougé dans ce dépôt (Octave : cadences « app derrière », reprise ;
Famille : limite de profils ; capacités ; connexion rapide ; vues d'extension).

Écarts trouvés, relus sur les deux lignes :

| # | `core/` (Rust) | TypeScript | Ce qui diffère pour l'utilisateur |
|---|---|---|---|
| R1 ✔ | `C/octave/player/reports.rs:10` — progression toutes les 15 s, toujours | `packages/shared/src/octave/playbackReports.ts:33-43` — 15 s au premier plan, 60 s app derrière, progression portée par le battement du socket (55 s), secours 95 s (lot batterie du 08/11, jamais porté) | un mobile sur le moteur réveillerait le modem 4× plus souvent en arrière-plan : la batterie du lot « bat » perdue |
| R2 | tenue à jour d'Octave hors ligne : au lancement et au geste (le déclencheur n'est même pas au moteur) | `packages/offline-core/src/music/autoSync.ts:7-34` — à la reconnexion, s'arrête hors ligne, suit `music:*` | ajout depuis un autre appareil : immédiat sur mobile, au lancement suivant au bureau (**K-4, K-5**) |
| R3 ✔ | `C/app_update/server_notice.rs:157` — « Ne plus afficher » offert sans lire `known` | `packages/shared/src/notices/noticePolicy.ts:132-134` (`canDismissForGood` : seulement si le serveur sait le retenir) | face à un serveur d'avant, le bouton est offert et ne retient rien |
| R4 | `C/app_update/server_notice_read.rs:27-36` — masquage non lu traité comme « aucun » ; 2 avis sur 4 (`adminKey`, `tmdbKey` absents) | `packages/shared/src/notices/serverUpdateNotice.ts:130` | l'avis revient tant que les préférences ne sont pas lues ; deux avis n'existent pas |
| R5 ✔ | `C/connectivity/probe.rs:51-57` — Jellyfin trop lent derrière un Tentacle qui répond = « Jellyfin » (voulu, H-9) | web `apps/web/src/offline/connectivityStore.ts:152-153` = « serveur » ; `packages/shared/src/connectivity/connectivityCase.ts:31` rend `timeout` → « serveur » | le message dit une cause différente selon l'appareil. Décision H-9 à reporter dans `connectivityCase.ts` (TV, mobile) |
| R6 | sonde : 5 s PAR ÉTAPE | TS : 5 s EN TOUT | verdict plus lent sur un lien mauvais |
| R7 ✔ | `C/watch_together/chat/runtime.rs:190` — coupe à 500 caractères Unicode (`chars()`) | `packages/api-client/src/watchTogether/chat/useWtChat.ts:170` — 500 unités UTF-16 (`slice`) | un message d'emojis est coupé à des longueurs différentes ; le serveur, lui, compte comme le TS |
| R8 | `C/watch_together/drive/snapshot.rs:209` — « posé sur la cible » rend toujours `None` | ancien bureau 0,1 s, mobile 0,15 s | l'atterrissage d'un saut de groupe n'est plus attendu |
| R9 | `C/watch_together/chat/` — pas de redemande de l'historique à 600 ms | `useWtChat.ts:164-165` | chat vide après une reconnexion rapide |
| R10 | `C/admin/services_page.rs:154` — « redémarrage attendu » exige `engine.is_none()` | `serviceSummary.ts:49` (et la copie de la vue du bureau) | deux pages du même bureau peuvent se contredire |
| R11 | `C/admin/overview.rs:26` — `CLIENT_MIN_SERVER = "1.23.0"` en dur | `versions.json` → `minServer` (égal aujourd'hui, tenu par rien) | au prochain relèvement, le bureau oubliera |
| R12 | Octave : 6 artistes montrés (bureau, web) | 8 (mobile) | — |
| R13 | ✔ `C/octave/mode/settings.rs:98` (= `shared`, = mobile) | `apps/web/src/theme/octaveAppearance.ts:27-30` (= kit du bureau) | verre d'Octave allumé ou non selon l'app, clé absente |

Constantes relues ÉGALES (pour ne pas les rechercher) : les 48 de Watch Together ; limites de la Famille, connexion
rapide, sondage et code de jumelage ; délais de relance et cadences de sonde du hors ligne ; moteur mpv, 20 temps
d'aperçu, temps du salon, rognage ; dizaine de constantes d'Octave.

Écarts de l'inventaire du TypeScript (`zones/inventaire-ts.md`, 29 fichiers TS changés depuis `0660079d1`) :

| # | `core/` (Rust) | TypeScript | Ce qui diffère |
|---|---|---|---|
| R14 | battement du socket absent : `C/…/server_channel.rs:185` envoie le ping sans le signaler | `packages/api-client/src/socket/keepaliveBeat.ts`, `music/player/socketReportPacing.ts` (08/11) | R1 n'a même pas l'évènement qui le porterait |
| R15 | reprise d'Octave : la règle pure seule, aucun pilote d'écriture | `packages/api-client/src/music/player/playerResume.ts` (15 → 30 s, pendant l'écoute seulement), `playerResumeStore.ts` (08/11) | mobile : la reprise s'écrit ; moteur : rien |
| R16 ✔ | `C/session/rapid/codes.rs:26-28` — le QR porte `<serveur>/c#…` (correctif I-14 du 30/11) ; l'ancienne forme est LUE | `packages/shared/src/quickConnect/quickConnectContract.ts:219` — encore `https://tentacletv.app/c` | ici c'est le TS qui est en retard : web et mobile écrivent l'ancien lien |
| R17 ✔ | `C/family/rules/capacity.rs:46-48` — `can_accept_invitation` contre la constante `FAMILY_MAX_PROFILES` | la limite RÉGLÉE par l'administration (`family.profilesLimit`, 01/12, `familyLimits.ts`) | une famille dont l'admin a relevé la limite refuse une invitation au bureau |
| R18 (4K) | `C/playback/recovery/outage_scope.rs` — une panne de Jellyfin ne concerne JAMAIS un fichier gardé (K-1, voulu par Damien) | `packages/api-client` `outageView` / `useOutageGate` — le bandeau sur toute lecture | le mobile montrera la panne sur un fichier local tant que la règle n'y est pas reportée |

Vérifiés IDENTIQUES par l'inventaire : les 74 capacités (`serverCapabilities.ts` contre `C/capabilities/table.rs`, même
ordre, mêmes `since` — la table Rust est générée du TS), limites et `capacityError` de la Famille, le reste de la
connexion rapide (durées, codes, 13 refus), le contrat des vues d'extension (41 icônes, 23 nœuds, mêmes bornes).

**Le registre des retraits ne décrit pas ce dépôt** : `core/tools/retired/*.json` dit 96 règles TS « remplacées », dont
74 `keptFor: null` (« le module ne doit plus exister ») — ✔ 91 des 96 modules existent encore ici, et la TV, le mobile et
le web les jouent. `core/tools/check.sh:38` le contrôlerait (`retired-ts-check.mjs`), mais ce script n'est pas joué dans
ce dépôt (`apps/desktop/packaging/check.sh` ne l'appelle pas). Conséquence : **toute règle « reprise » vit en double
aujourd'hui** (TS pour TV, mobile, web ; Rust pour le bureau), sans parité vivante (§ 6, début). Ni `packages/core` (la
face JavaScript du moteur) ni `packages/core-native` (le module React Native) ne sont dans ce dépôt : la TV et le mobile
n'ont aujourd'hui AUCUN moyen de charger le moteur.

**Ce que la TV et le mobile jouent et que le moteur n'a pas** (inventaire, ordre de grandeur, 1 192 modules TS hors
essais) : 89 repris au registre, ≈ 500 avec un pendant dans `core/` hors registre, 25 dans le bureau seul, ≈ 580 absents
— dont ≈ 245 crochets React d'`api-client` (pas des règles) et ≈ 170 de `tv-core` (aux deux tiers la navigation TV, qui
peut rester en TS). Manques lourds — TV : la session de profil de la TV, le déjumelage, la révocation (16 modules,
≈ 1 700 lignes) ; règles TV en double avec le bureau (titres absents, rangées reco, bannière, sections de recherche,
lecteur de bandes-annonces). Mobile : le pont du moteur audio natif d'Octave (≈ 900 lignes) ; l'hôte natif du hors ligne
en arrière-plan ; préférences de pistes, vue locale et magasin de la musique gardée (≈ 1 230 lignes) ; lien partagé,
Shazam, radio de recherche (≈ 460 lignes, absents partout).

## 7. Défauts visibles aujourd'hui (bureau ≠ référence), trouvés en passant

Hors périmètre de l'audit, mais Damien les verrait : à confier aux axes ou à une vague suivante.

| # | Défaut | `fichier:ligne` | Axe |
|---|---|---|---|
| D1 ✔ | Réglages de lecture du compte jamais passés au lecteur : intro auto, délai d'auto-saut, épisode suivant restent aux défauts | `P/tentacle-gpui-player/src/session/overlay.rs:159` | hors lot (petit) |
| ~~D2~~ | ~~Coquille de lecture toujours « solo »~~ — **FAUX, retiré à 4 h 05** : le moteur remplit les faits de groupe (`C/playback/intents/overlay.rs:77`, `fill_overlay_facts`) | — | — |
| D3 ✔ | « Toujours là ? » : Réglages lit le mauvais niveau du document → défauts affichés | `P/tentacle-gpui-accounts/src/settings/still_watching.rs:35-40` | hors lot (petit) |
| D4 ✔ | « Déjà sur l'appareil » vrai pour un épisode en erreur ou annulé : plus redemandable | `P/tentacle-gpui-offline/src/keep/checklist.rs:66-70` | `hors-ligne` (K-3) |
| D5 ✔ | Tri sans accents ni langue : « Élite » après « Zorro » | `P/tentacle-client/src/bridge/collate.rs:34` | hors lot (moyen) |
| D6 ✔ | Verre d'Octave allumé, clé absente, quand Réglages dit « valeur de Tentacle » | `P/tentacle-gpui-kit/src/glass/setting.rs:44-49` | hors lot (petit) |
| D7 ✔ | Boîte des invitations Watch Together rouverte à chaque lancement | `P/tentacle-gpui-social/src/wt/inbox.rs:27-39` | `wt` |
| D8 ✔ | Rappel « code PIN conseillé » jamais affiché (le moteur l'a) | — (`FamilyIntent::PinReminder` jamais appelé) | `famille-bureau` (K-18) |
| D9 ✔ | « x / 6 profils » en dur | `P/tentacle-gpui-accounts/src/settings/family_card.rs:212` | `famille-bureau` |
| D10 | Un compte privé de hors ligne se voit offrir « Continuer hors ligne » | `P/tentacle-gpui-accounts/src/profiles/unreachable.rs:51` | hors lot |
| D11 | Note d'une carte d'extension gardée d'une session à l'autre (probable) | `P/tentacle-gpui-extensions/src/nodes/card_stars.rs:24` | hors lot |
| D12 ✔ | Avis de mise à jour : `SetPlaying` jamais envoyé (la vue compense par la route) | `P/tentacle-gpui-shell/src/update_ui/mod.rs:210` | `maj` |

## 8. Ce que les gardes d'aujourd'hui ne voient pas — et la garde ajoutée

`gpui-deps-check.mjs` tient les ARÊTES (une zone ne dépend que de la façade, du kit, de GPUI, de serde) et interdit
`reqwest` / `std::net` / `rusqlite` dans les sept zones de VUE. `extension-traces-check.mjs` interdit les noms
d'extension. Elles ne voient pas :

1. **Le socle** : `tentacle-gpui-kit`, `-shell`, `-player`, `-offline` ne sont pas des « zones de vue » pour la garde —
   ils dépendent de `tentacle-core` et de `reqwest` en direct (11 fichiers réseau, 40 règles appelées en fonction).
2. **La façade elle-même** : `pub use tentacle_core::…::une_fonction` passe — 81 règles et constantes réexportées.
   L'arête `zone → tentacle-client` est permise, donc tout ce que la façade réexporte l'est.
3. **Une règle écrite dans la vue sans rien importer** : seuil, minuterie, `Duration`, machine à états, JSON brut lu
   à la main (`overview["…"]`), nom de route écrit dans une vue (`ServerCall`).
4. **Les clés de stockage** écrites par une vue.
5. **La parité** : plus aucun test TypeScript n'écrit les cas communs dans ce dépôt (§ 6).

**Garde ajoutée** (commit `60adc7120` sur `claude/v4k-coeur-0eea55`) : `apps/desktop/tools/engine-door-check.mjs`,
relevés purs dans `engine-door-lib.mjs`, 11 essais (`node --test apps/desktop/tools/engine-door-check.test.mjs`, verts),
liste FERMÉE `engine-door-allow.json` (40 + 81 + 11 + 69 entrées d'aujourd'hui). Elle ne juge pas l'existant : elle
**refuse qu'un chemin de côté NOUVEAU naisse sans qu'on l'écrive**, et refuse une entrée PÉRIMÉE (la liste ne permet
jamais plus que l'arbre). Couvre les points 1, 2 et 4 ; pas le 3 (une règle sans import) ni le 5. Aucun faux positif
sur l'arbre d'aujourd'hui (commentaires, essais `#[cfg(test)]`, fichiers d'essai, URL dans une chaîne : écartés, essais
à l'appui). **Pas encore branchée** à `apps/desktop/packaging/check.sh` : à ajouter par le coordinateur (une ligne,
`step "bureau : porte du moteur"; node tools/engine-door-check.mjs`, à côté de `gpui-deps-check.mjs` ligne 52) et ses
essais à `quality.yml` — **j'ai laissé ces deux fichiers aux axes qui les possèdent cette nuit**. Chaque palier de
cette nuit qui ajoute un chemin de côté le fera apparaître (« NOUVEAU ») : c'est ainsi que je relis.

## 9. L'ordre de marche pour la TV et le mobile

Le principe : **avant de brancher une plateforme, le moteur doit pouvoir TOUT dire par la porte JSON** — sinon la TV et
le mobile réécrivent, et divergent. Quatre étapes, chiffrées en jours d'une session (hors relecture).

**Étape 0 — rétablir la preuve et le pont (2-3 j, AVANT tout)** : rapatrier les `*.parity.test.ts` du clone dans ce dépôt
(ils écrivent `core/parity/`), avec `packages/core` (face JS, types générés) et `packages/core-native` (module React
Native) ; rebrancher `core/tools/parity.sh` et `retired-ts-check.mjs` (après avoir remis le registre au vrai : ce qui est
retiré l'est, sinon `keptFor`) ; réécrire les cas des 29 règles TS changées depuis la base. Sans cela, chaque changement
de règle d'un côté diverge en silence. Brancher la garde de la porte (§ 8).

**Étape 1 — tout ce que le bureau lit HORS de la porte reçoit une intention (2-3 j)** : les 73 règles sans intention
(§ 3), par domaine — `playback::problems/recovery` (diagnostic), `text::*` (dates, durées), `library::home::billboard`,
`library::search`, `family::parental_model`, `community::stats_view`, `accounts::pair_entry`, `offline::rules::catalog`.
Petit chacune, mécanique. Puis la façade cesse de réexporter des fonctions (la garde le tiendra).

**Étape 2 — les écarts Rust ≠ TS et les doublons divergents (3-4 j)** : R1 à R13 (§ 6) ; les ≈ 45 doublons de vue
(§ 2) remplacés par l'appel au moteur ; les défauts D1-D12 (§ 7). Le plus urgent pour le MOBILE : R1 + R14 + R15 (le lot
batterie, ≈ 200 lignes), R2 (tenue à jour d'Octave). R16 : c'est le TS à mettre à jour. Pour la TV : R5 (cause de panne), les
réglages d'appareil au moteur.

**Étape 3 — les PILOTES au moteur, par ordre d'usage sur TV et mobile (≈ 15-20 j)** :

| Ordre | Pilote | D'où | Pour | Coût |
|---|---|---|---|---|
| ✔ 1 (26/12) | Séance de lecture : ouverture / renégociation, séance locale, portillon de panne, sondes et diagnostic | `tentacle-gpui-player/src/session/`, `stage/outage.rs`, `stage/problem/` | TV, mobile | g (3-4 j) |
| 2 | Cache des réponses : fraîcheur par intention, invalidation par évènement | `tentacle-gpui-kit/src/engine/` | TV, mobile | m-g (2-3 j) |
| 3 | Famille : gestes typés (fin des `ServerCall` à corps JSON), « Qui regarde ? » (machine, une fois par processus), rappel du PIN, ordre des fenêtres du démarrage | `tentacle-gpui-accounts/src/profiles/`, `settings/`, `whats_new/` | TV (profils), mobile | g (3 j) |
| 4 | Octave : tenue à jour hors ligne (déclencheurs, `music:*`), reprise, carnet de l'ordre, sessions déclarées | `tentacle-gpui-octave/src/data/` | mobile | m-g (2-3 j) |
| 5 | Hors ligne vidéo : surface « garder » (droits), lot de titres, statut par titre, retour au compte | `tentacle-gpui-offline/src/keep/`, `profiles/fallback.rs` | mobile | m (1-2 j) |
| 6 | Watch Together : où c'est offert, boîte des invitations, faits de groupe pour la coquille de lecture, cadences du port | `tentacle-gpui-social/src/wt/`, `stage/wt_port/` | TV, mobile | m (1-2 j) |
| 7 | Parcourir : survol par titre, page de recherche, « Pour vous » (froid, visite, retrait au lâcher — absent du moteur ET du bureau), fiche (saison ouverte, sections) | `tentacle-gpui-browse/`, `-detail/`, `-kit/src/cards/` | TV, mobile | m (2 j) |
| 8 | Réglages d'appareil au moteur ; statistiques ; notifications ; barre en une liste | `-accounts/src/settings/`, `-social/`, `-shell/src/top_nav.rs` | TV, mobile | m (2 j) |
| 9 | Hôte des vues d'extension (vie d'un volet, effets, anti-rebond, registre) | `tentacle-gpui-extensions/` | TV, mobile (si les extensions y vont) | g (3 j) |
| — | Restent au bureau (A-bureau, à garder purs et testés) : PiP, plein écran, fenêtres, mpv (sauf budgets → étape 2), mises à jour du binaire, touches | | | — |

**Ce qui peut rester en TypeScript sans risque** : la navigation TV (`packages/tv-core` : intentions, tables de
télécommande, focus — déjà « une seule source » pour Apple TV et Android TV) et la présentation. **Total : ≈ 25-30 jours** (plus la session de profil TV, ≈ 3 j, et l'audio natif d'Octave, ≈ 3 j, côté plateformes)
de session avant qu'une TV branchée sur le moteur se comporte exactement comme le bureau — dont ≈ 4 j (étapes 0 et 1)
qui ne touchent aucun écran et rendent le reste vérifiable.

## 10. Relectures des paliers de la nuit

Une par palier, sous l'angle « la règle est-elle dans `core/`, pure et testée ? » : `coeur/relecture-<axe>.md`. Ce qui
s'y décide d'important pour la TV et le mobile sera reporté ici.
- famille-serveur `1a4cdb1e3` (K-16) : **OK** — routes et capacité égales TS ↔ Rust ; reste au bureau : des intentions
  TYPÉES pour les gestes d'administration, jamais `ServerCall` + JSON.
- famille-serveur `39cc318ef` (écran web) : **OK** — la règle de composition (`composeModel.ts`) est dans un dossier de
  composants du web : à porter dans `core/…/family/` si le bureau fait l'écran, jamais recopiée dans la vue.
- famille-bureau `7b63cf46a` (K-17, K-18) : **OK** — règles nées dans `core/…/family/picker_opening.rs` et `pin_startup.rs`,
  pures et testées, délais égaux au web ; données par la porte. Mais 5 règles + 2 constantes appelées en fonction par la
  façade (pas de porte pour la TV) et aucune parité TS (la référence est dans des composants du web).
- maj `2efa3cc4d` (K-13 à K-15) : **OK** — origine d'Apple tranchée au reçu dans `core/…/app_update/store_origin.rs`
  (testée), cadence du flux sortie de la coquille, `SetPlaying` enfin envoyé. Reste : la garde « lecture en cours » de
  la vue, en double de la règle du moteur.
- famille-serveur `89d4c245e` (propriétaire) : **OK** — route égale des trois côtés ; le brouillon de composition est
  passé dans `shared` (une seule source TS).
- maj `95a64b0a3` (doc) : **OK**.
- wt `cfdc1d1fb` (K-11, K-12) : **OK** — perte des messages SyncPlay entre les deux sockets de l'appareil corrigée DANS
  le moteur (testée) ; la règle clic / glisser a quitté la vue pour `core/…/watch_together/chat/press.rs`. Mon constat
  D2 était faux (corrigé).
- hors-ligne `0a4b5e5d5` (K-1 à K-3) : **OK** — trois règles nées dans le moteur (Réessayer par la porte ; `device_index`
  porté fidèlement de `deviceIndex.ts` ; portée de la panne). Divergence VOULUE R18 à reporter dans le TS du mobile.
- pip `bcd07f51d` (K-8 à K-10, macOS) : **OK** — macOS réemploie `docked.rs`, `resize.rs`, `rules.rs` (communs, testés) ;
  marge et taille de départ devenues règles communes (relevés de l'audit suivis). Seuils de geste de `view_hand.rs` à
  rendre purs avant Windows.
- octave `41081d741` (K-4 à K-7, relu par avance) : **OK** — le déclencheur de la tenue à jour est passé dans le moteur
  (`octave/door/offline_sync_auto.rs`, portage d'`autoSync.ts`, par la porte, testé) : écarts R2 et `music:*` FERMÉS ;
  meilleure qualité gardée à côté de l'ancienne (`offline/engine/music/version.rs`).
- famille-bureau `5eaeb5a97` (écran admin du bureau) : **OK** — gestes par intentions TYPÉES (`family/admin_families_door.rs`),
  aucun JSON dans la vue. Écart web ↔ bureau sur le brouillon de composition (qui devient propriétaire), à porter au moteur.
- wt `96c891ee0` (transcodé en séance) : **OK** — recul du démuxeur porté dans `core/…/playback/engines/seek_landing.rs`
  (constantes égales au web) ; mais la reprise d'un atterrissage en retard (`decide`) n'est appelée par personne.
- octave `41081d741` : relecture anticipée **confirmée** (même `sha`).
- wt `49a919b23` (boîte des invitations) : **OK** — mémoire des invitations présentées tenue par le moteur
  (`watch_together/inbox_shown.rs`, par la porte, même clé et même borne que `inboxShown.ts`) : écart D7 FERMÉ.
- octave `07b872f4f` (dernier palier) : **OK** — la taille annoncée lue comme un nombre JavaScript, dans le moteur.
- famille-bureau `9fab70edb` (A22) : **OK** — « x / 6 profils » en dur retiré ; la limite en vigueur vient du moteur
  (`family/server.rs` › `server_family_limits`, testée) : défaut D9 FERMÉ.

### Bilan des relectures (6 h 25)

**15 paliers relus, 15 OK** (aucun « à déplacer » bloquant) : famille-serveur ×3, famille-bureau ×3, maj ×2, wt ×3,
octave ×2, hors-ligne ×1, pip ×1. Sous l'angle de l'audit, la nuit a fait mieux que corriger des défauts : **chaque
règle nouvelle est née dans `core/`, pure et testée**, et plusieurs relevés de l'audit sont FERMÉS au passage :

| Relevé de l'audit | Fermé par |
|---|---|
| R2 + « `music:*` ne va nulle part » (tenue à jour d'Octave dans la vue) | octave `41081d741` — `core/…/octave/door/offline_sync_auto.rs` |
| D4 / K-3 « déjà sur l'appareil » (une règle par écran) | hors-ligne `0a4b5e5d5` — `core/…/offline/rules/catalog/device_index.rs` (portage de `deviceIndex.ts`) |
| D7 boîte des invitations rouverte à chaque lancement | wt `49a919b23` — `core/…/watch_together/inbox_shown.rs` (même clé que le TS) |
| D8 rappel du code PIN jamais affiché | famille-bureau `7b63cf46a` — `core/…/family/pin_startup.rs` + `PinProposal` |
| D9 « x / 6 profils » en dur | famille-bureau `9fab70edb` — `server_family_limits` |
| D12 `SetPlaying` jamais envoyé | maj `6c4cb411b` (dans `2efa3cc4d`) |
| Glisser du chat dans la vue (K-12) | wt `cfdc1d1fb` — `core/…/watch_together/chat/press.rs` |
| Gestes de la Famille en JSON brut (A21) — pour l'écran d'admin NEUF | famille-bureau `5eaeb5a97` — intentions typées `admin_families_door.rs` (l'existant des Réglages reste à faire) |
| ~~D2 lecture « solo »~~ | **constat faux**, retiré (le moteur remplit les faits de groupe) |

Restent ouverts, nés ou vus cette nuit : `seek_landing::decide` porté mais jamais appelé (wt) ; brouillon de
composition différent entre web et bureau (famille-bureau) ; garde « lecture en cours » en double dans la vue (maj) ;
seuils de geste de `pip/view_hand.rs` à rendre purs avant Windows ; R18 (pas de panne pour un fichier local) à reporter
dans le TS du mobile.

**Chemins de côté ajoutés cette nuit** (ma garde, à reprendre d'un seul `--update` après l'intégration de TOUTES les
branches, puis relire le diff de `engine-door-allow.json`) : `direct` +10 (maj 5, hors-ligne 3, wt 2), −1 périmé
(`library::health::outage::outage_view`) ; `facade` +10 (famille-bureau 9, hors-ligne 1). Toutes relues : des règles
pures du moteur appelées en fonction — même schéma que l'existant, à doter d'une intention à l'étape 1 de l'ordre de
marche (§ 9).
