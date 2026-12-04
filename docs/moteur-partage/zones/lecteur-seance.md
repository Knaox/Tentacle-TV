> **Correction (4 h 05, relecture wt)** : le constat n° 2 (`group_*` à `None`) est FAUX — le moteur remplit les faits
> de groupe lui-même (`core/…/playback/intents/overlay.rs:77`, `fill_overlay_facts`).

# Zone « lecteur — la SÉANCE de lecture » (audit cœur, vague 4K)

Dépôt W = `/Users/damienrouge/Desktop/Projet - local/Tentacle-TV/.claude/worktrees/v4k-coeur-0eea55`, lu au
commit `47181a2f2`. Lecture seule : rien compilé, rien exécuté — tout ce qui suit est tiré du CODE ; aucun
comportement n'a été éprouvé à l'écran.

Abréviations de chemin : `P/` = `apps/desktop/crates/tentacle-gpui-player/src/`, `K/` =
`apps/desktop/crates/tentacle-gpui-kit/src/playback/`, `D/` = `apps/desktop/crates/tentacle-gpui-detail/src/media/`,
`C/` = `core/crates/tentacle-core/src/`.

## 1. Couverture

**Lus en entier** (33 fichiers)
- `P/session/` : les 13 (`mod`, `engine`, `opening`, `pending`, `group_start`, `auto_quality`, `reports`, `watch`,
  `tracks`, `native_tracks`, `overlay`, `local`, `still_watching`).
- `P/stage/` : `mod`, `actions`, `input`, `outage`, `outage_notice`, `overlay`, `problem/{mod,probes,report,actions}`,
  `still`, `sound`, `trickplay`, `trick_sheets`, `quality_notice`, `episodes`, `panels`, `end_rating`, `waiting`, `target`.
- `P/chrome/` : `flash`, `quality`, `tokens`, `presence`, `settle`, `format`, `mod`.
- `P/contract/request.rs` ; `K/mod.rs`, `K/farewell.rs`.

**Lus en partie** : `P/stage/render.rs` (lignes 1-140), `P/stage/layers.rs` (10-70), `P/stage/system_media.rs` (1-59),
`D/versions.rs` (18-60), `D/actions.rs` (28-130), `D/mod.rs` (50-60), `P/chrome/{timeline,final_card,overlay,still_watching}.rs`
(les fonctions de règle seulement).

