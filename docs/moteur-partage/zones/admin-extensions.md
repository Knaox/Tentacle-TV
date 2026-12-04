# Zone « administration et extensions » — ce qui décide hors de `core/`

Audit en lecture seule (rg + lecture), dépôt W = `.claude/worktrees/v4k-coeur-0eea55`, le 04/12/2026.

Abréviations de chemin (toutes depuis W) :
- `ADM/` = `apps/desktop/crates/tentacle-gpui-admin/src/`
- `EXT/` = `apps/desktop/crates/tentacle-gpui-extensions/src/`
- `CORE/` = `core/crates/tentacle-core/src/`

Classes : **A** (extensions, tickets : une TV ou un mobile devront faire pareil), **A-admin** (règle à sortir de la
vue et à rendre pure, non bloquante pour TV/mobile : l'administration n'y ira sans doute pas), **A-bureau**, B, C.

## 0. Réponses aux questions posées

| Question | Verdict |
|---|---|
| Tableau de bord : le modèle vient-il du moteur ? | **Oui pour l'essentiel.** `admin.overview` (`CORE/admin/overview.rs:174`) lit les neuf routes et rend `AdminAttention` par `build_admin_attention` (`CORE/admin/attention/mod.rs:218`), portage fidèle de `attentionModel.ts` (ordre des recommandations, priorité des soucis, silence quand Jellyfin est en panne : identiques, parité `core/parity/admin/attention.cases.json`). Le verdict « conseillée / obligatoire » et la commande viennent aussi du moteur. **Recomposé dans la vue** : l'état en une ligne (n° 1), « la compatibilité se tait si Jellyfin est en panne » (n° 2), la lecture du rapport brut de mise à jour (n° 5), le guet du redémarrage (n° 4), l'action de chaque entrée (n° 6), les extensions recommandées (n° 7). |
| Sessions en cours, bande passante | Modèle au moteur (`admin.sessionsPage`, `delivery_of` `CORE/admin/sessions.rs:28` : « En analyse » y est décidé, parité `sessions.cases.json` ; suivi des commandes `AdminFeedback`). Dans la vue : seulement la **période** (3 s, n° 21). Bande passante : tout au moteur (`CORE/admin/bandwidth.rs:43-85`), sans cas de parité. |
| Services, accès à distance | Page Services : au moteur (`admin.servicesPage`, `admin.compatView`). **Accès à distance : recomposé dans la vue** à partir de trois lectures brutes, alors que `remote_plan` et `remote_verdict` existent au moteur et ne sont pas appelés (n° 16). |
| Greffons de passages, redémarrage de Jellyfin | La machine « Jellyfin revenu » est côté **serveur** : le bureau ne fait que lancer (`POST`) et relire l'état du passage toutes les 1,5 s. Mais la lecture du passage, ses étapes et « Redémarrer maintenant » sont des règles de la vue (n° 15). La capacité `admin.segmentPlugins` arrive par le moteur (`page.segment_plugins`, `ADM/services/mod.rs:153`), jamais lue dans la vue. |
| Extensions : registre, cache, préchauffage | Le moteur a le registre de session et la surveillance (10 s, 8 vues). **La crate GPUI a par-dessus un second étage entier** : état de fraîcheur du registre (30 s / 2 s / relances 2-5-15 s), cache des vues (48), préchauffage (8 s) — n° E1 à E3. |
| Navigation déclarée | Au moteur (`CORE/extensions/pages/nav.rs` : `entries_of`, épingles `tentacle_pinned_nav`). `EXT/nav.rs` ne fait que poser les entrées au kit. Rien à déplacer. |
| Hôte des vues : où est le contrat ? | Le contrat des **nœuds et champs** est dans `CORE/extensions/views/` (lecteurs à parité avec `packages/shared/src/plugins/views/`, `viewDocument.cases.json`). **Le comportement de l'hôte n'est défini nulle part ailleurs que dans la crate GPUI** : vie d'un volet, file des changements d'état, effets d'une réponse de geste, valeurs des champs, anti-rebond par défaut — n° E4 à E8. C'est le cœur du risque de divergence. |
| Fonction d'extension lue sur son identifiant ? | **Aucune** : `rg -i 'vigie\|sillon\|seer\|octave'` ne rend rien dans les deux crates (hors `jellyseerr`, un champ du rapport de Jellyfin). Seule liste indirecte : les extensions recommandées se lisent dans les clés i18n `adminRecommended:rec_<id>_name` (`ADM/overview/recommended_model.rs:16-31`). |
| Capacité ou version lue dans la vue | **Aucune** lecture de capacité ni comparaison de version dans les deux crates (les versions ne sont qu'affichées). |
| Clés de stockage | **Aucune** clé `tentacle_*` lue ou écrite par ces deux crates (§ 4). |

## 1. Couverture

**Lus en entier** — ADM : `overview/{mod,watch,status,recommended_model,recommended,server_report,copy}.rs`,
`plugins/{restart,mod,catalog,actions,installed}.rs`, `services/setup/run.rs`, `remote/{mod,tested}.rs`,
`sessions/actions.rs`, `tickets/live.rs`, `screen.rs`. EXT : `lib.rs`, `registry.rs`, `registry_state.rs`, `cache.rs`,
`warm.rs`, `ask.rs`, `act.rs`, `host.rs`, `nav.rs`, `title.rs`, `pane/{life,forms,arrival}.rs`, `nodes/progress.rs`.

**Lus en partie (la logique, pas le dessin)** — ADM : `overview/{server_card (1-120),panel (1-90),details (1-30)}.rs`,
`plugins/restart_panel.rs` (1-140), `services/setup/{mod (1-200),segments (1-175),model (1-245)}.rs`,
`remote/{overview (1-120),ports (1-80),modes (1-60),addresses (30-135)}.rs`, `database.rs` (1-90), `migration.rs` (30-55),
`system.rs` (40-120), `downloads.rs` (14-104), `bandwidth/mod.rs` (30-140), `sessions/mod.rs` (1-140),
`metadata/fanout.rs` (1-110). EXT : `stack.rs` (1-120), `pane/mod.rs` (60-177), `media/sources.rs` (1-125),
`nodes/mod.rs` (1-120), `fields/values.rs` (1-110), `fields/mod.rs` (90-195), `nodes/{more,calendar,card_preview,carousel,card_stars,tabs,tray}.rs` (extraits), `sheet.rs` (20-60).

**Seulement parcourus par `rg`** (durées, `fn`, tri, filtre, routes, capacités, versions) — ADM : `overview/{entry,activity,jellyfin_details,recommended_footer,server_card_parts}.rs`,
`plugins/{add_source,card_parts,changelog,detail,market,market_bar,sources,tabs,extension_page}.rs`, `remote/{more,quick_connect}.rs`,
`services/{mod,compat,compat_column,compat_load,connection,connection_view,features}.rs`, `services/setup/{details,plugin_list,row,run_view}.rs`,
`sessions/{card,compose,details,group,messaging,pills,preview}.rs`, `bandwidth/ips.rs`, `metadata/{actions,flags,mod,preview,region,tmdb,trailers}.rs`,
`tickets/{mod,board,compose,detail,detail/chip,detail/close,drag,selection}.rs`, `confirm,danger,empty,form,kit,lib,notice,sheet,shell,support,switch,text,tile`.
EXT : tous les autres `nodes/*`, `look.rs`, `look_more.rs`, `parts.rs`, `gallery.rs`, `trace.rs`, `confirm.rs`, `filter_sheet.rs`, `rate_sheet.rs`,
`stars.rs`, `fields/{choice,checklist,render}.rs`, `pane/{halo,render,rows,ui}.rs`, `media/mod.rs`, `registry_state_tests.rs`.

**Non lus** : `ADM/family/`, `ADM/users/`, `ADM/people.rs`, `ADM/invites/` (autre agent).

**Moteur et TypeScript lus pour comparer** : `CORE/admin/{call,overview}.rs` et `attention/{mod,advice}.rs` en entier,
`services_page.rs` (85-170), `activity.rs` (40-75), `database.rs` (100-200), `CORE/extensions/mod.rs` ; le reste de
`CORE/admin` et `CORE/extensions` par ses signatures (`rg 'pub fn\|const'`). TS : `attentionModel.ts` (60-270),
`restartMachine.ts`, `useRestartWatch.ts`, `serviceSummary.ts` (46-61), `setupPresentation.ts` (rg), `pluginCatalog.ts` (rg),
`docs/EXTENSIONS-VUES.md` (105-201). Non lus : `CORE/setup/`, `packages/plugins-api/src`, les pages React d'admin une à une.

## 2. Constats A / A-admin / A-bureau

### 2.1 Extensions et tickets — classe A (17) et A-bureau (1)

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée | coût |
|---|---|---|---|---|---|
| E1 | `EXT/registry_state.rs:8`, `:10`, `:12`, `:95` ; `EXT/registry.rs:122`, `:170` | État de lecture du registre des pages : liste « fraîche » 30 s (`FRESH`), « sûre » 2 s (`SURE`) pour dire une page introuvable, relances d'une lecture refusée 2 s / 5 s / 15 s puis 30 s (`RETRIES`), une liste refusée ne vaut jamais liste vide, seule la dernière demande compte (`serial`), décision `Host` / `RefreshThenHost` / `Nothing`. Pur et testé (`registry_state_tests.rs`), mais dans la crate GPUI. | non — `CORE/extensions/pages/registry.rs:143` (`refresh`) et `:159` (`known`) lisent et gardent, sans fraîcheur ni relance | `CORE/extensions/pages/registry.rs` : l'état + un évènement « pages changées » | moyen |
| E2 | `EXT/cache.rs:15`, `:30`, `:53` | Cache des vues par (extension, route, état) : 48 entrées, les plus anciennes cèdent ; une clé vide vaut une clé absente (`:34`) ; chaque vue rangée sous la clé demandée ET sous l'état qu'elle déclare ; vidé au changement de session (`EXT/registry.rs:107`). | non (`pages/watch.rs` ne garde que les vues surveillées) | `CORE/extensions/pages/` (cache de session) | moyen |
| E3 | `EXT/warm.rs:21`, `:44` | Préchauffage : une vue de moins de 8 s ne repart pas, un seul vol par vue, un refus ne laisse rien. (Le délai de survol d'un onglet, 90 ms, `EXT/nodes/tabs.rs:20`, est B.) | non | intention `viewWarm` dans `CORE/extensions/pages/` | petit |
| E4 | `EXT/pane/life.rs:18`, `:22`, `:65`, `:145`, `:166`, `:229` ; `EXT/pane/mod.rs:164` | Machine de vie d'un volet : surveillance sérialisée (l'ancienne est lâchée) ; une vue perdue (`viewLost`) est redemandée après 5 s (`LOST_RETRY`) ; changement d'état : UN seul en vol, le dernier demandé part au retour, la vue du cache d'abord, une réponse dépassée est gardée sans être montrée ; `viewUpdated` ignoré pendant un changement d'état ; le `open` d'un document ne s'ouvre qu'à la PREMIÈRE arrivée d'un volet de page ; un volet vide dit le refus, un volet rempli reste affiché « à relire » ; relecture après geste = `fresh`. Aucun essai. | partiel — `CORE/extensions/pages/watch.rs:47` (`watch`), `:104` (`reload`), `:152` (`restate`) lisent ; la file, le repli sur le cache et la relance n'y sont pas | `CORE/extensions/pages/watch.rs` : une « séance de vue » (état voulu, file, perdue → relance) dont l'hôte ne reçoit que la vue à montrer | gros |
| E5 | `EXT/pane/forms.rs:18`, `:80`, `:99`, `:149`, `:162`, `:176` | Champs : anti-rebond **250 ms par défaut** pour un champ texte ou recherche sans `debounceMs`, 180 ms pour curseur, plage et nombre, 0 sinon ; filtres `live` (relisent) contre « Appliquer » ; « Effacer » pose chaque clé à vide ; formulaire : les obligatoires d'abord ; contrôle de ligne enregistré aussitôt, valeur rendue sur refus. Aucun essai. | non — `CORE/extensions/views/field.rs` lit `debounceMs` (0 à 2 000) sans défaut ; la doc ne dit pas 250 | `CORE/extensions/views/field.rs` (défauts) + la séance de vue d'E4 | moyen |
| E6 | `EXT/fields/mod.rs:96`, `:115`, `:137`, `:184` ; `EXT/fields/values.rs:25`, `:41`, `:51`, `:64`, `:97` | Sémantique des valeurs : un sélecteur sans valeur vaut son premier choix non désactivé (et c'est ce qui PART) ; un secret laissé vide n'est pas envoyé ; obligatoire sauf secret déjà posé ; « 1,5 » lu 1.5 ; booléen `"1"` / `"true"` ; liste jointe par virgules ; plage rangée et bornée ; filtre « posé » = autre que le premier choix, interrupteur allumé, plage non entière. Pur, testé. | partiel — `state_text` (`CORE/extensions/pages/mod.rs:183`) seulement | `CORE/extensions/views/field.rs` / `model_fields.rs` | moyen |
| E7 | `EXT/act.rs:38`, `:44`, `:97`, `:105`, `:139`, `:189` | Effets d'un geste et de sa réponse : geste désactivé ou déjà en vol ignoré ; confirmation d'abord ; `after` de la RÉPONSE remplace celui du geste (`:169`) ; `ok:false` sans message → « échec » ; refus → un contrôle (`ctl:`) reprend sa valeur ; succès → sélection quittée, saisies rendues sauf `after: none` ; `close` / `back` relisent l'ouvreur AUSSITÔT ; `back` sans historique → `/` ; une feuille ouverte depuis une feuille s'empile ; `open.item` → `/media/{id}`. Aucun essai. | partiel — `call_action` (`CORE/extensions/pages/request.rs:206`) envoie et lit `ViewActionResult` (parité `viewActionResult.cases.json`), la suite n'y est pas | `CORE/extensions/pages/` : résultat → liste d'effets ordonnés que l'hôte applique | moyen |
| E8 | `EXT/title.rs:35`, `:69` | Gestes de titre : quel avis selon (`on`, `pending`) pour Ma liste / j'aime, relecture après une marque ; ouvrir / lire / bande-annonce selon que le titre est en bibliothèque (absent + bande-annonce → visionneuse par clé TMDB ; absent + ouvrir ou lire → « pas dans la bibliothèque ») ; routes `/watch/{id}`, `/media/{id}`. Aucun essai. | partiel — `CORE/extensions/pages/marks.rs:149`, `title.rs:40` rendent l'issue, pas l'effet | `CORE/extensions/pages/title.rs` | petit |
| E9 | `EXT/nodes/card_stars.rs:24`, `:43`, `:57` | Cache des notes du compte par titre, propre au fil, lu une fois par titre et **jamais vidé au changement de session** (`EXT/registry.rs:106-108` vide le cache des vues, les images et les feuilles, pas `SCORES`) : la note du compte précédent reste sur les cases du suivant ; note montrée avant la réponse, retirée sur refus. | non — `score_of` / `rate` (`CORE/extensions/pages/marks.rs:83`, `:100`) sans cache | `CORE/extensions/pages/marks.rs` (cache de session, oublié avec elle) | petit |
| E10 | `EXT/nodes/more.rs:21`, `:28`, `:43` | Page suivante : une à la fois, la réponse est jetée si l'état de la vue a changé, la suite est celle de la dernière page lue sinon celle de la vue, pages lues oubliées au changement d'état (`EXT/pane/life.rs:137`). (Le seuil de défilement, 700 px, `:16`, est B.) | partiel — `more_items` (`CORE/extensions/pages/request.rs:234`) lit seulement | séance de vue d'E4 | petit |
| E11 | `EXT/stack.rs:19`, `:89` | Trois pages empilées au plus, la plus ancienne cède — borne liée aux 8 vues surveillées du moteur (`CORE/extensions/pages/watch.rs:23`), écrite à part. | non | constante à côté de `MAX_WATCHED` | petit |
| E12 | `EXT/media/sources.rs:16`, `:17`, `:81` | Images servies par l'extension : demandées par lots, lot refusé relancé avec un délai qui double de 500 ms à 30 s, réponse d'une séance précédente jetée. `backoff` testé. | partiel — `displayable_images` (`CORE/extensions/pages/images.rs:35`) | `CORE/extensions/pages/images.rs` | petit |
| E13 | `EXT/ask.rs:173` | Codes de refus du moteur rangés en cinq messages (`view_forbidden`, `server_unauthorized` → interdit ; `view_not_found`, `view_unknown_plugin`, `view_not_watched` → introuvable ; `server_unavailable`, `offline`, `unreachable` ; `no_server` ; le reste). | non | `CORE/extensions/pages/request.rs` (famille du refus, à côté des codes) | petit |
| E14 | `EXT/nodes/buttons.rs:20`, `EXT/confirm.rs:96` | `{count}` remplacé par le nombre d'éléments choisis : règle du contrat (`docs/EXTENSIONS-VUES.md`, « Sélection ») appliquée dans la vue. | non | `CORE/extensions/views/action.rs` | petit |
| E15 | `EXT/nodes/calendar.rs:18` | Évènements groupés par jour (jours consécutifs égaux, ordre servi). Testé. | non | `CORE/extensions/views/model_nodes.rs` | petit |
| E16 | `EXT/nodes/card_preview.rs:157`, `:171` ; `EXT/nodes/carousel.rs:47` | **A ?** Texte de l'extension INTERPRÉTÉ : « … · 2026 » découpé en sortie et année, une sortie égale au mot traduit « Film » / « Série » est tue, « ★ 6.3 » extrait du sous-titre d'une diapositive. Doute : c'est de l'habillage, mais il repose sur une forme de texte que le contrat ne déclare pas — un autre hôte qui ne la devine pas montre autre chose. | non | champs dédiés du contrat (`year`, `rating` existe déjà sur une case) ou règle dans `CORE/extensions/views/` | petit |
| T1 | `ADM/tickets/live.rs:50` | **A ?** Quels évènements font relire les tickets : la rangée `notifications`, ou une clé `tickets` / `ticket` (pendant de `NOTIFICATION_LIVE_KEYS`). Doute : les tickets ne sont pas que de l'administration (page Aide de tout compte). Testé. | non | `CORE/community/` (évènement « tickets changés ») | petit |
| E17 | `EXT/ask.rs:34` | **A-bureau.** Fuseau de l'appareil : la cible de `/etc/localtime`, sinon `Etc/GMT±h`, sinon **UTC pour tout décalage non entier** (`:44`) — sous Windows (pas de `/etc/localtime`), un compte en Inde (UTC+5 h 30) est déclaré UTC, et les dates « locales » d'un calendrier d'extension se décalent. Non testé, pas pur (lit le système). | non | `tentacle-gpui-kit` `device` (lecture native du fuseau IANA), règle de repli testée | petit |

### 2.2 Administration — classe A-admin (23)

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée | coût |
|---|---|---|---|---|---|
| 1 | `ADM/overview/status.rs:11` | L'état en une ligne, ordre des cas : pas encore établi → « vérification » ; ≥ 1 à régler (+ les recommandations en second) ; sinon recommandations ; sinon services illisibles → « inconnu » ; sinon « tout fonctionne ». Aucun essai. Même ordre que `AttentionStatus.tsx:39`. | non (`AdminAttention` n'a pas de champ d'état) | `CORE/admin/attention/` : un `status` dans le modèle | petit |
| 2 | `ADM/overview/mod.rs:40`, `:206`, `:232` | La compatibilité de Jellyfin se tait tant qu'une des trois entrées `jellyfinNotConfigured` / `jellyfinUnreachable` / `jellyfinKeyRejected` est à régler (liste d'identifiants en dur dans la vue). | la règle mère existe : `jellyfin_usable` (`CORE/admin/attention/mod.rs:46`), non exposée | un booléen `jellyfin_usable` dans `AdminOverview` | petit |
| 3 | `ADM/overview/mod.rs:36`, `ADM/screen.rs:16` | Fraîcheur des réponses gardées : vue d'ensemble et activité 10 s, sections 60 s. | non | à côté des intentions (`CORE/admin/`) | petit |
| 4 | `ADM/overview/watch.rs:17`, `:18`, `:36`, `:54` | Guet de la mise à jour du serveur : relecture toutes les 5 s, abandon à 15 min, « revenu » = autre `bootId`, « mis à jour » ou « même version ». `settle` testé, la boucle non. Au retour, la vue ne fait que se redessiner (`:100`) — voir § 6 c. | non | `CORE/admin/server_update/` (guet + évènement) | moyen |
| 5 | `ADM/overview/server_report.rs:7`, `:65` ; `ADM/overview/server_card.rs:76`, `:92` | Lecture du rapport brut `/api/admin/server-update` : liste fermée des erreurs (`unreachable`, `rate-limited`, `invalid`, `off`), lien gardé seulement s'il est sur `github.com`, nouveautés dans la langue sinon l'autre, `behind` ; phrase par état, le retard n'est dit qu'au-delà de 1 version. | partiel — verdict et commandes au moteur, le rapport passe brut (`server_update_report`, `CORE/admin/overview.rs:44`) | `CORE/admin/server_update/` : un rapport typé | moyen |
| 6 | `ADM/overview/copy.rs:22`, `:110` | Où mène chaque entrée (section, ancre, ou dépliage) et lesquelles n'ont qu'une phrase de détail. Aucun essai. Même table que `attentionCopy.ts:31-35`. | non | `CORE/admin/attention/types.rs` (action par identifiant) | petit |
| 7 | `ADM/overview/recommended_model.rs:22`, `:73`, `:106`, `:114` ; `ADM/overview/recommended.rs:52` | Extensions recommandées : lesquelles (clés i18n), statut dans l'ordre coupée → module en échec → redémarrage attendu → branchée → à régler, page d'administration et page principale (`desktop` sinon `web`). Deux routes brutes (`/api/plugins`, `/marketplace`). Pur, testé. | non (`summarize_plugins`, `CORE/admin/activity.rs:179`, ne fait que compter) | `CORE/admin/` : une intention `recommendedExtensions` | moyen |
| 8 | `ADM/plugins/restart.rs:10`, `:12`, `:44`, `:58`, `:82`, `:125` ; `ADM/plugins/restart_panel.rs:40` | Suivi d'un redémarrage du serveur : « tarde » à 90 s, sonde 1 s pendant 30 s puis 3 s, « revenu » = autre `bootId` (sinon : a répondu après une coupure), modules en échec lus dans `/api/health`, annonce effacée après 8 s. Pur, testé ; identique à `restartMachine.ts`. | non | `CORE/admin/` (machine + sonde, évènement) | moyen |
| 9 | `ADM/plugins/catalog.rs:16`, `:44`, `:64`, `:91`, `:114` | Catalogue : pertinence d'une recherche (pénalités 50 identifiant, 150 mot-clé et catégorie, 200 auteur, 300 description), ordre officiel puis nom, catégories les plus fournies d'abord, lien du dépôt, route de « Configurer ». Pur, testé ; mêmes poids que `pluginCatalog.ts:49-53`. | non (seul `search_score` est au moteur) | `CORE/admin/` (ou `CORE/extensions/`) : catalogue rangé | moyen |
| 10 | `ADM/plugins/mod.rs:105` ; `ADM/plugins/actions.rs:23`, `:42` ; `ADM/plugins/installed.rs:127-137` ; `ADM/plugins/card_parts.rs:239` | Page Plugins bâtie sur du JSON brut : trois lectures, un geste à la fois (`busy`), une réponse `restartScheduled` lance le suivi, mise à jour proposée si l'entrée du catalogue dit `updateAvailable`, autorisations d'outils par `PUT …/tools/<outil>`. Aucun essai des gestes. | non | intentions `admin.pluginsPage` et `admin.pluginAction` | moyen |
| 11 | `ADM/plugins/changelog.rs:40`, `:145` | Notes de version : langue de l'administrateur, sinon anglais, sinon la première ; mini-Markdown (titres, puces imbriquées, gras, code, liens sans cible). Testé. | non | `CORE/admin/` ou `CORE/text/` | petit |
| 12 | `ADM/plugins/add_source.rs:20` | Une source n'est acceptée que si c'est une adresse `http(s)` complète. Testé. | non | avec le n° 10 | petit |
| 13 | `ADM/services/setup/model.rs:99`, `:129`, `:135`, `:157`, `:171`, `:182`, `:201` ; `ADM/services/setup/mod.rs:30`, `:138` | Réglages recommandés de Jellyfin : rapport désérialisé DANS la vue (`Report`, `Check`), ton selon état et importance, avancement (ni « inutile » ni « inconnu » comptés), gestes qui règlent, gestes confirmés, clé d'échec par code, relecture toutes les 5 s tant qu'une tâche tourne. Pur, testé. | partiel — `SetupCheck`, `is_jellyfin_todo` (`CORE/admin/attention/advice.rs:39`, `:60`) | `CORE/admin/` : une page typée, comme `services_page` | moyen |
| 14 | `ADM/services/setup/model.rs:192` ; `ADM/services/setup/mod.rs:96` | Langue des métadonnées proposée : `fr · FR` si l'interface est en français, sinon `en · US` — le pays de l'appareil n'est jamais lu. Écart avec le web : § 6 b. | `AdviceLocale` existe (`CORE/admin/attention/advice.rs:77`), sans règle de choix | `CORE/admin/attention/advice.rs` | petit |
| 15 | `ADM/services/setup/run.rs:7`, `:53`, `:77`, `:93`, `:98` ; `ADM/services/setup/segments.rs:23`, `:55`, `:75` | Greffons de passages : les trois dépôts en dur, listes fermées (phases, issues, redémarrages, erreurs), état d'une étape, « en place », « Redémarrer maintenant » seulement après `deferred-playing`, suivi toutes les 1,5 s, réglages relus à la fin. Pur, testé. | non | `CORE/admin/` (pendant de `segmentPluginsContract.ts`) | moyen |
| 16 | `ADM/remote/mod.rs:70` ; `ADM/remote/overview.rs:88` ; `ADM/remote/modes.rs:14`, `:22` ; `ADM/remote/ports.rs:13`, `:19`, `:32` ; `ADM/remote/addresses.rs:61`, `:98` ; `ADM/remote/tested.rs:10` | Accès à distance recomposé : trois lectures brutes ; « public » dès qu'un lien public est réglé ; adresse de la maison = réglée sinon dérivée ; port de Tentacle 3000 par défaut ; enregistrement en deux temps (lien public seulement s'il a changé, puis lecture directe) ; verdict du test ligne à ligne. | **DOUBLON partiel** : `remote_plan` (`CORE/admin/remote/plan.rs:179`), `remote_verdict` (`CORE/admin/remote/mod.rs:210`) et les intentions `RemotePlan` / `RemoteVerdict` (`CORE/admin/mod.rs:109`, `:115`) existent et ne sont PAS appelés ; seuls `plan_ports` et `is_private_ipv4` le sont (`ADM/remote/ports.rs:8`). Pas comparable ligne à ligne : la vue ne rend pas le verdict du moteur. | brancher la page sur `admin.remotePlan` + une intention d'enregistrement | moyen |
| 17 | `ADM/database.rs:22` | « SQLite 3.46.0 », « MariaDB 11.4.4 », « MySQL 8.0.36 ». | **DOUBLON** de `CORE/admin/services_page.rs:90` ET de `CORE/admin/activity.rs:45` (trois copies ; même résultat sur les cas des essais) | supprimer, garder une copie au moteur | petit |
| 18 | `ADM/database.rs:63` | Pastille de la base (redémarrage attendu, partage réseau, connectée, en panne, ne s'ouvre pas, non configurée). | **DOUBLON** de `summarize_database` (`CORE/admin/services_page.rs:150`), et **les deux diffèrent** : § 6 a | supprimer, lire la tuile du moteur | petit |
| 19 | `ADM/migration.rs:37`, `:44`, `:49` ; `ADM/system.rs:33`, `:95` | Migration depuis MariaDB : rapport lisible ou non, rien à montrer, « Migrer à nouveau » offert si la source est réglée ET (a changé OU n'a jamais migré) ; `POST /api/admin/database/remigrate` par l'appel générique. | **DOUBLON** de `migration_view` (`CORE/admin/database.rs:143` ; même règle pour `offer_remigrate`) et des intentions `DatabaseMigration` / `Remigrate` (`CORE/admin/mod.rs:186`, `:189`), non employées par la page | brancher `ADM/system.rs` sur ces intentions | moyen |
| 20 | `ADM/downloads.rs:18`, `:68` | Droits hors ligne par compte : deux champs en dur, bascule montrée avant la réponse puis relue, routes brutes. | non | intention `admin.downloadRights` | petit |
| 21 | `ADM/sessions/mod.rs:24`, `:57`, `:97` | Sessions : instantané toutes les 3 s, barre à la seconde seulement si une lecture ou une commande avance. (3 s = `useAdminSessions.ts:18`.) | la page est au moteur, pas la période | `CORE/admin/sessions_page/` (constante) | petit |
| 22 | `ADM/metadata/fanout.rs:13`, `:23` ; `ADM/plugins/sources.rs:27` | Relecture toutes les 4 s tant qu'une passe de recommandations court ; « il y a 5 minutes », « hier » écrits EN DUR en français et en anglais (seuils : 60 s, 60 min, 24 h). | DOUBLON d'intention : `CORE/admin/invites_page/relative.rs`, `CORE/admin/users_list/relative_time.rs` font déjà du temps relatif (non comparés ligne à ligne) | une seule règle de temps relatif (`CORE/text/`) | petit |
| 23 | `ADM/services/connection.rs:25`, `:52` | Test puis enregistrement de la connexion à Jellyfin par routes brutes (`/api/admin/test-jellyfin`, `/api/admin/jellyfin`). Parcouru par `rg` seulement. | non | intention typée | petit |

Compte : **A = 17** (1 gros : E4 ; 5 moyens : E1, E2, E5, E6, E7 ; 11 petits : E3, E8 à E16, T1), **A-bureau = 1** (E17),
**A-admin = 23** (10 moyens : 4, 5, 7, 8, 9, 10, 13, 15, 16, 19 ; 13 petits).

## 3. Appels hors de la porte

Aucun `reqwest`, aucune socket, aucun `tentacle_core::…` dans les deux crates (leurs `Cargo.toml` ne dépendent que de
`tentacle-client`, du kit, de GPUI, `serde`, `serde_json`, `schemars`). Ce qui s'en approche :

| fichier:ligne | ce qu'il fait | classe |
|---|---|---|
| `ADM/remote/mod.rs:53` (`call`), `ADM/services/setup/mod.rs:64` (une seconde copie de `call`) | L'**appel générique** `AdminIntent::Call { method, path, body }` (`CORE/admin/call.rs:71`, borné à six préfixes) : il passe par la porte, mais c'est la VUE qui nomme la route et lit le JSON. Routes nommées dans la vue : `/api/admin/server-update` (`ADM/overview/watch.rs:57`, `:81`), `/server-update/refresh` (`ADM/overview/server_card.rs:24`), `/api/plugins`, `/marketplace`, `/sources`, `/sources/refresh`, `/install`, `/<id>/update`, `/<id>/toggle`, `/<id>`, `/<id>/tools/<outil>`, `/restart` (`ADM/plugins/mod.rs:107-109`, `actions.rs:59`, `:100`, `:118`, `:141`, `:176`, `:199`, `:228`, `card_parts.rs:247`, `restart_panel.rs:113`, `add_source.rs:101`, `ADM/overview/recommended.rs:53-54`, `recommended_footer.rs:137`, `:148`), `/api/health` (`ADM/plugins/restart_panel.rs:51`), `/api/admin/remote-access`, `/public-url`, `/direct-streaming`, `/test-direct-streaming` (`ADM/remote/mod.rs:72-74`, `addresses.rs:71`, `:79`, `:109`), `/api/admin/jellyfin/setup`, `/setup/apply`, `/segment-plugins` (`ADM/services/setup/mod.rs:77`, `:108`, `segments.rs:22`), `/api/admin/test-jellyfin`, `/api/admin/jellyfin` (`ADM/services/connection.rs:31`, `:59`), `/api/admin/services`, `/database/remigrate` (`ADM/system.rs:36`, `:104`), `/api/admin/downloads/users[/<id>]` (`ADM/downloads.rs:40`, `:85`). | A-admin (c'est la source des n° 4, 5, 7, 8, 10, 13, 15, 16, 19, 20, 23) |
| `EXT/ask.rs:35` | `std::fs::read_link("/etc/localtime")` : le fuseau de l'appareil. | C, avec une règle (E17) |
| `EXT/trace.rs:5`, `:18` | Écrit une trace de réactivité dans le fichier de `TENTACLE_EXT_TRACE` (banc seulement). | C |
| `EXT/gallery.rs:51`, `:137` | Lit le fichier d'exemples de `TENTACLE_VIEWS_GALLERY` (galerie `/dev/vues`). | C |
| `ADM/services/setup/segments.rs:174`, `EXT/act.rs:70` | `cx.open_url` : le navigateur du système. | C |
| `ADM/plugins/mod.rs:144`, `EXT/title.rs:81`, `:94` | Actions nommées entre crates (`extensions::Refresh`, `player::OpenTrailer`) : pas un appel réseau, un couplage par chaîne. | B |
| `ADM/plugins/mod.rs:122`, `:128` (`names::proper_name`), `ADM/plugins/catalog.rs:6` (`search_score`), `ADM/remote/ports.rs:8` (`plan_ports`, `is_private_ipv4`), `EXT/nodes/progress.rs:8` (`progress_at`), `EXT/pane/forms.rs:12` (`state_text`), `EXT/nodes/calendar.rs:34` (`format_day_text`) | Fonctions PURES du moteur réexportées par `tentacle-client`, appelées en direct (pas par `ask`) : la règle est bien celle du moteur. | conforme |

Toutes les demandes des vues d'extension passent par `ExtensionsIntent::Views` (`EXT/ask.rs:13`) : aucune adresse
d'extension n'est composée dans la crate.

## 4. Clés de stockage

**Aucune** clé `tentacle_*` (ni autre clé persistante) n'est lue ou écrite par `tentacle-gpui-admin` (hors dossiers non
lus) ni par `tentacle-gpui-extensions` : `rg '"tentacle|tentacle_[a-z_]+"'` ne rend que le schéma `tentacle://`
(`ADM/remote/overview.rs:19`).

- Les épingles de navigation des extensions (`tentacle_pinned_nav`, champs `pluginsUnpinned` / `pluginsPinned`) sont
  lues et écrites par le MOTEUR (`CORE/extensions/pages/nav.rs:62-73`), à la même clé que le web
  (`apps/web/src/hooks/usePinnedNav.ts:4`). Format non recomparé ici (hors des deux crates).
- État gardé en mémoire du processus seulement : `WATCH` (`ADM/overview/watch.rs:33`), `SCORES`
  (`EXT/nodes/card_stars.rs:24`, jamais vidé : E9), `FLYING` (`EXT/warm.rs:25`), `OPEN` (`EXT/sheet.rs:36`).
- Variables d'environnement lues : `TENTACLE_EXT_TRACE`, `TENTACLE_VIEWS_GALLERY` (bancs).

## 5. B et C — une ligne par module

- `ADM/kit.rs`, `tile.rs`, `form.rs`, `switch.rs`, `sheet.rs`, `empty.rs`, `notice.rs`, `confirm.rs`, `text.rs`, `shell.rs`, `lib.rs` : présentation (B).
- `ADM/overview/{panel,entry,details,jellyfin_details,activity,server_card_parts,recommended_footer}.rs` : présentation du modèle du moteur (B) ; `entry.rs:211` masque une recommandation par `AccountPrefsIntent::SetHint` (conforme).
- `ADM/sessions/{card,group,details,pills,preview,compose,messaging}.rs` : présentation de `admin.sessionsPage` et envoi de `admin.sessionAction` (B).
- `ADM/bandwidth/{mod,ips}.rs` : formulaire sur `admin.bandwidth*` (B).
- `ADM/services/{mod,compat,compat_column,compat_load,features,connection_view}.rs` : présentation de `admin.servicesPage` / `admin.compatView` (B).
- `ADM/services/setup/{row,details,plugin_list,run_view}.rs` : présentation (B).
- `ADM/metadata/{mod,actions,tmdb,region,preview,trailers,flags}.rs` : présentation de `admin.metadataPage` et de ses actions (B) — parcouru par `rg` seulement.
- `ADM/tickets/{mod,board,compose,detail,detail/*,drag,selection}.rs` : présentation sur `CommunityIntent` (B) — parcouru par `rg` seulement.
- `ADM/remote/{more,quick_connect}.rs`, `ADM/support.rs`, `ADM/danger.rs` : présentation ; `danger.rs:91` passe par `admin.resetServer` (conforme).
- `ADM/plugins/{market,market_bar,detail,sources,tabs,card_parts,extension_page}.rs` : présentation (B), hors les lignes citées au § 2.
- `EXT/nodes/*` (dessin des 23 nœuds), `look.rs`, `look_more.rs`, `parts.rs`, `stars.rs`, `rate_sheet.rs`, `filter_sheet.rs`, `confirm.rs`, `sheet.rs`, `stack.rs` (cadres), `pane/{render,rows,halo,ui}.rs`, `fields/{render,choice,checklist}.rs` : présentation (B).
- `EXT/pane/life.rs:16` (squelette après 150 ms), `EXT/nodes/tabs.rs:20` (survol 90 ms), `EXT/nodes/more.rs:16` (700 px), `EXT/nodes/progress.rs:96` (redessin à la seconde, règle `progress_at` du moteur), `EXT/nodes/card_motion.rs:21-23` : durées d'affichage (B).
- `EXT/nav.rs`, `EXT/host.rs` : posent ce que le moteur dit (B).
- `EXT/ask.rs:21` (`client: "desktop"`, `screen: "wide"`, `title_marks: true`) et `:55` (`platform: "desktop"`) : déclaration de plateforme (C).
- `EXT/trace.rs`, `EXT/gallery.rs` : bancs (C).

## 6. Rust ≠ TypeScript

a. **Pastille « redémarrage attendu » de la base — le moteur diffère du TypeScript.**
   `CORE/admin/services_page.rs:154` : `"connected" if engine.is_none() && … pendingRestart` (seulement une base d'avant 1.25) ;
   `apps/web/src/components/admin/services/serviceSummary.ts:49` : `if (database.pendingRestart)` (quel que soit le moteur de base).
   La copie de la vue (`ADM/database.rs:65`) suit le TypeScript. Ce que l'utilisateur verrait : face à un serveur SQLite
   qui annonce `pendingRestart`, la tuile de la page Services du bureau (moteur) dit « Connectée », la page Système du
   MÊME bureau (copie de la vue) et le web disent « Redémarrage attendu ». Aucun cas de parité ne couvre `summarize_database`.

b. **Langue des métadonnées proposée — la vue diffère du TypeScript** (pas de règle au moteur).
   `ADM/services/setup/model.rs:192` : `fr`/`FR` ou `en`/`US` ;
   `apps/web/src/components/admin/jellyfin/setupPresentation.ts:61` : `languageChoice(uiLanguage, browserLanguage)` prend le
   pays du navigateur quand la langue concorde (`jellyfinModel.test.ts:124` : `fr` + `fr-CA` → `CA` ; `:126` : `en` + `en-GB` → `GB`).
   Un administrateur canadien ou britannique règle `fr · CA` / `en · GB` depuis le web, `fr · FR` / `en · US` depuis le bureau.

c. **Retour du serveur après une mise à jour — la vue fait moins que le TypeScript.**
   `apps/web/src/components/admin/serverUpdate/useRestartWatch.ts:48` invalide toutes les lectures `["admin"]` ;
   `ADM/overview/watch.rs:100` ne fait que redessiner (`refresh_windows`). Sur le bureau, la ligne « Mise à jour faite : 1.51.0 »
   paraît sous une carte qui dit encore l'ancienne version, jusqu'à « Revérifier » ou la prochaine visite (cache de 10 s).

d. **Copie du cache TMDB en cours — pas de relecture sur le bureau.**
   `apps/web/src/components/admin/services/databaseMigrationApi.ts:70` relit toutes les 5 s tant que `cache.phase === "running"` ;
   `ADM/system.rs:81-93` lit la migration une fois (dans `admin.overview`), sans boucle : le pourcentage reste figé.

e. **`minServer` recopié en dur.** `CORE/admin/overview.rs:26` : `CLIENT_MIN_SERVER = "1.23.0"` ; `versions.json` : `"minServer": "1.23.0"`.
   Égaux aujourd'hui, mais c'est une copie à la main (la CI ne l'écrit pas) : au prochain relèvement de `minServer`, le
   verdict « obligatoire » du bureau resterait sur 1.23.0.

f. **`settled` et la migration — un cas en moins, sans effet visible.** `attentionModel.ts:267` compte `databaseMigration`
   parmi les sources attendues quand l'appelant la donne ; `CORE/admin/attention/mod.rs:243-253` ne la compte jamais.
   Le moteur lit tout d'un coup (`join_all`), il n'a pas d'état « en cours de lecture » : rien ne diffère à l'écran.

g. **Mêmes valeurs, vérifiées** : machine de redémarrage (`ADM/plugins/restart.rs:10`, `:127-128` contre `restartMachine.ts:12`, `:64` ;
   `BACK_NOTICE_MS` 8 000 contre `useRestartTracker.ts:13`), guet de mise à jour (15 min : `watch.rs:18` contre `useRestartWatch.ts:17` ;
   5 s : `watch.rs:17` contre `serverUpdateApi.ts:50`), poids du catalogue (`catalog.rs:31-35` contre `pluginCatalog.ts:49-53`),
   sessions 3 s (`sessions/mod.rs:24` contre `useAdminSessions.ts:18`), passage des greffons 1,5 s (`segments.rs:23` contre
   `segmentPluginsApi.ts:47`), réglages 5 s (`setup/mod.rs:30` contre `jellyfinAdminApi.ts:100`), actions des entrées
   (`copy.rs:69-92` contre `attentionCopy.ts:31-35`), ordre des recommandations (`CORE/admin/attention/types.rs:50` contre `attentionModel.ts:55`).

h. **L'hôte des vues n'a AUCUN pendant TypeScript.** `docs/EXTENSIONS-VUES.md` § 6 cite `apps/mobile/src/extensionViews/` et
   `ui/crates/tentacle-screens-extensions/` : ni l'un ni l'autre n'existe dans W (`rg readViewDocument` hors `packages/shared` et
   `apps/backend` : rien). La crate GPUI est le SEUL hôte ; les comportements E4 à E8 n'ont donc ni référence TypeScript ni
   cas de parité — le premier hôte mobile les réinventera.

i. **Règles du moteur de la zone sans cas de parité** (`core/parity/admin/` n'a que : attention, jellyfinAdvice, linkHostKind,
   remotePlan, remoteVerdict, serverLinks, serverUpdate, serverVersions, sessions, updateCommands) : `activity.rs` (résumés des
   tuiles), `services_page.rs` (`summarize_*`, d'où l'écart a), `compat_view/`, `metadata/` (page, passe, aperçu de région),
   `database.rs` (`migration_view`, `removal_tabs`), `bandwidth.rs` (`to_bps`, `is_valid_ip_or_cidr`), `sections.rs`,
   `session_rules/`, `sessions_page/`. Côté extensions (`core/parity/extensions/`, 44 fichiers) : rien pour `pages/nav.rs`
   (`in_bar`, `with_pinned`, `entries_of` : la règle des épingles), `pages/progress.rs` (`progress_at`), `pages/prune.rs`,
   `pages/marks.rs`, `pages/images.rs`, `pages/watch.rs`. Jugé sur les NOMS des fichiers de cas, pas sur leur contenu.

## 7. Ce qui ne passe par aucune règle testée

- **Extensions** : la machine de vie d'un volet (`EXT/pane/life.rs`, E4), les effets d'un geste (`EXT/act.rs`, E7), l'anti-rebond et
  les filtres (`EXT/pane/forms.rs`, E5), les gestes de titre (`EXT/title.rs`, E8), la page suivante (`EXT/nodes/more.rs`, E10), le
  préchauffage (`EXT/warm.rs`, E3), le fuseau (`EXT/ask.rs:34`, E17), la table des refus (`EXT/ask.rs:173`, E13), la pile
  (`EXT/stack.rs:89`, E11), le cache des notes (`EXT/nodes/card_stars.rs:43-76` : seul `halves` est essayé). Seuls sont essayés :
  `registry_state`, `cache::key_of`, `arrival::consumed`, `fields/{mod,values,choice}`, `media/sources::backoff`, et des règles de dessin.
- **Administration** : l'état en une ligne (`ADM/overview/status.rs`), le silence de la compatibilité (`ADM/overview/mod.rs:40`),
  les actions des entrées (`ADM/overview/copy.rs`), la boucle du guet (`ADM/overview/watch.rs:54-106`), la phrase de la carte
  du serveur (`ADM/overview/server_card.rs:76-100`), les gestes de la page Plugins (`ADM/plugins/actions.rs`), tout l'accès à
  distance sauf `lan_address_of` et `is_public` (`ADM/remote/`), les boucles de suivi (`ADM/services/setup/{mod,segments}.rs`,
  `ADM/sessions/mod.rs:57`, `ADM/metadata/fanout.rs:53`), la bascule des droits hors ligne (`ADM/downloads.rs:68`).

## 8. Les cinq plus graves

1. **E4 + E7 + E5** — le comportement de l'hôte des vues d'extension (vie du volet, effets d'un geste, anti-rebond 250 ms) n'existe
   que dans la crate GPUI, sans essai ni référence : un hôte mobile branché sur `core/` n'en hériterait rien.
2. **E1 + E2 + E3** — registre, cache et préchauffage : un second étage d'état client (30 s, 2 s, 2-5-15 s, 48 vues, 8 s) hors du moteur.
3. **E9** — le cache des notes n'est pas vidé au changement de session (défaut probable, à reproduire avant de corriger).
4. **§ 6 a** — `summarize_database` du moteur ne dit pas la même chose que le TypeScript ni que la copie de la vue : deux pages du
   même bureau peuvent se contredire.
5. **N° 16 et 19** — accès à distance et migration : la page recompose des règles que le moteur a déjà (`remote_plan`,
   `remote_verdict`, `migration_view`) et ne les appelle pas ; l'appel générique `admin.call` sert de porte dérobée à onze pages.
