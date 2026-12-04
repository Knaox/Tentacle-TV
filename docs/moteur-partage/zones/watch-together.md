# Zone « Watch Together » — le bureau GPUI utilise-t-il le moteur ?

Audit en lecture seule du 04/12/2026, worktree `v4k-coeur-0eea55` (W). Chemins depuis W.
Abréviations : `SOC` = `apps/desktop/crates/tentacle-gpui-social/src/wt`, `PORT` =
`apps/desktop/crates/tentacle-gpui-player/src/stage/wt_port`, `CORE` =
`core/crates/tentacle-core/src/watch_together`.

**Verdict d'ensemble.** La synchronisation elle-même est AU MOTEUR : dérive, reprise planifiée, barrière,
« tous prêts », blocage des sauts de passage, arrivée en cours, adhésion par appareil, débit du chat, suites,
non-lus, rafales, « en train d'écrire », affinité — rien de tout cela n'est décidé dans une crate GPUI
(`session/overlay.rs:152-154` passe `group_session / group_skip / group_skip_held` à `None` et c'est
`CORE/playback_link/facts.rs:120-135` qui les remplit). Le port du lecteur est bien le pendant de
`WtPlayerPort`, avec trois règles restées dans le bureau (cadence, écho, saut « explicite »). Ce qui reste
dans les vues, ce sont les règles que le WEB avait lui aussi dans ses composants (`apps/web/src/watchTogether/*.tsx`,
jamais dans `shared`) : quand offrir, quand ouvrir la boîte, quelle pilule, quel bouton sur la fiche.
Une TV ou un mobile branchés sur `core/` devront toutes les réécrire.

## 1. Couverture

**Lus en entier (bureau)** : `SOC/mod.rs`, `room.rs`, `room_view.rs`, `invite_view.rs`, `inbox.rs`, `notices.rs`,
`playback_overlay.rs`, `detail_action.rs`, `panel.rs`, `lobby.rs`, `rows.rs` ; `SOC/chat/` : `mod.rs`,
`floating.rs`, `placement.rs`, `thread.rs`, `composer.rs`, `gif_tab.rs`, `picker.rs`, `words.rs`, `admin_note.rs` ;
`SOC/affinity/` : `mod.rs`, `modal.rs`, `deck.rs`, `entry.rs`, `motion.rs`, `pill.rs`, `details.rs`, `said.rs` ;
`PORT/mod.rs`, `gestures.rs`, `signals.rs`, `bench.rs` ; `tentacle-gpui-player/src/session/group_start.rs` ;
`tentacle-gpui-detail/src/media/together.rs`.

**Lus par extraits** : `tentacle-gpui-player/src/session/watch.rs` (60-140), `session/overlay.rs` (120-175),
`stage/actions.rs` (60-100), `stage/overlay.rs` (50-80) ; `SOC/chat/skin.rs` et `emoji_data.rs` (têtes : couleurs, données).