**Seulement parcourus par `rg`** (constantes, `Duration`, signatures, `tentacle_core`, `reqwest`, clés) :
`P/stage/{capsules,problem_screen,fullscreen_scope,hdr_steps,cursor}.rs`, `P/contract/state.rs` (l'énumération des
codes d'erreur seulement), le reste de `P/chrome/` (17 fichiers), `K/up_next.rs`, et `D/` en entier hors les trois
extraits ci-dessus (38 fichiers : la fiche elle-même n'est pas ma zone, je n'y ai cherché que ce qui prépare une lecture).

**Non lus** : `P/stage/wt_port/` et `P/stage/pip.rs` (à d'autres agents), `P/video/`, `P/pip/`, `P/preview/`, `P/hdr/`.
Côté moteur : seulement les fichiers cités, par extraits (`playback/overlay/{facts,frame}.rs`, `intents/reports.rs`,
`tracking/reporter/run.rs`, `problems/probes.rs`, `quality/media_quality.rs`, `watch/media.rs`,
`still_watching/presence.rs`, `recovery/startup_wait.rs`, `offline/rules/local_playback/progress.rs`) — les 313 fichiers
de `C/playback/` n'ont PAS été lus. Côté TypeScript : des `rg` ciblés, aucun fichier lu en entier.

## 2. Constats A / A-bureau

Le constat d'ensemble : le CHOIX (flux direct/remux/transcodage, palier, débit mesuré, pistes par défaut, reprise,
passages, « Toujours là ? », vue de la panne, diagnostic d'un échec) est bien calculé par `core/`. Ce qui reste au
bureau, c'est le FIL : l'ordre des demandes, l'état gardé entre deux demandes, les faits donnés au moteur, les
minuteries qui le rappellent — et c'est exactement ce qu'une TV ou un mobile devront réécrire.

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée dans core/ | coût |
|----|---------------|---------------|-------------------|------------------------|------|
| 1 | `P/session/overlay.rs:159` | Les réglages de lecture du COMPTE (intro : bouton / auto / rien, délai d'auto-saut, épisode suivant, affiche de fin) sont donnés VIDES à la coquille (`settings: Value::Object(Default::default())`) : le moteur retombe sur ses défauts. Réglages › Passages les ÉCRIT pourtant (`tentacle-gpui-accounts/src/settings/passages.rs:236`). | La lecture existe (`C/accounts/playback_prefs.rs:137`), mais la coquille prend ce qu'on lui passe (`C/playback/overlay/frame.rs:31`) ; la porte `C/playback/intents/overlay.rs` ne les complète pas. | `playback/overlay` : la coquille lit elle-même les réglages du compte (copie locale + resynchronisation) ; le champ `settings` des faits devient une surcharge de banc. | moyen |
| 2 | `P/session/overlay.rs:152-155`, `:160` | En séance Watch Together, la coquille reçoit `group_session: None`, `group_skip: None`, `group_skip_held: None`, `proposes_skip: false`, `scrubbing: None` : pour elle, la lecture est toujours solo et jamais en glisser. **A ?** — `wt_port/` (non lu) compense peut-être ailleurs ; `rg` ne trouve AUCUN autre constructeur de `PlaybackOverlayFacts` dans le bureau. | Règles présentes (`C/playback/overlay/session.rs:112`, `:162`, `:225`), jamais nourries. | `playback/overlay` + `watch_together` : le moteur connaît sa propre séance, il n'a pas à l'apprendre de la vue. | moyen |
| 3 | `P/session/local.rs:166` | « Vu » d'un titre gardé calculé par un appel DIRECT à `local_playback_state(…, None)` : le seuil du serveur (`MaxResumePct`) n'est jamais passé, c'est toujours le repli 90 %. | Règle : `C/offline/rules/local_playback/progress.rs:45` (repli `:24`). Elle dit la même chose que le TS ; c'est l'APPEL du bureau qui diffère (cf. § 6). | `offline` : `SavePlaybackState` reçoit secondes + durée et calcule ticks et « vu » avec le seuil que le moteur tient. | petit |
| 4 | `P/session/local.rs:30`, `:33`, `:63-82`, `:90-96`, `:100-128`, `:167`, `:187-196`, `:207-222` | Toute la séance LOCALE est filée par le bureau : 1,5 s laissées au moteur hors ligne pour dire s'il garde le titre (`LOOKUP_MAX`, sans équivalent TS), progression rangée toutes les 10 s (`SAVE_EVERY`), reprise à 0 si déjà vu, fusion séance servie / fichier gardé (pistes et reprise du fichier, le reste du moteur), fiche fabriquée depuis la méta du fichier (« S01E02 — Titre »), « rien à ranger si ticks = 0 et pas vu », `RestartPlayback` si vu, `SetNowPlaying` / `ClearNowPlaying`. | Morceaux : `local_playback_state` (ci-dessus), `format_episode_code` (`C/playback/tracking/episode_code.rs:28`), les intentions `OfflineLocalIntent::*`. Pas la séance. | `offline` (ou `playback/watch`) : une intention « ouvrir en local » qui rend la fiche fusionnée + la demande de chargement, et un battement « position locale » dont le moteur tient la période et l'arrêt. | moyen |
| 5 | `P/session/watch.rs:147-238` | La MACHINE d'ouverture et de renégociation : `Opening` (Pending / Ready / Refused / Failed, `P/session/opening.rs:13`), numéro de négociation qui écarte une réponse dépassée, et l'ORDRE des huit demandes — `ReportStop` si renégociation (`:161`), plafond Auto (`:166`), `OpenPlayback` (`:184`), `ReportPlayback` (`:204`), pistes natives (`:206`), chargement, échelle de qualité (`:224`), raison de la baisse (`:225`). Propre au bureau : aucun état du moteur ne la reflète. | non (chaque demande existe, pas leur enchaînement) | `playback/open` : une séance de lecture au moteur (intention « ouvrir / renégocier » → évènements d'état, flux, échelle, baisse). | gros |
| 6 | `P/session/watch.rs:85-91`, `:95-96` | Position de départ : celle de la SALLE si une séance porte ce titre, sinon `resume_seconds`, sinon 0 ; un sous-titre par défaut d'index négatif vaut « aucun ». | `resume_seconds` et les pistes par défaut viennent du moteur ; la priorité salle › reprise, non. | `playback/watch` : `WatchItem` rend `start_seconds` et `start_paused` déjà tranchés. | petit |
| 7 | `P/session/watch.rs:180-183`, `:244-245`, `:251-256` | « Auto » : le plafond mesuré l'emporte sur le palier manuel ; tout choix manuel désarme Auto pour CE titre (rien de retenu d'un titre à l'autre) ; le palier « affiché » = plafond si Auto, sinon palier manuel. | non (le moteur calcule le plafond, `QualityCap`, pas qui l'emporte) | `playback/quality` : état « auto / manuel » de la séance. | petit |
| 8 | `P/session/reports.rs:27`, `:39-48`, `:53-60`, `:84-94`, `:113-125` | Cadence du suivi côté hôte : la position n'est redonnée au moteur que si elle a bougé de ≥ 1 s ou à un bord de pause ; file « un rapport à la fois », une position en attente chassée par la suivante ; à la fin : dernière position PUIS arrêt ; `ReportStart` à la première image avec la position du moment ; jamais une position inconnue. Pur et testé (3 essais). | Le battement de 10 s est au moteur (`C/playback/tracking/session_bodies.rs:17`, `reporter/run.rs:77`) ; la cadence d'alimentation et l'ordre, non. | `playback/tracking/reporter` : il accepte la position brute et tient lui-même le pas et l'ordre. | petit |
| 9 | `P/session/engine.rs:107`, `:192-193` | Description de la lecture rapportée à Jellyfin : piste audio inconnue → index 0, `subtitle_stream_index` TOUJOURS `None` (le tableau de bord de Jellyfin ne sait pas quel sous-titre est affiché) ; reprise ≤ 0 → pas de `StartTimeTicks`. | non | `playback/tracking` : le moteur a déjà l'ouverture, il peut bâtir `TrackingPlaybackProps` seul. | petit |
| 10 | `P/session/tracks.rs:17-18`, `:34-61` | Après une lecture directe : attendre la liste des pistes du lecteur au plus 100 × 100 ms = 10 s, puis ne reposer une piste que si elle diffère. **A ?** — c'est une attente du lecteur mpv ; le mobile lit aussi par mpv et devra la refaire. | non | `playback/tracks/native` (délai et « ne rien reposer si identique »). | petit |
| 11 | `P/session/tracks.rs:103`, `:109-114` ; `P/session/native_tracks.rs:64-67`, `:134` | « Un sous-titre sans `native_url` est une IMAGE » ; « retirer une image incrustée sur un flux transcodé renégocie le flux » ; « la liste du lecteur est là dès qu'il a démarré ou qu'il liste une piste ». | non (le moteur rend `SubtitleSwitch`, sans connaître le sous-titre PRÉCÉDENT) | `playback/tracks/native` : `NativeSubtitleSwitch` reçoit l'index précédent et rend « renégocier ». | petit |
| 12 | `P/session/still_watching.rs:29`, `:63`, `:82`, `:117`, `:178` | « Toujours là ? » : la séance d'un lecteur à l'autre est gardée par le bureau (`LAST`, fil local) ; « en lecture » = démarré, pas en pause, pas en attente de données ; le pointeur ne compte qu'en phase `Watching` ; un geste local l'emporte sur un battement parti avant lui (génération). Aucun essai ici. | Les fonctions pures oui (`C/playback/still_watching/presence.rs:17`, `:26`), appelées en DIRECT ; la règle « pointeur seulement en lecture » et la génération, non. | `playback/still_watching` : une intention « geste » (activité, mouvement, continuer, pause) qui rend la séance ; l'état vit au moteur. | petit |
| 13 | `P/stage/outage.rs:108-118`, `:124`, `:131`, `:153-165`, `:168-194`, `:198-216` | Le FIL du portillon de panne : l'instance `OutageGate` et la santé de Jellyfin vivent dans la vue ; « revenu » = `recoveries` qui monte ; « en attente » = `buffering && started` ; quel appel du portillon à quel évènement ; réveil programmé à `wake_at` ; marge de 50 ms sur le prochain changement de vue ; lecture de `demuxer-cache-state` de mpv pour dire « flux perdu ». | Toutes les règles oui (`C/playback/recovery/outage_gate.rs`, `C/library/health/outage`), appelées en DIRECT, pas par la porte. | `playback/recovery` : une séance « panne » au moteur (faits du lecteur en entrée, effets `Reopen` / `Diagnose` / `Silence` en sortie), comme la coquille. | moyen |
| 14 | `P/stage/problem/probes.rs:21`, `:27-31`, `:64-70`, `:74-130` | Les SONDES d'un échec, écrites ici avec `reqwest` : `GET` + `Range: bytes=0-0`, suivi d'une liste HLS, « une erreur après une première liste = le flux répond », corps d'un 403 lu pour `playback_not_allowed` / `conversion_not_allowed`, délai dépassé ≠ réseau, agent « Tentacle TV - Desktop » ; et le verdict des serveurs : Jellyfin seul muet → `Jellyfin`, tout autre injoignable → `Backend`. | Part pure seulement (`C/playback/problems/probes.rs:11`, `:13`, `first_playlist_entry`, `is_playlist`) ; son en-tête dit « la requête elle-même est faite par la plateforme ». | `playback/problems` : une intention `ProbeStream` / `DiagnoseFailure` (le moteur a déjà reqwest et la session). | moyen |
| 15 | `P/stage/problem/report.rs:18`, `:21-29`, `:35-63`, `:76-83`, `:86-118` | Traduction d'un échec en forme commune : codes mpv qui accusent le lecteur (−2, −3, −14, −15, −20), libellés (−13, −16, −17, −18), « −18 à −16 = format illisible », code de refus → statut HTTP (`not_found` → 404…), requête nommée. Aucun essai. | non (`rg` : ni `MPV_ENGINE_ERRORS` ni ces libellés dans `C/`) | `playback/recovery/player_errors.rs` (qui porte déjà AVPlayer) : `mpv_failure`. | petit |
| 16 | `P/stage/problem/mod.rs:72-102`, `:113-134`, `:186-190`, `:204-237` | L'assemblage du diagnostic : un échec ne se signale qu'à son front ; la scène (transcodage, incrustation = transcodage ET sous-titre image, local, adresses connues) ; `transcode_allowed: None` (le droit du compte n'est jamais lu) ; ce qui est possible (palier inférieur trouvé par ÉGALITÉ de débit avec l'échelle, autre version relue dans `MediaSources`). Aucun essai. | Les règles oui (`plan_playback_diagnosis`, `finish_playback_diagnosis`, `describe_problem`, `C/playback/recovery/playback_diagnosis.rs:120`, `:141`), appelées en DIRECT. | `playback/problems` : avec la séance au moteur (n° 5), la scène et les possibilités se déduisent sans la vue. | moyen |
| 17 | `P/stage/problem/actions.rs:14-26`, `:47-78` | Gestes d'un échec : « Réessayer » reprend à la position de l'arrêt si la lecture avait démarré, sinon à la reprise de la fiche ; fiche inconnue → tout rouvrir ; « Qualité réduite » désarme Auto ; « Sans sous-titres », « Autre version ». Aucun repli AUTOMATIQUE sur le transcodage : `force_transcode: false` partout (`P/session/engine.rs:111`), zéro nouvel essai sans geste. | non | `playback/problems` : l'action rend la demande de réouverture. | petit |
| 18 | `P/stage/actions.rs:235-246` | Cible d'un saut relatif : part du saut encore EN VOL, bornée entre 0 et la durée. Pur, testé (2 essais). | non trouvé (`rg` ; seul le cumul de la pilule y est, `C/playback/overlay/flash.rs:120`) | `playback/overlay` ou `playback/quality` (à côté de `seekAccumulate`). | petit |
| 19 | `P/stage/end_rating.rs:39-46`, `:68-131`, `:92`, `:187-218` | La note sur l'affiche de fin : quand elle existe (pas en local, pas hors ligne, fonction `library.personalRating`, épisode), son identité (TMDB lu sur la fiche de la SÉRIE, saison, épisode), la note cherchée par filtre dans `MyRatings`, « même étoile = retirer », écriture optimiste et retour arrière, code « S03E07 » refait à la main. Aucun essai. | non (`format_episode_code` existe : la ligne `:92` est un DOUBLON de `C/playback/tracking/episode_code.rs:28`) | `library/personal` : une intention « note de l'épisode vu » (identité + note courante + bascule). | moyen |
| 20 | `P/stage/trick_sheets.rs:55`, `:60`, `:97` ; `P/stage/trickplay.rs:55` | Vignettes : nombre de planches (`thumbnail_count / cases`), instant de la première case de chacune, planche de l'instant visé — recalculés ici ; une demande par SECONDE visée. | La case et son adresse oui (`TrickplayFrame`) ; la liste des planches, non. | `playback/trickplay` : une intention « planches du titre ». | petit |
| 21 | `P/stage/waiting.rs:70-76` | Titre et ligne d'épisode de l'écran d'attente. Testé. | DOUBLON de `C/playback/watch/media.rs:127` (`playback_titles`) ; même règle, mais le bureau part d'une carte (code déjà formé) et le moteur d'un titre Jellyfin. | `playback/watch` : exposer la fonction sur une carte. | petit |
| 22 | `P/chrome/quality.rs:8`, `:11-13`, `:39-47` | Les onze paliers de vitesse ; « 1.25x » ; « 3.5 Mbps ». Testés. | Vitesses : non. Débit : DOUBLON de `C/playback/quality/media_quality.rs:102` (même arrondi ; le moteur rend en plus une chaîne vide pour 0). | `playback/quality` (vitesses) ; appeler `format_bitrate_mbps`. | petit |
| 23 | `P/stage/quality_notice.rs:45-56` ; `P/session/auto_quality.rs:128` | « Qualité réduite » : soumise une fois par baisse et seulement une fois la lecture démarrée ; la liste des avis déjà dits vit dans la vue (perdue à la fermeture de l'app) ; « Ne plus afficher » du compte jamais lu (`dismissed: Some(false)` en dur). | La décision oui (`QualityDropNotice`) ; la mémoire des avis et le rappel du compte, non. | `playback/quality` + préférences du compte (`hints`). | petit |
| 24 | `P/stage/overlay.rs:51-57` | Ce que l'app fait des effets du moteur : fin de lecture → la fiche du titre remplace le lecteur ; épisode suivant → route `/watch/<id>`. **A ?** — navigation de bureau, mais « la fin mène à la fiche » est un comportement que chaque plateforme refera. | non | `playback/overlay` : l'effet porte sa destination. | petit |
| 25 | `D/versions.rs:26-31` ; `D/mod.rs:56` | Version choisie sur la fiche : un choix qui n'existe plus retombe sur `default_version` ; il n'est gardé qu'en mémoire de la page. Fraîcheur de la fiche : 30 s. **A ?** — la liste, son ordre et le défaut viennent du moteur ; restent ces deux petites règles. | Liste et défaut oui (`mediaVersions`, parité `quality.mediaVersions`). | `library/fiche`. | petit |
| B1 | `P/stage/input.rs:24-36`, `:72-80` | **A-bureau.** Table des touches (Espace, ← −10 s, → +30 s, F, N, P, I, Échap) : pure, testée. L'ordre d'Échap (menu, puis plein écran, puis sortir) est dans `on_key`, non pur, non testé. | non | reste au bureau | — |
| B2 | `P/stage/actions.rs:181-229` | **A-bureau.** Glisser de la barre : pause le temps du geste, sauts rapides, saut exact à la levée, reprise si la lecture jouait. Dans la vue, non pur, non testé. | non | reste au bureau (à extraire) | — |
| B3 | `P/stage/actions.rs:126-147` ; `P/stage/sound.rs:26-35`, `:67-79` | **A-bureau.** Monter le volume rétablit le son ; volume et sourdine écrits à l'action. Lecture et écriture des clés pures et testées ; la règle « monter rétablit » ne l'est pas. | non | reste au bureau | — |
| B4 | `P/session/opening.rs:59-74` | **A-bureau.** Débit du flux pour la réserve de mpv : source en direct, min(palier, source) sinon. Pur, NON testé. | non | reste au bureau | — |
| B5 | `P/stage/fullscreen_scope.rs:46-76` | **A-bureau.** Le lecteur ne rend que le plein écran qu'il a pris. Pur, testé (5 essais). | non | reste au bureau | — |
| B6 | `P/stage/system_media.rs:33-45` | **A-bureau.** Touches média du système → gestes ; `Seek` ignoré ; Stop = sortir. Non testé. | non | reste au bureau | — |
| B7 | `P/stage/trick_sheets.rs:31` ; `P/stage/trickplay.rs:29-35` | **A-bureau.** Budget de 48 Mio de planches décodées ; mi-taille à l'échelle ≥ 1,5 (toujours sur macOS). `decode_factor` testé, le budget non. | non | reste au bureau | — |
| B8 | `P/stage/mod.rs:169-186` | **A-bureau.** Même titre déjà ouvert → il revient du PiP ; lecture lancée pendant un PiP → elle s'y joue. Non testé. | non | reste au bureau | — |

Total : **25 A** (1 gros, 6 moyens, 18 petits ; dont 4 marqués « A ? ») et **8 A-bureau**.

## 3. Appels hors de la porte

| fichier:ligne | ce qu'il fait | classe |
|---------------|---------------|--------|
| `P/stage/problem/probes.rs:75-84` | `reqwest::Client` (délai 5 s, agent « Tentacle TV - Desktop »), `GET` avec `Range: bytes=0-0` sur l'adresse du flux puis du fichier source — adresses porteuses du jeton. SEUL appel réseau de la zone hors de la porte. | A (n° 14) |
| `P/stage/problem/probes.rs:134-138` | `tokio::task::JoinHandle` lancé sur l'environnement du moteur (`kit::runtime::handle()`). | C (le geste) |
| `P/stage/problem/mod.rs:135`, `:162`, `:192`, `:221`, `:236` | `plan_playback_diagnosis`, `finish_playback_diagnosis`, `describe_problem`, `lower_quality_tier`, `next_version_id` appelés en direct. | A (n° 16) |
| `P/stage/outage.rs:103`, `:114`, `:122`, `:145`, `:161`, `:178`, `:189`, `:210` | `receive_jellyfin_health`, `OutageGate::{recovered,report,stalled,stream_checked,wake}`, `outage_view`, `mpv_stream_lost` en direct ; l'état `OutageGate` vit dans la vue. | A (n° 13) |
| `P/stage/outage_notice.rs:45` | `outage_notice_of` en direct. | A (n° 13) |
| `P/session/local.rs:103`, `:166` | `format_episode_code`, `local_playback_state` en direct. | A (n° 3, n° 4) |
| `P/session/still_watching.rs:63`, `:170`, `:178`, `:187`, `:192` | `still_watching_reentry`, `_activity`, `_move_counts`, `_continue`, `_pause_now` en direct ; la séance vit dans la vue. | A (n° 12) |
| `P/chrome/flash.rs:43`, `:55`, `:103` | `flash::arm`, `decide_flash`, `skip_accumulate` en direct ; l'état de la règle vit dans la vue. | A ? petit — règle au moteur, état dans l'habillage |
| `P/stage/problem_screen.rs:13-14` | `js_number_string`, `detail_text`, `problem_copy_text` (mise en forme du message). | B |
| `P/stage/problem/probes.rs:14-19`, `P/stage/problem/report.rs:9-11`, `P/stage/problem/actions.rs:7`, `P/stage/outage.rs:14-20` | Types du moteur seulement. | — |

Aucune socket, aucun fichier de données lu ou écrit par la zone. La panne s'écoute par la porte (`engine::on_event`,
`P/stage/outage.rs:73`) et la veille se lance par la porte (`LiveStart`, `:83`).

## 4. Clés de stockage

| fichier:ligne | clé | format | TypeScript |
|---------------|-----|--------|------------|
| `P/stage/sound.rs:14` | `tentacle_player_volume` | texte d'un entier 0 à 100 (`"35"`) ; un réel se lit aussi ; hors bornes ou illisible → rien | MÊME clé, MÊME format : `apps/web/src/hooks/useMpvCommands.ts:102` (`String(Math.round(v))`), lue `apps/web/src/hooks/usePlayerVolume.ts:25`. Web et bureau seulement : ni le mobile ni la TV ne la connaissent. |
| `P/stage/sound.rs:15` | `tentacle_player_muted` | `"1"` ou `"0"` ; seul `"1"` vaut sourdine | MÊME clé, MÊME format : `apps/web/src/hooks/useMpvCommands.ts:117`, `apps/web/src/hooks/usePlayerVolume.ts:38`. |

Écrites par `kit::device` (stockage de l'appareil), pas par `core/`. La zone n'a AUCUNE autre clé : ni vitesse, ni
palier de qualité, ni langues (les pistes par défaut viennent du moteur : `default_audio_index`,
`default_subtitle_index`), ni version choisie. Côté TypeScript, `rg` ne trouve pas non plus de clé `tentacle_*` de
vitesse ou de palier de qualité : la vitesse repart à 1× et la qualité à « Auto » à chaque titre des deux côtés.
Les clés du PiP, du décodeur et du HDR (`P/pip/`, `P/hardware_decoding.rs`, `P/hdr/`) sont hors de ma zone.

## 5. B et C

**B — présentation, reste**
- `P/chrome/` (24 fichiers) : présentation. Jetons, encre, voiles, capsules, barre, vignette, menus, témoins,
  écrans de chargement et d'échec, affiche de fin. Y compris les durées d'affichage (`FLASH` 700 ms, `SKIP_BADGE`
  1,5 s, `HIDE_AFTER` 3 s) et `Presence` (fondus). Deux exceptions rangées en A : `quality.rs` (n° 22) et
  l'état de la règle des témoins dans `flash.rs` (§ 3).
- `P/stage/render.rs`, `layers.rs`, `capsules.rs`, `panels.rs`, `problem_screen.rs`, `still.rs`, `episodes.rs`,
  `cursor.rs` : présentation et câblage des clics vers la séance.
- `P/stage/actions.rs:18-65` (masquage des commandes 3 s après le dernier geste, en lecture seulement) : présentation ;
  le moteur en est seulement informé (`controls_visible`).
- `P/stage/outage_notice.rs`, `P/stage/quality_notice.rs` (hors les lignes du n° 23) : cartes d'avis, compte à rebours
  suspendu au survol — la durée vient du moteur (`duration_ms`).
- `P/stage/waiting.rs` (hors n° 21) : écran d'attente nourri par la carte cliquée.
- `K/up_next.rs` : la carte « À suivre », présentation.
- `D/` : la fiche — présentation pour ce qui touche la lecture (« Lire » / « Reprendre », minutes restantes et
  anneau lus sur `view.resume` du moteur ; pastilles de version).

**C — adaptateur, reste**
- `P/contract/` : le contrat écran ↔ lecteur (types seulement, aucune règle).
- `P/session/engine.rs`, `auto_quality.rs`, `native_tracks.rs` (hors n° 9 et n° 11), `group_start.rs` : appels
  `ask(Intent)` et conversions de types.
- `P/session/pending.rs`, `K/farewell.rs`, `K/mod.rs` : le compte des rapports encore à remettre et le registre de
  sortie de l'app (l'attente elle-même est dans la coquille, hors zone).
- `P/session/opening.rs:25-54` : traduction de l'ouverture du moteur en demande pour mpv.
- `P/stage/hdr_steps.rs`, `target.rs` : relais vers le HDR, lecture de l'adresse.

## 6. Rust ≠ TypeScript

Écarts établis (les deux lignes citées) — ce sont des écarts entre le BUREAU et le TypeScript ; je n'ai trouvé aucun
écart entre une règle de `core/` et sa source TypeScript sur ce que j'ai comparé.

1. **Seuil « vu » d'un titre gardé.** `P/session/local.rs:166` passe `None` (donc 90 %,
   `C/offline/rules/local_playback/progress.rs:24`) ; le TypeScript passe le seuil du serveur :
   `apps/web/src/hooks/useLocalPlaybackReporting.ts:84` et `apps/mobile/src/hooks/offline/useLocalPlaybackReporter.ts:44`
   (`thresholdRef.current`). Ce que l'utilisateur verrait : sur un serveur dont l'administrateur a changé
   `MaxResumePct`, un titre gardé passe « vu » (et s'efface, s'il est réglé sur « effacer après visionnage ») à
   90 % sur le bureau GPUI, au seuil du serveur ailleurs.
2. **Réglages des passages.** `P/session/overlay.rs:159` donne des réglages vides ; le TypeScript donne ceux du
   compte : `packages/api-client/src/playback/usePlaybackOverlay.ts:44` (`usePlaybackSettings`). Ce que l'utilisateur
   verrait : un compte réglé sur « passer l'intro automatiquement » ou « pas d'épisode suivant automatique » garde
   le comportement par défaut dans le lecteur du bureau GPUI. Lu dans le code, pas éprouvé.
3. **Délai du moteur hors ligne.** `P/session/local.rs:30` : 1,5 s puis lecture en streaming ; le TypeScript attend la
   réponse sans délai (`apps/web/src/hooks/useLocalSource.ts`, `waitingLocal`). Visible seulement si le moteur hors
   ligne tarde : le bureau GPUI lit alors par le réseau un titre pourtant gardé.

Valeurs comparées et IDENTIQUES : vitesses (`P/chrome/quality.rs:8` = `packages/shared/src/utils/playbackRates.ts:14`) ;
codes mpv (`P/stage/problem/report.rs:18`, `:21-29` = `apps/web/src/hooks/playbackFailure.ts:65`, `:41-46`) ; délai
d'une sonde 5 s (`C/playback/problems/probes.rs:11` = `packages/shared/src/problems/diagnose.ts:48`) ; sauts −10 / +30 s
(`P/stage/input.rs:27-28` = `apps/web/src/hooks/useDesktopPlayerShortcuts.ts:43-44`) ; masquage 3 s
(`P/chrome/tokens.rs:57` = `apps/web/src/hooks/useControlsAutoHide.ts:40`) ; période locale 10 s
(`P/session/local.rs:33` = `apps/web/src/hooks/useLocalPlaybackReporting.ts:28`).

Non comparé, faute de temps : la période du battement de suivi (`C/playback/tracking/session_bodies.rs:17`, 10 s) face
au TypeScript ; les règles des passages, de l'épisode suivant et de « Toujours là ? » elles-mêmes (elles ont des cas
de parité : `segments.*`, `stillWatching.*`).

**Règles de la zone que `core/` porte sans cas de parité à leur nom** (`ls W/core/parity/playback` + `rg` des noms
dans `W/core/parity` : rien trouvé) : les témoins de lecture (`decide_flash`, `skip_accumulate`), `mpv_stream_lost`,
`playback_titles`, les bascules de pistes natives (`NativeAudioSwitch`, `NativeSubtitleSwitch`, `NativeOpenTracks`),
les cadences de présence (`still_watching_reentry`, `still_watching_move_counts`), `local_playback_state` (cherché
dans tout `W/core/parity`, sous ce nom et sous `localPlaybackState`). Un cas peut exister sous un autre nom : je n'ai
cherché que ceux-là.

**Règles du moteur que le bureau n'emploie pas** : `decide_startup_wait` (`C/playback/recovery/startup_wait.rs:82` :
indice après 6 s d'ouverture d'un transcodage, échec après 2 min sans progrès), `decide_recovery`, `start_gate` —
`rg` ne les trouve dans aucune crate du bureau. Côté TypeScript elles ne servent qu'à la TV
(`packages/tv-core/src/player/startupWait.ts`). Conséquence à vérifier à l'exécution : un transcodage qui ne démarre
jamais laisserait l'écran d'attente du bureau sans indice ni échec (je n'ai pas lu `P/video/`, qui peut avoir son
propre garde).

## 7. Ce qui ne passe par aucune règle testée

Décisions de la zone sans le moindre essai (aucun `#[test]` dans le fichier, ou aucun sur la décision) :
- `P/session/watch.rs` : toute la machine d'ouverture et de renégociation, la priorité salle › reprise, Auto contre manuel.
- `P/session/tracks.rs` : l'attente de 10 s, « retirer une image incrustée renégocie ».
- `P/session/overlay.rs` : les faits donnés à la coquille (dont les champs vides des n° 1 et 2), les bornes du battement
  (100 ms à 5 s, `:30`).
- `P/session/still_watching.rs` : « en lecture », le pointeur en phase `Watching`, la génération.
- `P/session/opening.rs` : `stream_bitrate`.
- `P/session/engine.rs` : `tracking_props`.
- `P/stage/outage.rs`, `outage_notice.rs` : tout le fil du portillon (les règles du moteur, elles, sont testées).
- `P/stage/problem/` (4 fichiers) : front d'un échec, scène, sondes, codes mpv, statuts, gestes, reprise après échec.
- `P/stage/end_rating.rs` : identité, recherche de la note, bascule, retour arrière.
- `P/stage/trick_sheets.rs` : nombre et choix des planches, budget.
- `P/stage/quality_notice.rs` : « une fois par baisse ».
- `P/stage/actions.rs` : glisser de la barre, « monter le volume rétablit le son » (seul `skip_target` est testé).
- `P/stage/input.rs` : l'ordre d'Échap (la table des touches, elle, est testée).
- `P/stage/system_media.rs`, `P/stage/overlay.rs` (effets du moteur), `P/stage/mod.rs` (même titre, PiP).
- `D/versions.rs` : le repli d'un choix de version périmé.

Testé dans la zone : `reports.rs` (3), `local.rs` (2), `pending.rs` (1), `actions.rs` (2), `input.rs` (2), `sound.rs` (2),
`waiting.rs` (1), `trickplay.rs` (1), `fullscreen_scope.rs` (5), et l'habillage (`flash` 4, `presence` 3, `quality` 2,
`season_strip` 3, `scrim` 2, `row` 2, `volume`, `settle`, `overlay`, `still_watching` 1 chacun).