**Parcourus par `rg` seulement** : `SOC/affinity/card.rs`, `chrome.rs`, `kinds.rs`, `match_view.rs` (recherche des
`ask(`, constantes, filtres, durées) ; `tentacle-gpui-kit/src/bar.rs` (l'énumération seule, ligne 29),
`tentacle-gpui-shell/src/nav_menu.rs:188-199`, `shell/src/bench/ops.rs:134`, `tentacle-client/src/types/watch_together.rs`
(réexports de types), `tentacle-gpui-social/src/stats/mod.rs:234` et `tentacle-gpui-admin/src/tickets/compose.rs:76`
(une clé i18n empruntée, rien d'autre), `stage/mod.rs`.

**Moteur** — lus en entier : `constants.rs`, `drift.rs`, `ready_gate.rs`, `room_notices.rs`, `reaction_bursts.rs`,
`features.rs`, `route.rs`, `chat/gifs.rs`, `server/view.rs`, `drive/door.rs` ; par extraits : `chat_rate.rs` (1-90),
`schedule.rs` (1-150), `transport.rs`, `drive/snapshot.rs`, `ui_model.rs` (1-110), `server/door.rs`, `server/actions.rs`
(150-229), `engine/shared.rs`, `chat/runtime.rs`. **Non lus** : `engine/` (boucle, intentions, application distante —
seulement leurs constantes et l'usage de `echo` / `explicit`), `syncplay/`, `direct/`, `lobby/`, `affinity/` du moteur,
`clock_sync.rs`, `seek_token.rs`, `session_rules.rs`, `room_state.rs` (hors lignes citées), `sim/`.

**TypeScript** — lus en entier : `shared/watchTogether/readyGate.ts`, `roomNotices.ts`, `groupSchedule.ts`,
`ui/reactionBursts.ts`, `ui/inboxRule.ts`, `ui/inboxShown.ts`, `shared/player/driftController.ts`,
`shared/types/watchTogetherChat.ts`, `api-client/.../useInboxAutoOpen.ts`, `useGifSearch.ts`, `playerPort.ts`,
`apps/web/.../useWtDetailAction.ts` ; par extraits : `types/watchTogether.ts` (constantes), `useDesktopTransport.ts`,
`GroupPlaybackPill.tsx`, `ElsewhereNotice.tsx`, `WatchTogetherButton.tsx`, `useChatPanelSize.ts`, `useWtChat.ts`.
**Non lus** : les deux carnets `docs/WATCH-TOGETHER-*.md`, `api-client/watchTogether/engine/*` (constantes seulement),
`roomState.ts`, `sessionRules.ts`, le mobile.

## 2. Constats A / A-bureau

### A — à déplacer dans `core/`

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée dans core/ | coût |
|----|---------------|---------------|-------------------|------------------------|------|
| 1 | `PORT/mod.rs:28-29` (appliqué `:117-123`, `:244`) | La CADENCE du port : lecteur regardé toutes les 50 ms, instantané de routine toutes les 500 ms, seulement tant qu'il joue (« un toutes les 30 s triplait l'écart »). | non — le moteur n'a que la borne d'extrapolation, 5 000 ms (`CORE/drive/snapshot.rs:19`) | `drive/snapshot.rs` : constantes exportées, ou `SeatView` qui dit quand il veut le prochain instantané | petit |
| 2 | `PORT/mod.rs:31` + `PORT/gestures.rs:81-85` | L'ÉCHO d'un ordre : un changement de pause conforme au dernier ordre du moteur et vu moins de 1 500 ms après part avec `echo: true` (pas un geste). | partiel — le moteur a SA fenêtre, 400 ms (`CORE/engine/shared.rs:17`, lue `engine/intents.rs:90`) ; les deux se cumulent, valeurs différentes | `drive/seat.rs` (`play_state`) : le siège sait ce qu'il a ordonné et quand | petit |
| 3 | `PORT/gestures.rs:98` (drapeau posé `PORT/mod.rs:220`) | Un saut atterri est « explicite » (donc un `wt:seek` de salle) sauf si UN `SeekTo` du moteur est en vol — un seul booléen : deux ordres, ou un ordre puis un geste, se confondent ; tout autre atterrissage du lecteur part comme un geste. | non — le moteur reçoit `explicit` tout fait (`CORE/engine/intents.rs:115-127`) | `drive/seat.rs` (`seeked`) : comparer l'atterrissage à la cible du dernier `SeekTo` ordonné | petit |
| 4 | `PORT/mod.rs:144-148` | A ? — La position que le lecteur REVENDIQUE pour la salle (`claim_start_seconds`) : la reprise personnelle du titre, sinon 0 ; rien tant que la séance de lecture n'est pas chargée. Doute : c'est un fait du lecteur, mais le choix « reprise sinon 0 » est une règle. | non (consommé `CORE/engine/session.rs:75-84`) | `playback_link/` (le moteur a la séance de lecture du titre) | petit |
| 5 | `tentacle-gpui-player/src/session/watch.rs:84-91` + `session/group_start.rs:25` | A ? — La position d'OUVERTURE : celle de la salle si le moteur en dit une (finie, ramenée à ≥ 0), sinon la reprise, sinon 0 ; en pause si `join_paused`. Doute : le moteur dit les deux faits, la vue n'écrit que la chaîne de repli. | partiel — `PlaybackFacts.join_start_seconds / join_paused` (`CORE/playback_link/facts.rs:51`, `:55`, `:90`) | `playback_link/facts.rs` : une seule valeur « ouvrir à » déjà repliée | petit |
| 6 | `PORT/gestures.rs:118` | A ? — Un refus (suite, passage) n'est relayé au groupe que si ce lecteur joue le titre du groupe. Doute : non vérifié si `seat::auto_next_dismiss` le filtre aussi. | non vérifié | `drive/seat.rs` | petit |
| 7 | `SOC/mod.rs:126-140` | Où Watch Together EXISTE : session ouverte ET fonction `watchTogether.session` ET pas un profil INVITÉ de la Famille ; le bouton de la barre en plus si `may_join`. | non — aucun `guest` dans `CORE` ; `may_join` ne lit que l'accès SyncPlay (`CORE/server/view.rs:87`). Le web l'écrit aussi dans une vue (`apps/web/src/watchTogether/WatchTogetherButton.tsx:27`) | `server/view.rs` : `may_join` faux pour un invité (ou un champ `offered`) | petit |
| 8 | `SOC/mod.rs:177-198` | Le CYCLE DE VIE de la séance : la vue envoie `SessionOpen` une fois quand la règle n° 7 devient vraie ; quand elle redevient fausse, elle oublie sa vue SANS envoyer `SessionClose`. | non — `CORE/server/door.rs` attend l'intention | `server/runtime.rs` : ouvrir et fermer sur l'évènement de session du moteur | moyen |
| 9 | `SOC/mod.rs:225-231` | SUIVRE le titre lancé : naviguer si `first_launch` OU si l'on est déjà sur un lecteur (`/watch/`), jamais vers la page où l'on est. | partiel — `first_launch` (`CORE/room_state.rs:229`, affinité `server/runtime.rs:204`) ; le « ou déjà en lecture » est dans la vue (TS : `packages/api-client/src/watchTogether/session/wtMessages.ts:75`) | `room_state.rs` (`WtFollow`) : un seul booléen décidé par le moteur, qui connaît déjà `Watching` | petit |
| 10 | `SOC/mod.rs:89-90` ET `SOC/notices.rs:86-87` | « Lecture de groupe en cours » : un membre `in_playback` OU une attente en cours, salle avec un titre, hors de la page de lecture — écrit DEUX fois, avec deux tests de route différents. | non (TS : dans une vue, `apps/web/src/watchTogether/GroupPlaybackPill.tsx:26-29`) | `ui_model.rs` → un champ de `SessionView` | petit |
| 11 | `SOC/notices.rs:46` + `SOC/mod.rs:39` | L'avis « ailleurs » masqué pour CE groupe, pour le lancement seulement. | non (TS : `useState` de `ElsewhereNotice.tsx:29`, même portée) | `server/state.rs` + une intention | petit |
| 12 | `SOC/inbox.rs:27-39` | La BOÎTE qui s'ouvre seule : `may_join`, une invitation pas encore montrée, route `/` exactement, aucune modale, panneau fermé ; mémoire du LANCEMENT (`BTreeSet`, `inbox.rs:58`). | non — et le TypeScript a la règle partagée (`packages/shared/src/watchTogether/ui/inboxRule.ts:18-27`) et sa clé d'appareil (`inboxShown.ts:13-16`) : ÉCART, voir § 6 | nouveau `watch_together/inbox.rs` (règle pure + clé `tentacle_wt_invites_shown`) | moyen |
| 13 | `tentacle-gpui-detail/src/media/together.rs:61-70` (+ `:44`) | Le bouton de la FICHE : rien pour un `BoxSet`, sans `may_create`, ni pour un membre non hôte ; libellé « Inviter » / « Rejoindre ici » / « Regarder ensemble » ; pas de séance demandée hors ligne ni sans `watchTogether.session`. | non (TS : dans une vue, `apps/web/src/watchTogether/useWtDetailAction.ts:27-30`) | `ui_model.rs` : `detail_action(view, item_kind)` | petit |
| 14 | `SOC/detail_action.rs:27-44` | Le GESTE de la fiche : en groupe → « Inviter » ; un groupe du compte ailleurs → `SessionJoinHere` ; sinon créer avec ce titre, nommé `self_name`. | non (TS : `useWtDetailAction.ts:32-46`) | `server/actions.rs` : une intention `DetailAction { item_id }` | petit |
| 15 | `SOC/panel.rs:128-152` | L'état vide du panneau : `watchTogether.syncplay` → le bouton du SALON à la place de « Créer » ; sinon « Créer » seulement si `may_create` ; l'indice selon `may_create`. | non (la clé : `CORE/features.rs:11`) | `SessionView` : l'action de l'état vide | petit |
| 16 | `SOC/room.rs:171-183` | Le texte de « Inviter » choisi d'après `transport == Syncplay` (lecture du mode de session dans la vue). | non | `SessionView` : un `WtLabel` | petit |
| 17 | `SOC/lobby.rs:200-203` contre `SOC/panel.rs:158` et `SOC/detail_action.rs:41` | Le NOM par défaut d'un groupe créé : la phrase traduite `direct.defaultGroupName` depuis le salon, le nom du compte BRUT depuis le panneau et la fiche — deux noms pour le même geste en direct. | non — `CORE/server/view.rs:33` ne donne que `self_name` | `direct/session.rs` (`create`) : le moteur compose le nom | petit |
| 18 | `SOC/room.rs:96-102` | La recherche d'invités : chaque frappe redemande `InviteCandidates`, sans anti-rebond — et le moteur relit `/api/watch-together/users` à chaque appel (`CORE/server/actions.rs:198`, `server/rest.rs:105-106`). | non (voir § 6 : le TS garde la liste 15 s et filtre en mémoire) | `server/actions.rs` : liste gardée, filtre en mémoire | petit |
| 19 | `SOC/chat/gif_tab.rs:20` (+ `:53-72`) | L'anti-rebond de la recherche de GIF : 350 ms après la dernière frappe, réponses dépassées ignorées par numéro de série. | non — `CORE/chat/gifs.rs:60` exécute sans délai ni cache (TS partagé : `packages/api-client/src/watchTogether/chat/useGifSearch.ts:40`, et 5 min de cache `:55`) | `chat/gifs.rs` | petit |
| 20 | `SOC/chat/gif_tab.rs:61` | La requête de GIF coupée à 100 caractères. | non (web : `apps/web/src/watchTogether/chat/picker/GifTab.tsx:71`) | `chat/gifs.rs` (`path_of`) | petit |
| 21 | `SOC/chat/composer.rs:59-60` | La limite 500 et le seuil 40 du compteur, EN DUR. | DOUBLON de `CORE/constants.rs:70` (500, même valeur) ; le 40 n'existe que dans les vues (`apps/web/.../ChatComposer.tsx:11`) | `chat/view.rs` : `remaining` dans `ChatView` | petit |
| 22 | `SOC/chat/mod.rs:41` (+ `:162-177`) | A ? — « Doucement » tenu 1,8 s après un envoi refusé par le débit. Doute : durée d'un indice (présentation), mais c'est une minuterie d'état et le web a la même en dur (`ChatPanel.tsx:13`). | non | `chat/state.rs` : le refus daté dans `ChatView` | petit |
| 23 | `SOC/chat/floating.rs:84` | Un message de l'administration reconnu par `from == "admin"` dans la vue. | DOUBLON de `CORE/model.rs:146` (`WT_CHAT_ADMIN_ID`) ; les lignes du fil ont déjà `is_admin` | `chat/view.rs` : `is_admin` sur les aperçus | petit |
| 24 | `SOC/affinity/details.rs:50-64` (+ `:27-45`) | Les détails des cartes : demandés pour les DEUX premières, une fois par carte et par langue, gardés dans la vue ; fusion de `title`, `runtimeMinutes`, `seasons` (> 0). | non pour la politique (l'intention `RefineDetails` existe) | `affinity/view.rs` : des cartes servies déjà habillées | moyen |
| 25 | `SOC/affinity/kinds.rs:14` | L'ordre des types (films, séries, animés) en dur. | DOUBLON de `CORE/affinity/model.rs:20` (`ALL`, même ordre) | lire `ALL` par la vue du moteur | petit |

Total : **25 A** — 22 petits, 3 moyens (n° 8, 12, 24), 0 gros. Six portent « A ? » (4, 5, 6, 22 et, plus faiblement, 18, 25).

### A-bureau

| fichier:ligne | la règle | pure / testée ? |
|---------------|----------|-----------------|
| `SOC/chat/placement.rs:15-20`, `:57-64` | Bornes du panneau de chat 300-560 × 380-760, jamais plus que la fenêtre moins 40 / 120. | `clamp_size` est pure, NON testée |
| `SOC/chat/placement.rs:20`, `:88` | Seuil de glisser : 3 points ; un clic après un vrai glisser n'ouvre pas le panneau (`chat/floating.rs:63-67`). | dans `impl Chat`, ni pure ni testée |
| `SOC/chat/placement.rs:101-111` | Rappel dans la fenêtre au lâcher (marge 8, 56 visibles). | ni pure ni testée |
| `SOC/affinity/modal.rs:54-73` | Clavier de l'affinité : ← / → jugent, Z / ⌫ / ⌘Z annulent, jamais touche tenue ni Alt, seulement sur la pile. | dans la vue, non testée |
| `SOC/affinity/modal.rs:75-97`, `affinity/motion.rs:156-165` | Glisser de la carte : vitesse calculée dans la vue, horizontale seule ; le VERDICT vient du moteur (`SwipeVerdict::from_drag`). | non testée (les essais de `motion.rs:197-217` ne couvrent que le ressort) |
| `SOC/affinity/mod.rs:76-85`, `modal.rs:217-220` | Échap, et le voile sans pile montée, QUITTENT l'affinité. | non testée |

## 3. Appels hors de la porte

| fichier:ligne | ce qu'il fait | classe |
|---------------|---------------|--------|
| `PORT/signals.rs:8-9` | Emploie directement `tentacle_core::watch_together::transport::{WtTransport, WtTransportSignal, WtPlayerFacts}` : la règle « je charge / prêt / je recharge » tourne DANS le processus du lecteur, sous son horloge. La règle est bien au moteur ; l'accès ne passe pas par `tentacle-client`. | C (accès direct à signaler ; à réexporter par `tentacle-client`) |
| `PORT/gestures.rs:124` | `tentacle_core::playback::problems::wire_name(segment_type)` : une FONCTION du moteur appelée en direct pour nommer un passage. | A petit (la porte devrait accepter le type, pas son nom de fil) |
| `PORT/bench.rs:20-23` | Lit puis supprime un fichier (`TENTACLE_WT_BENCH_KNOB`), banc seulement, liste fermée de commandes. | C |

Aucun `reqwest`, aucune socket, aucun fichier de données dans `SOC`, `together.rs` ni `group_start.rs` : tout passe par
`client.ask(WatchTogetherIntent::…)` et les évènements `Event::WatchTogether`.

## 4. Clés de stockage

**Aucune clé n'est lue ni écrite par la zone** (`rg 'tentacle_[a-z_]+'` sur `SOC` et `PORT` : rien). Ce sont des manques,
face au TypeScript :

| clé du TypeScript | format | où | état du bureau GPUI |
|-------------------|--------|-----|---------------------|
| `tentacle_wt_invites_shown` | tableau JSON d'identifiants, les 50 derniers | `packages/shared/src/watchTogether/ui/inboxShown.ts:13-16` ; préchargée par le mobile (`apps/mobile/src/storage/RNStorageAdapter.ts:71`) | absente : mémoire du lancement (`SOC/inbox.rs:5-6`, `:58`) — l'écart est écrit dans l'en-tête du fichier |
| `wt_chat_panel_size` | `{"w":…,"h":…}` | `apps/web/src/watchTogether/chat/useChatPanelSize.ts:16` (web et ancien bureau) | absente : taille par défaut à chaque lancement (`SOC/chat/placement.rs:6-7`) |

La place et l'état ouvert du chat, le groupe « ailleurs » masqué : en mémoire des deux côtés.

## 5. B et C — une ligne par module

- `SOC/panel.rs`, `rows.rs`, `room_view.rs`, `invite_view.rs`, `lobby.rs`, `inbox.rs` (hors règle n° 12), `notices.rs` (hors n° 10-11), `playback_overlay.rs` : présentation de `WtSessionView` (B). `invite_view.rs:147-148` regroupe « en ligne / hors ligne » une liste que le moteur a déjà triée ainsi (`CORE/server/actions.rs:218-220`) : doublon bénin.
- `SOC/room.rs` : modale et glissement des deux vues (B), hors n° 16 et 18. `room_view.rs:236-239` « Lancer » = navigation vers `/watch/{id}`, comme le web (`apps/web/src/watchTogether/room/RoomView.tsx:58`) : B.
- `SOC/chat/thread.rs`, `floating.rs`, `composer.rs`, `picker.rs`, `admin_note.rs`, `skin.rs`, `words.rs` : présentation de `ChatView` (B) ; `emoji_data.rs` : données recopiées de `shared/watchTogether/emojiData.ts`.
- `SOC/chat/gif_tab.rs` : grille et anneau de 700 ms (B), hors n° 19-20.
- `SOC/affinity/` (`card`, `chrome`, `deck`, `entry`, `kinds`, `match_view`, `pill`, `said`, `motion`) : présentation de `WtAffinityView` et mouvements (B) ; `affinity/mod.rs:98-101` dit au moteur si l'on regarde (`Watching`) : adaptateur.
- `PORT/mod.rs`, `gestures.rs` : adaptateur du lecteur mpv (C) — instantané daté, exécution des ordres, précision `Coarse` déclarée (`mod.rs:110`), hors n° 1-4 et 6. `gestures.rs:133-153` (`RequestPlay` refusé → jouer ici) et `stage/actions.rs:82` sont le CONTRAT du port (`playerPort.ts:19-20`), pas une règle.
- `PORT/signals.rs` : habillage de la règle du moteur sous `Instant` (C), un essai.
- `session/group_start.rs` : passe-plat de `PlaybackFacts` (C).
- `tentacle-gpui-kit/src/bar.rs`, `shell/src/nav_menu.rs` : le bouton lit `bar::available` (B).

## 6. Rust ≠ TypeScript

**Égalité constatée, valeur par valeur** (les deux fichiers lus côte à côte) :
- `CORE/constants.rs` contre `packages/shared/src/types/watchTogether.ts` et `watchTogetherChat.ts` : les 48 constantes du moteur ont la même valeur (`TICKS_PER_SECOND` lue dans `packages/shared/src/constants.ts:7` ; dérive 3 s / ±0,05 / pas 0,005 ; zones 0,04-0,008 web, 0,045-0,025 mpv ; saut dur 1,5 s ; pause 0,04 s ; 15 000 ms ; horloge 5 × 200 ms, 5 000, 24, 180 000, 200 ; 1 500 / 300 / 0,04 / 0,1 / 25 000 / 150 / 3 000 / 2 000 / 2 000 ; tolérances 2 s et 12 s ; 500 / 50 / 16 / 512 ; frappe 2 000 / 4 000 / 6 000 ; rafale 1 200 ; 120 000 / 200 / 20).
- `drift.rs` = `driftController.ts` ; `ready_gate.rs` = `readyGate.ts` ; `room_notices.rs` = `roomNotices.ts` ; `chat_rate.rs` = `WT_CHAT_RATES` (10/2, 20/10, 6/1, 3/1) et `takeWtRateToken` ; `reaction_bursts.rs` = `reactionBursts.ts` (8 bulles, 3 voies, modulo 9973) ; `schedule.rs` = `groupSchedule.ts` (0,7 / 0,3, 0,5 s, 5 000 ms, 0,02).
- Hors `constants.rs` : fenêtre d'écho 400 ms, seuil de saut distant 1 s, barrière 100 / 1 500 ms, placement 150 / 10 000 / 2, `LOADING_PLAY_DELTA_S` 0,1, transport 400 / 1 200 ms, chat 2 600 / 4 200 / 5 000 ms, 4 aperçus, 40 réactions, suites 120 000 ms, affinité 30 / 10 / 4 / 30 000 / 4 000 — identiques.

**Écarts** :

1. **« Posé sur la cible » n'existe plus côté lecteur.** `CORE/drive/snapshot.rs:209` rend `None` (« pas de règle propre au lecteur »), donc `CORE/engine/shared.rs:165-169` retombe sur « pas de saut en vol, média chargé ». Le bureau TypeScript exigeait en plus la position à moins de 0,1 s de la cible et un `playback-restart` vu (ou 1,5 s) : `apps/web/src/hooks/useDesktopTransport.ts:141-149` (`:28`, `:23`) ; le mobile 0,15 s (`apps/mobile/src/watchTogether/player/mobileTransport.ts:32`, `:193`). Vu par l'utilisateur : après un saut de salle, le bureau GPUI peut se dire « prêt » à la barrière sans être exactement sur la cible — la reprise commune part d'un peu plus loin et c'est la boucle de dérive qui rattrape.
2. **Coupe d'un message à 500.** `CORE/chat/runtime.rs:190` coupe à 500 CARACTÈRES Unicode (`chars().take`), `packages/api-client/src/watchTogether/chat/useWtChat.ts:170` à 500 unités UTF-16 (`slice`). Le compteur du bureau compte de même en caractères (`SOC/chat/composer.rs:59`), le web en unités (`ChatComposer.tsx:32`). Vu : un long message plein d'emojis part plus long du bureau GPUI et son compteur dit « il reste de la place » là où le web dit zéro.
3. **L'historique du chat n'est pas redemandé.** Le TypeScript envoie `wt:syncRequest` s'il n'a pas reçu l'historique 600 ms après l'entrée dans le groupe (`useWtChat.ts:28`, `:164-165`, règle `chatHistoryRecovery.ts`, non lue) ; aucun pendant dans `CORE/chat/` (`rg -i 'history_wait'` : rien ; les deux `wt:syncRequest` du moteur, `CORE/server/runtime.rs:163` et `:196`, répondent à une reconnexion et à un état incohérent). Vu : un appareil dont l'historique s'est perdu ouvre un fil vide sur le bureau GPUI.
4. **La liste des invités.** TS : lue une fois, gardée 15 s, relue toutes les 30 s tant qu'elle est ouverte (`packages/api-client/src/hooks/useWatchTogetherApi.ts:165-166`), filtrée en mémoire. Moteur : `invite_candidates` relit le serveur à CHAQUE appel (`CORE/server/actions.rs:198`), et le bureau l'appelle à chaque frappe (`SOC/room.rs:96-102`) sans jamais la rafraîchir au repos. Vu : une requête par lettre tapée ; quelqu'un qui passe en ligne pendant que la liste est ouverte n'y bouge pas.
5. **La boîte des invitations** (vue contre TS, le moteur n'a rien) : `SOC/inbox.rs:36` exige la route `/` et « aucune modale » ; `inboxRule.ts:25` exige `startupQuiet` et `isHomePath`. Et rien n'est gardé sur l'appareil (§ 4). Vu : refermée sans réponse, l'invitation revient au lancement suivant du bureau GPUI, pas ailleurs.
6. **Le fil du chat reste-t-il en bas ?** `SOC/chat/thread.rs:44-47` descend au dernier message à CHAQUE ligne de plus ; le web seulement si l'on y était (48 px), sinon une pilule compte (`apps/web/src/watchTogether/chat/ChatMessages.tsx:12`, `:139-142`). Vu : sur le bureau GPUI, relire plus haut est interrompu par chaque message. (Défilement : classe B, mais comportement différent.)
7. **La pilule « Lecture de groupe en cours » sur un autre lecteur.** `SOC/notices.rs:115` la tait sur TOUTE page `/watch/` ; `GroupPlaybackPill.tsx:29` seulement sur la page du titre de la salle. Vu : en regardant un AUTRE titre, le web propose de rejoindre, le bureau GPUI non (si le web monte bien la pilule sur le lecteur — non vérifié).
8. **Photos dans le fil.** `SOC/chat/thread.rs:18-20` refait l'avatar d'après le NOM (`WtAvatarFace::of`) : initiale seule, alors que le panneau et la salle ont la photo (`CORE/server/view.rs:161-164`). Non comparé au web.

**Règles du moteur sans cas de parité** (`core/parity/watch_together/` a : `chat_rate`, `clock_sync`, `drift`, `elsewhere_label`, `engine_trace`, `presentation`, `reaction_bursts`, `ready_gate`, `room_effects`, `room_model`, `room_reducer`, `schedule`, `seek_token`, `session_rules`) :
- `transport.rs` — dit lui-même « aucune parité TypeScript » (lignes 18-19) : les délais sont recopiés d'un crochet React.
- `chat/thread.rs` (suites, emojis seuls, marque des non-lus) contre `apps/web/src/watchTogether/chat/chatThread.ts` ; `chat/state.rs` contre `api-client/.../chat/chatState.ts` : essais Rust seulement.
- `playback_link/` (saut de groupe, décompte, position d'arrivée) contre `useGroupPlaybackHandlers.ts` / `useGroupSkipCountdown.ts` : essais Rust seulement.
- `server/actions.rs` `invite_candidates` contre `shared/watchTogether/ui/inviteModel.ts` ; `affinity/deck.rs` contre `affinityDeckState.ts` ; `chat/gifs.rs` : essais Rust seulement.
- `room_notices.rs` n'est prouvé qu'à travers `room_effects.cases.json` (deux cas le touchent).

## 7. Ce qui ne passe par aucune règle testée

La zone n'a que TROIS essais : `PORT/signals.rs:52-67` (un) et `SOC/affinity/motion.rs:201-216` (deux, le ressort).
Sans aucun essai :
- les trois règles du port : cadence (n° 1), écho à 1 500 ms (n° 2), saut explicite par drapeau (n° 3) — celles qui touchent la synchronisation ;
- la revendication et la position d'ouverture (n° 4, 5) ;
- où Watch Together est offert et le cycle de vie de la séance (n° 7, 8), le suivi du titre lancé (n° 9) ;
- « lecture de groupe en cours » (n° 10, écrite deux fois), la boîte automatique (n° 12), le bouton et le geste de la fiche (n° 13, 14), l'état vide du panneau (n° 15) ;
- l'anti-rebond et la coupe de la recherche de GIF (n° 19, 20), le compteur du champ (n° 21) ;
- `clamp_size`, le seuil de glisser et le rappel dans la fenêtre du chat ; le clavier et le glisser de l'affinité (A-bureau) ;
- l'habillage des cartes de l'affinité (n° 24).
