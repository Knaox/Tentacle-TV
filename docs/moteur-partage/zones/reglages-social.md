# Zone « réglages, aide, notifications, statistiques » — audit bureau GPUI ↔ moteur

W = `/Users/damienrouge/Desktop/Projet - local/Tentacle-TV/.claude/worktrees/v4k-coeur-0eea55`.
Abréviations : `ACC` = `apps/desktop/crates/tentacle-gpui-accounts/src`, `SOC` = `apps/desktop/crates/tentacle-gpui-social/src`,
`KIT` = `apps/desktop/crates/tentacle-gpui-kit/src`, `CORE` = `core/crates/tentacle-core/src`.
Lecture seule, rien compilé, rien exécuté : tout ce qui suit est LU. Un défaut dit « probable » n'a pas été reproduit.

## 1. Couverture

**Lus en entier** : `ACC/lib.rs`, `text.rs`, `settings/{mod,catalog,page,rows,device_rows,device_actions,appearance,octave_appearance,
octave_startup,docs,playback_rows,playback_mini,passages,family_rows}.rs`, `KIT/settings_slot.rs`, `KIT/glass/setting.rs` (hors zone, lu
parce que deux réglages de ma zone y vivent), `SOC/notifications/{mod,destination}.rs`.

**Lus sans les lignes de pure mise en page** (filtre qui retire `.flex()`, `.px(…)`, etc., numéros de ligne gardés ; toute la logique
lue) : `settings/{up_next,up_next_preview,before_end,before_end_fields,still_watching,reco_rows,hero_rows,home_rows,home_rows_editor,
language,library_tracks,library_card,libraries_dialog,linked_rows,security_rows,password}.rs`, `settings/parental/{mod,fields,schedules,
tags}.rs`, `SOC/notifications/{confirm,panel,row,parts,visual}.rs`, `SOC/stats/{mod,share,share_link,never,sections}.rs`.

**Lus par extraits + `rg`** (têtes de fichier, conditions, appels) : `settings/{family_card,family_view,family_gestures,family_rights,
family_roles,family_locked,guest_dialog,invite_dialog,own_pin}.rs`, `SOC/stats/sections/{records,languages,distributions}.rs`,
`help/mod.rs`.

**Parcourus par `rg` seulement** : `settings/{family_direct,family_direct_gestures,family_direct_view,own_pin_line,group,controls,rail,
select,segmented,setting_parts,check_box}.rs`, `settings/parental/view.rs`, `help/{about,about_updates,credits,guide,guide_status,
guide_steps,licenses}.rs`, `SOC/stats/sections/{activity,about,persona,rhythm,taste,people,lists,period_empty}.rs`,
`stats/sections/taste/{signals,potential}.rs`, `stats/share_parts.rs`, `ACC/paint.rs`.

**Non lus** : `help/licenses.tsv` (données). Côté moteur, lus en entier ou presque : `accounts/settings_catalog/{mod,data,data_saver}.rs`,
`accounts/{settings_here (110 premières lignes),device_prefs,pref_shapes,prefs_door}.rs`, `discovery/trailer_preview_settings.rs`,
`octave/door/device_settings.rs`, `playback/intents/still_watching.rs` (extrait) ; le reste du moteur par `rg`. `wide.json` /
`mobile.json` (les tables du catalogue) NON comparés ligne à ligne au TypeScript : je m'appuie sur le test de parité qui dit le faire.

## 2. Constats A / A-bureau

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée | coût |
|---|---|---|---|---|---|
| 1 | `ACC/settings/still_watching.rs:35` (et `:16-22`, `:24-32`, `:159-186`) | La vue lit le document `still-watching` par `PrefRead` et cherche `enabled` / `afterMs` / `countdownMs` à la RACINE, avec ses propres défauts (allumé, 5 400 000, 10 000) et ses propres listes de choix ; elle réécrit le document entier par `PrefWrite`. Or `PrefRead` rend la forme du serveur `{ stored, settings: {…} }` (`CORE/accounts/pref_shapes.rs:60-66`, route `apps/backend/src/routes/preferences.stillWatching.ts:47-50`). **Défaut probable** : l'écran montre toujours les défauts, et l'écriture (`{stored, settings, enabled}` sans `afterMs` à la racine) est refusée par le schéma de la route — exactement le défaut que `reco_rows.rs:29-32` raconte avoir corrigé pour `reco`. | **DOUBLON** de `CORE/playback/intents/still_watching.rs:42` (`StillWatchingChoices`), `:45` (`StillWatchingSettings`), `:59` (`SetStillWatching { patch }`) ; listes et défauts `CORE/playback/still_watching/settings.rs:36-43`. Mêmes valeurs ; le moteur, lui, gère l'enveloppe, la copie locale et l'évènement. | Rien à écrire dans core : brancher les trois intentions. | petit |
| 2 | `ACC/settings/octave_appearance.rs:34` | « Liquid Glass dans Octave » : clé absente → la valeur de Tentacle ; « true »/« false » sinon. | **DOUBLON à TROIS voix** : `CORE/octave/mode/settings.rs:98` (absent → Tentacle, tout autre texte → coupé) ; `KIT/glass/setting.rs:44-49` (absent → ALLUMÉ quel que soit Tentacle — c'est LUI qui pose le verre). Verre de Tentacle coupé + clé absente : l'interrupteur des Réglages dit « coupé », Octave est en verre. | `CORE/octave/mode/settings.rs` : une seule règle, lue par `DeviceSettingsTold.liquid_glass` (`octave/door/device_settings.rs:110`) ; trancher laquelle (voir § 6, écart E2). | petit |
| 3 | `ACC/settings/octave_appearance.rs:17-31` et `:56` | Thème d'Octave : clé `tentacle_octave_theme`, liste `same/light/dark`, défaut `same`, écrite par `device::set` sans le moteur. | DOUBLON de `CORE/octave/mode/mod.rs:32` et `settings.rs:89` (`sanitize_octave_theme`) — même chose ; l'écriture existe au moteur (`DeviceSettingsAsk.set`, `octave/door/device_settings.rs:95-102`). | Passer par l'intention des réglages d'appareil d'Octave. | petit |
| 4 | `ACC/settings/octave_startup.rs:13-36` | « Au démarrage, ouvrir » : clé, trois choix, défaut `last` (clé retirée), écrits par la vue. | DOUBLON de `CORE/octave/mode/mod.rs:26` et `startup.rs:14` (`parse_octave_startup`) — même chose. | Idem n° 3. | petit |
| 5 | `ACC/settings/device_rows.rs:21-23`, `:81`, `:17-18`, `:109-111`, `:123` | Aperçus au survol : allumés sauf « 0 » ; la vue écrit toujours « 1 » ou « 0 » ; délais `500/800/1200/2000`, défaut 800, valeur hors liste → 800. | DOUBLON de `CORE/discovery/trailer_preview_settings.rs:13-14`, `:25-27` (`flag_of` : « 0 » ET « false » coupent, après `trim`) et `:30-36` (délai par `profile_timing`). Presque la même chose (écart E4). Le moteur LIT ces clés mais n'offre aucune intention pour les ÉCRIRE ni pour dire la liste des choix. | `CORE/discovery/trailer_preview_settings.rs` : `TrailerPreviewSettings { choices, set }` (la TV n'offre que 800/1200/2000 : la liste dépend du profil). | petit |
| 6 | `ACC/settings/device_rows.rs:28-32` et `:64` | Économie de données : clé `tentacle_data_saver`, `on`/`off`, tout le reste → `auto` ; la vue écrit « auto » en clair. | Partiel : `CORE/accounts/settings_catalog/data_saver.rs:7` (clé) et `:11` (`resolve_data_saver`) ; pas de lecture/écriture par intention. | même module : `DataSaver { get, set }`. | petit |
| 7 | `ACC/settings/appearance.rs:34-40`, `:45`, `:47-57`, `:60-69`, `:72-76` (+ la coquille, `tentacle-gpui-shell/src/lib.rs:167-173`, hors zone) | Thème : clé `tentacle_theme_mode`, `light/dark/auto`, inconnu → sombre, « auto » suit le système. Deux copies de la règle dans le bureau (vue et coquille), pures et testées. | **non** (aucune trace de `tentacle_theme_mode` dans `core/`). | `CORE/accounts/` (réglages d'appareil) : `sanitize_theme_mode`, `resolve_scheme` — le mobile a la même clé et la même règle (`apps/mobile/src/theme/themeMode.ts:20-37`). | petit |
| 8 | `KIT/glass/setting.rs:53-61` (employé par `ACC/settings/device_rows.rs:90-104`) | « Liquid Glass » : allumé d'office si capable ; un « coupé » d'avant oublié UNE fois (marque `tentacle_liquid_glass_default_on`). | non. | **A-bureau** : pure (`decide`) et testée dans le kit ; jumelle de `apps/web/src/theme/liquidGlass.ts:36-39`. Si la TV et le mobile (mêmes clés, § 4) passent au moteur, la règle y monte. | — |
| 9 | `ACC/settings/rows.rs:14-16` (appliqué `:142`) | La ligne « Délai avant l'aperçu » n'existe que si les aperçus sont allumés : une CONDITION D'EXISTENCE du catalogue décidée dans la vue (et la recherche, elle, la trouve toujours). | non (le catalogue du moteur ne connaît pas cette condition ; côté web c'est le composant `TrailerPreviewSetting` qui la cache). | `CORE/accounts/settings_here.rs` : le moteur lit la clé lui-même (il sait déjà la lire, n° 5) et retire la ligne. | petit |
| 10 | `ACC/settings/catalog.rs:22` | `downloads: !profile_session` : « le hors ligne appartient au compte de l'appareil » décidé dans les FAITS que la vue envoie. | A ? — le moteur reçoit déjà `profile_session` (`catalog.rs:34`) et porte la règle du propriétaire du hors ligne ailleurs ; doute : je n'ai pas lu `offline/` pour dire où. | `settings_here.rs` › `context_of` : dériver `downloads` au moteur. | petit |
| 11 | `ACC/settings/rows.rs:154-165` | Une ligne HORS catalogue (« Ne plus m'informer des mises à jour ») ajoutée dans le groupe qui contient `clearCache`. | non. | **A-bureau** : règle de bureau (mise à jour de l'app), dans la vue, non testée ; absente de la recherche. | — |
| 12 | `ACC/settings/reco_rows.rs:18-26`, `:43-48`, `:51-68`, `:130`, `:171` | Recommandations : défauts de chaque clé (tout allumé, équilibre 70), dépliage de l'enveloppe `{stored, settings}`, « lire avant d'écrire » fait par la vue, retrait de `vigieAvailable`, anti-rebond de 300 ms avant l'écriture du curseur. | non (aucun `explorationBalance` dans `core/` ; les défauts ne sont qu'au serveur, `apps/backend/src/routes/preferences.reco.ts:30-38`). | `CORE/discovery/` (ou `accounts/`) : `RecoSettings` / `SetRecoSetting { key, value }`, sur le modèle de `SetStillWatching`. | moyen |
| 13 | `ACC/settings/hero_rows.rs:36-41` et `:53` | Sources du bandeau offertes : lecture de la fonction `library.heroRecoKinds` et filtre (« par genre seulement si servi, la valeur en vigueur toujours lisible »). | DOUBLON de `CORE/library/home/hero.rs:115` (`hero_modes_offered`) et `hero_door.rs:135` (`offered`) — même règle. | Lire `offered` du moteur. | petit |
| 14 | `ACC/settings/hero_rows.rs:138-155` (et `:91-114`) | Écrire UN champ de la mise en page = relire toute la mise en page, la recomposer, l'écrire entière : l'orchestration « lire avant d'écrire » est dans la vue ; défauts `resume` (`:48`) et `normal` (`home_rows.rs:13`). | Partiel : défaut `normal` à `CORE/library/home/prefs.rs:113` ; pas d'intention « un champ ». | `CORE/library/home/prefs.rs` : `HomeLayoutPatch { key, value }`. | petit |
| 15 | `ACC/settings/passages.rs:25`, `:154`, `:165-166` | Délai d'un saut automatique borné à 0–15 s au pas de 0,5 ; une valeur du compte au-delà est MONTRÉE à 15. | Le moteur borne à 30 s : `CORE/playback/segments/settings.rs:123` (`SEGMENT_AUTO_DELAY_MAX_MS`). Le 15 est une borne d'ÉCRAN, aussi en dur dans le web (`apps/web/src/components/settings/SegmentDelaySlider.tsx:18`), nulle part partagée. | `CORE/playback/segments/settings.rs` : `SEGMENT_AUTO_DELAY_OFFERED_MAX_MS` + pas, rendus avec `PlaybackPrefsView`. | petit |
| 16 | `ACC/settings/passages.rs:202-249` | Retouche d'un réglage de lecture : JSON modifié par chemin dans la vue, état optimiste, anti-rebond de 350 ms, « seule la dernière retouche s'écrit » (`playback_writes`). | non (le moteur n'a que `PlaybackWrite { settings }` entier). | `CORE/accounts/playback_prefs.rs` : `PlaybackPatch { path, value }`, le regroupement au moteur. | petit |
| 17 | `ACC/settings/up_next.rs:18` et `:98-99` ; `passages.rs:153` | Décompte 1–60 s, défaut 10 s ; délai par défaut 5 s. | DOUBLON de `CORE/playback/segments/settings.rs:126-129` et `:122` — mêmes valeurs. | Les rendre avec `PlaybackPrefsView` (bornes), au lieu de les redire. | petit |
| 18 | `ACC/settings/before_end.rs:177`, `:101-103` ; `before_end_fields.rs:22-24`, `:27-33` | Règle « avant la fin » nouvelle : première bibliothèque, `seconds`, 30 ; on ne vide jamais les cibles d'une règle ; valeur usuelle au changement d'unité (30 s / 98 %) ; pas de 5 s et de 1 %. | Bornes seulement (`NEXT_BEFORE_END_*`, `BEFORE_END_MAX_RULES`, lues du moteur) ; les défauts et les pas : non. Pur et testé dans la vue (`before_end_fields.rs:131-153`). | `CORE/playback/segments/` à côté de `resolve_before_end`. | petit |
| 19 | `ACC/settings/library_tracks.rs:17-32` et `:66-73` | Les 38 langues proposées et les 4 modes de sous-titres, en dur ; les bibliothèques musicales et de playlists filtrées dans la vue (D-15). | A ? — une liste de langues existe à `CORE/playback/tracks/languages.rs:47`, je n'ai pas vérifié qu'elle est la même ni dans le même ordre ; le filtre : non. | `CORE/accounts/library_prefs.rs` : `LibraryPrefChoices` (langues, modes, bibliothèques réglables). | petit |
| 20 | `ACC/settings/password.rs:36-39` | Mot de passe : 6 caractères au moins, confirmation identique. | non (seulement `apps/web/src/components/preferences/ChangePasswordSection.tsx:36`). | `CORE/accounts/account_actions.rs` : refus `password_too_short` par `ChangePassword`. | petit |
| 21 | `ACC/settings/own_pin.rs:45`, `:92`, `:195` ; `family_locked.rs:105` | Code PIN = 4 chiffres, en dur quatre fois. | DOUBLON de `CORE/family/limits.rs:27` (`FAMILY_PIN_LENGTH = 4`) — même valeur. | Lire la constante (elle est déjà rendue : `family/answers.rs`). | petit |
| 22 | `ACC/settings/family_card.rs:15-16`, `:212`, `:215` | « x / 6 profils · y / 3 invités » : plafonds en dur. | Le moteur connaît le plafond EN VIGUEUR réglé par l'administration : `CORE/family/client/types.rs:148-150` (`max_profiles()`, fonction `family.profilesLimit`). Limite admin ≠ 6 : le bureau écrit « / 6 » à tort (le web aussi : `apps/web/src/family/page/FamilySection.tsx:165`). | Lire `max_profiles()` par `ServerFamily.reading`. | petit |
| 23 | `ACC/settings/guest_dialog.rs:19`, `:21`, `:64-66` | Huit couleurs, prénom de 20 caractères, nettoyage `trim` + coupe. | DOUBLON de `CORE/family/contract.rs:15`, `limits.rs:35`, `rules/names.rs:49` — le moteur nettoie davantage (`js_trim` après un premier nettoyage) : pas tout à fait la même chose. | Lire les couleurs et le nom nettoyé du moteur. | petit |
| 24 | `ACC/settings/family_gestures.rs:67-71` ; `family_roles.rs:29-32` et `:47` ; `family_rights.rs:16-30` ; `family_view.rs:58-60` et `:79` | Quel geste paraît sous quel profil : la vue croise la lecture du moteur (`reading.actions`, `role_actions`) avec le JSON BRUT du serveur (`kind`, `parent`, `personalSession`, `managing`, présence de `parental` ou de `guestRights`). | Partiel : `ServerProfileReading` dit une part ; le reste est recomposé ici, sans essai. | `CORE/family/server/` : compléter la lecture (bouton PIN, contrôle parental, bibliothèques, droit affiché, « session gère »). | moyen |
| 25 | `ACC/settings/libraries_dialog.rs:41-47`, `:69-75`, `:105-111`, `:238-240` | Brouillon des bibliothèques d'un profil : « toutes » ou une liste, au moins une, rien à envoyer s'il n'a pas changé, liste du serveur réduite à ce qui est permis. | non (seulement `apps/web/src/family/page/familyLibrariesModel.ts`). Non testé ici. | `CORE/family/rules/`. | petit |
| 26 | `ACC/settings/parental/mod.rs:134-137` ; `parental/tags.rs:13` | Plage proposée d'office « tous les jours 8 h – 21 h » ; six suggestions d'étiquettes (le web : trente). | A ? — le reste du contrôle parental vient bien de `parental_model` (moteur) ; ces deux valeurs non. | `CORE/family/` › `parental_model`. | petit |
| 27 | `ACC/settings/invite_dialog.rs:49` | Anti-rebond de 300 ms avant la requête `candidates`. | non. | A ? (anti-rebond d'une requête) : `CORE/family/` ou reste dans le kit comme règle commune. | petit |
| 28 | `ACC/settings/device_actions.rs:80-88`, `:103`, `:112-116` | Supprimer le compte : refus d'office pour un administrateur décidé sur `is_admin` de la session ; un refus reconnu par `code.contains("forbidden") \|\| contains("403")` ; la déconnexion enchaînée par la vue. | non. | `CORE/accounts/account_actions.rs` : `DeleteAccount` refuse avec un code fermé et ferme la session lui-même. | petit |
| 29 | `ACC/settings/device_actions.rs:67-72` | « Vider le cache » = `engine::invalidate_all` (les réponses gardées par la vue). La référence (`clearLocalCache`, `KEPT_ON_CACHE_CLEAR`) vide le STOCKAGE sauf une liste gardée. | A ? — je n'ai pas lu ce que `invalidate_all` vide au moteur. | `CORE/accounts/account_actions.rs` : `ClearLocalCache`. | petit |
| 30 | `SOC/notifications/mod.rs:27` (boucle `:171-180`) et `:29` | La cloche se relit toutes les 30 s (minuterie dans la vue), 20 lignes, deux périodes. | non (le moteur répond à `NotificationsCenter`, il ne sonde pas). | `CORE/community/notifications.rs` : un guet au moteur + un évènement `NotificationsChanged` ; la TV et le mobile n'auront sinon ni période ni non-lus à jour. | petit |
| 31 | `SOC/notifications/destination.rs:10-13` et `:18-20` | Quelle ligne attend le moteur au clic ; quelle ligne « mène quelque part » (le chevron) : route connue ou cible `title` ; une page d'extension : jamais de chevron. | La résolution est au moteur (`CORE/extensions/notification_target.rs`) ; « mène-t-elle quelque part » : non. Non testé ici. | `CORE/community/notification_view.rs` : `NotificationRow.has_destination` / `resolve_at_click`. | petit |
| 32 | `SOC/stats/sections/records.rs:103`, `:112`, `:126`, `:140` ; `languages.rs:15`, `:38`, `:90`, `:163` ; `distributions.rs:92-94`, `:108-109`, `:124-126`, `:152`, `:165` ; `taste/signals.rs:52` ; `taste.rs:29` ; `stats/sections.rs:154-166`, `:169-172` | Les SEUILS et CALCULS des statistiques faits dans la vue, sur le JSON brut du serveur : record montré à partir de 60 s (journée, séance), d'une suite de 2 jours ; « autres » sous 1 % retiré ; version dominante = première part la plus forte ; base « VF/VO » redite si l'écart ≥ 60 s ; parts films/séries/animés recalculées sur leur somme ; décennies en part du total ; animés dits à partir de 5 % ; deux raisons au plus ; source « mesuré / estimé / mixte » ; « peu d'historique » sous 7 200 s. | non : `CORE/community/stats_view/` porte la mise en forme (`format.rs`), le rythme, les badges, l'axe, la page — pas ces règles. Elles sont aujourd'hui dans les COMPOSANTS du web (`apps/web/src/components/stats/RecordsGrid.tsx:43,51,70`, `StatsLanguages.tsx:9,97`, `StatsOverview.tsx:8`, `TasteSection.tsx:44`), pas dans `shared`. Aucun essai ici. | `CORE/community/stats_view/page.rs` : étendre `StatsPage` (records, origines, écoute, répartition, écrans, signaux) pour que la vue ne lise plus `raw`. | moyen |
| 33 | `SOC/stats/mod.rs:23` et `:47-51` ; `:131-138` ; `stats/share.rs:59-67` et `:104-112` | Périodes `30d/year/all`, défaut `all` ; « Partager » offert si `hasHistory` ET droit de partage ; choisir une période d'un lien actif l'écrit aussitôt. | non (le droit vient du moteur, `ShareAccess` ; la combinaison non). | `CORE/community/stats.rs` / `share.rs`. | petit |
| 34 | `SOC/stats/share_link.rs:12-15` | L'adresse publique copiée = adresse du serveur de la SESSION + `/share/<jeton>`. | A ? — si la session parle au serveur par son adresse locale, le lien copié est local ; je n'ai pas lu `shareListUrl` côté TypeScript pour dire ce qu'il prend. | `CORE/community/share.rs` : l'adresse rendue avec le lien. | petit |
| 35 | `SOC/stats/mod.rs:70-85` | Le fuseau de l'appareil : lien `/etc/localtime`, sinon `Etc/GMT±h`, sinon « UTC » dès que le décalage n'est pas en heures entières (Inde, +5 h 30) — et toujours ce repli sous Windows. | non. | **A-bureau** (adaptateur + règle de repli), dans la vue, sans essai ; à sortir dans le kit (`device`) avec ses essais. | — |
| 36 | `ACC/help/about_updates.rs:14-50` | Ce que « À propos » dit de la mise à jour (prépare, travaille, mots de l'état). | non. | **A-bureau** : pure et testée (`:130-170`). | — |
| 37 | `ACC/settings/page.rs:21` | Le catalogue gardé 30 s. | A ? — fraîcheur d'un cache de vue, pas une règle métier. | reste (kit). | — |

Compte : **32 A** (dont 6 « A ? » : n° 10, 19, 26, 27, 29, 34) — 29 petits, 3 moyens (n° 12, 24, 32), 0 gros ; **4 A-bureau** (n° 8, 11,
35, 36) ; le n° 37 reste (cache de vue). Neuf des A sont des DOUBLONS d'une règle que `core/` a déjà (n° 1, 2, 3, 4, 5, 13, 17, 21, 23).

## 3. Appels hors de la porte

| fichier:ligne | ce qu'il fait | classe |
|---|---|---|
| `SOC/stats/mod.rs:71` | `std::fs::read_link("/etc/localtime")` : le fuseau IANA | C, avec une règle de repli (n° 35) |
| `ACC/help/licenses.rs:16` | `include_str!("licenses.tsv")` à la compilation | C |
| `ACC/settings/device_rows.rs:22,28,64,81,109,123` ; `appearance.rs:52,74` ; `octave_appearance.rs:25,35,56` ; `octave_startup.rs:22,32,34` | `kit::device::get/set/remove` : le stockage de l'app lu et écrit SANS le moteur | A (n° 2 à 7) |
| `KIT/glass/setting.rs:67-72,75,96,116,124` (hors zone, appelé par mes lignes) | idem pour les clés du verre | A-bureau (n° 8) |
| `SOC/stats/share_link.rs:65`, `ACC/help/guide_steps.rs:48`, `credits.rs:80`, `licenses.rs:132` | `cx.open_url` | C |
| `SOC/stats/share_link.rs:129` | presse-papiers | C |
| `tentacle_client::{parental_model::*, guest_parental_none, profile_color_stops, stats_watch_time, stats_percent, nice_axis, analyze_rhythm, civil_time}` appelés en direct (`settings/parental/*.rs`, `family_card.rs:64`, `stats/sections/{records.rs:20,distributions.rs:19,activity.rs:46,rhythm.rs:42}`, `help/mod.rs:33`) | règles PURES du moteur par la façade, sans `ask` | conforme (c'est le moteur qui décide) |

Aucun `reqwest`, aucune socket, aucun `tentacle_core::` direct dans la zone. Lecture de fonctions du serveur par clé en dur, mais par le
registre du moteur (`session::features`) : `SOC/notifications/mod.rs:118-125` (`community.notifications`), `SOC/stats/mod.rs:56-63`
(`community.stats`), `ACC/settings/hero_rows.rs:36-41` (`library.heroRecoKinds`, doublon n° 13).

## 4. Clés de stockage — la table des réglages « Cet appareil »

| clé | bureau : où, format, défaut | défini dans core/ ? | TypeScript : même clé, même format, même défaut ? |
|---|---|---|---|
| `tentacle_data_saver` | `device_rows.rs:13,28-32,64` — `auto`/`on`/`off`, inconnu → `auto` ; écrit « auto » en clair | clé + règle : `accounts/settings_catalog/data_saver.rs:7,11` ; pas d'écriture | oui (`apps/web/src/offline/dataSaver.ts:17`, `apps/mobile/src/offline/dataSaverStore.ts:22,28`). Écart d'écriture bénin : le mobile RETIRE la clé pour `auto` (`dataSaverStore.ts:44`), le bureau l'écrit. |
| `tentacle_trailer_previews` | `device_rows.rs:14,22,81` — « 1 »/« 0 », allumé sauf « 0 » ; écrit toujours | `discovery/trailer_preview_settings.rs:13,25-27` (lit ; « false » coupe aussi) | oui (`apps/web/src/trailerPreview/previewSettings.ts:16,20`, `deviceFlag.ts:23`). Le web retire la clé au défaut (`deviceFlag.ts:36`), le bureau écrit « 1 ». |
| `tentacle_trailer_preview_delay` | `device_rows.rs:15,17-18,109-111,123` — millisecondes en texte, `500/800/1200/2000`, défaut 800 | `discovery/trailer_preview_settings.rs:14,30-36` (lit) | oui (`previewSettings.ts:31`, `packages/shared/src/trailers/preview/previewDelay.ts:20,24,31-36`). La TV n'offre pas 500 (`packages/tv-core/src/cards/trailerPreviewTv.ts:55-57`). Le web retire la clé au défaut. |
| `tentacle_theme_mode` | `appearance.rs:45,34-40,52-56,74` — `light`/`dark`/`auto`, inconnu ou absent → sombre | **non** | oui (`apps/web/src/theme/colorScheme.ts:31`, `packages/theme/src/schemes/index.ts:48-52`, `apps/mobile/src/theme/themeMode.ts:20,33-37`) : même format, même défaut sombre. |
| `tentacle_liquid_glass` | `KIT/glass/setting.rs:20,53-61,116,124` — « true »/« false », absent → allumé si capable | **non** | oui (`apps/web/src/theme/liquidGlass.ts:18,39` : absent → capable ; `apps/mobile/src/theme/liquidGlass.ts:17,71` : absent → allumé ; `apps/tv/src/redesign/glass/liquidGlassMode.tsx:18`, format non relu). |
| `tentacle_liquid_glass_default_on` | `KIT/glass/setting.rs:22,68-73` — marque « 1 » | **non** | oui (`apps/web/src/theme/liquidGlass.ts:20,36`). |
| `tentacle_octave_liquid_glass` | lue `octave_appearance.rs:35-39` (absent → Tentacle) ; posée et appliquée par `KIT/glass/setting.rs:24,44-49,96` (absent → allumé) | `octave/mode/mod.rs:34`, `settings.rs:98` (absent → Tentacle) | clé et format oui ; DÉFAUT en désaccord dans le TypeScript lui-même : `packages/shared/src/octave/octaveDeviceSettings.ts:23-25` (absent → Tentacle) contre `apps/web/src/theme/octaveAppearance.ts:27-30` (absent → allumé). Voir E2. |
| `tentacle_octave_theme` | `octave_appearance.rs:17,24-31,56` — `same`/`light`/`dark`, défaut `same` | `octave/mode/mod.rs:32`, `settings.rs:89` | oui (`packages/shared/src/octave/octaveDeviceSettings.ts:12-18`). |
| `tentacle_octave_startup` | `octave_startup.rs:13,21-36` — `last`/`octave`/`tentacle`, `last` = clé retirée | `octave/mode/mod.rs:26`, `startup.rs:14` | oui (`packages/shared/src/octave/mode/octaveStorageKeys.ts:10`, `apps/web/src/music/octave/mode/octaveStartupStore.ts:12`). |
| `tentacle_language` | écrite par `ACC/auth/language.rs:26` (zone d'un autre agent ; appelée par `settings/language.rs:87`) — code de langue ; puis `PrefWrite { document: "language" }` | document du compte : `accounts/pref_shapes.rs:93-107` ; la clé d'appareil : non vue dans core | oui (`apps/web/src/main.tsx:86,146`, `apps/tv/src/App.tsx:248`, mobile `LanguageChoiceRow.tsx:30`). |

Réglages « Compte » de la zone — tous par une intention, mais souvent la mauvaise (générique) : mode de lecture et passages
(`PlaybackPrefsIntent`, bien) ; « Vous regardez encore ? » (`PrefRead/PrefWrite` brut au lieu de l'intention dédiée : n° 1) ;
recommandations (`PrefRead/PrefWrite` brut : n° 12) ; bandeau, taille des cartes (`RemoteHomeIntent::HomeLayout/HomeLayoutSave`) ;
rangées de l'accueil (`HomeRowsIntent`, bien) ; pistes par bibliothèque (`LibraryPrefsIntent`, bien) ; langue (`PrefWrite`) ; Famille
(`FamilyServerIntent::ServerCall` par nom de route, `DirectFamilyIntent`) ; comptes liés, appareils, mot de passe, suppression
(`AccountActionIntent`). Les rappels masquables (`hints`) ne sont PAS touchés par la zone (aucun `Hints`/`SetHint` dans `settings/`,
`help/`, `notifications/`, `stats/`).

## 5. B et C — une ligne par module

- `ACC/settings/{page,rail,group,controls,segmented,select,check_box,setting_parts,playback_mini,library_card,own_pin_line}.rs` : présentation.
- `ACC/settings/up_next_preview.rs` : présentation (un décompte d'APERÇU, 1,2 s de pause, pas celui du lecteur ; `caption_key` testé).
- `ACC/settings/up_next.rs` › `CustomMode` (`:22-36`) : quel repli s'ouvre — présentation, pure et testée.
- `ACC/settings/{docs,catalog (hors n° 10),playback_rows,home_rows_editor,linked_rows,security_rows,family_direct*,family_rows}.rs` : adaptateurs vers les intentions, la décision est au moteur.
- `ACC/settings/family_card.rs` › `short_date` (`:32-41`) : formatage, mais TOUJOURS jj/mm/aaaa, même en anglais — à l'inverse de `security_rows.rs:15-17` qui passe par la règle du moteur (`when`). Présentation, incohérente.
- `ACC/help/{mod,about,credits,licenses}.rs` : présentation + C (liens, données de licences).
- `ACC/help/{guide,guide_status,guide_steps}.rs` : présentation ; la STRUCTURE du guide vient du moteur (`DiscoveryRecoIntent::TrailerGuide`, `DiscoveryTrailersIntent::TrailerReadiness`).
- `ACC/text.rs`, `paint.rs`, `KIT/settings_slot.rs` : présentation / plomberie.
- `SOC/notifications/{panel,row,parts,visual,confirm}.rs` : présentation (ton, icône, titre, « il y a » : déjà tranchés par le moteur).
- `SOC/stats/{never,share_parts}.rs`, `sections/{lists,persona,people,period_empty,about,rhythm,activity}.rs` : présentation (le rythme et l'axe viennent du moteur).

## 6. Rust ≠ TypeScript

Le CATALOGUE : il est bien au moteur, recopié du TypeScript en données (`CORE/accounts/settings_catalog/wide.json`, `mobile.json`, tirées
de `wideSettingsSections.ts`, `settingsSections.ts`, `settingsControls.ts`, `wideSettingsEquivalents.ts` — `data.rs:1-8`), tenu par
`core/parity/accounts/settingsCatalog.cases.json` (tables entières, vues par contexte, recherche, portées, anciennes adresses). Le bureau
le LIT (`AccountsIntent::Here`), recherche comprise. Rien à redire sur l'origine ; deux réserves : la condition n° 9 et la ligne n° 11.

| écart | Rust | TypeScript | ce que l'utilisateur verrait |
|---|---|---|---|
| E1 | `ACC/settings/still_watching.rs:35-41` lit à la racine | `apps/backend/src/routes/preferences.stillWatching.ts:47-50` rend `{ stored, settings }` ; `CORE/accounts/pref_shapes.rs:60-66` idem | Bureau : « Vous regardez encore ? » toujours aux défauts, bascule sans effet durable (probable, non exécuté). Écart vue ↔ moteur, pas moteur ↔ TS. |
| E2 | `CORE/octave/mode/settings.rs:98` : clé absente → valeur de Tentacle | `packages/shared/src/octave/octaveDeviceSettings.ts:23-25` : idem ; mais `apps/web/src/theme/octaveAppearance.ts:27-30` : absente → ALLUMÉ (la règle qu'applique `KIT/glass/setting.rs:44-49`) | Verre de Tentacle coupé, rien choisi pour Octave : le web et le kit du bureau allument Octave, le moteur (et le mobile par shared) le coupent. core et shared sont d'accord entre eux, mais ce n'est PAS ce que le web fait. |
| E3 | `CORE/octave/mode/settings.rs:98-100` : toute valeur autre que « true » → coupé | `ACC/settings/octave_appearance.rs:35-39` : seule « false » coupe, le reste → Tentacle | Une valeur abîmée : interrupteur et moteur en désaccord. Marginal. |
| E4 | `CORE/discovery/trailer_preview_settings.rs:25-27` : « 0 » et « false » coupent (après `trim`), tout le reste allume | `apps/web/src/trailerPreview/deviceFlag.ts:23` : « 1 » allume, « 0 » coupe, le reste → défaut | Une clé à « false » : coupé au moteur, allumé sur le web et dans la ligne du bureau (`device_rows.rs:22`). Marginal. |
| E5 | `CORE/playback/segments/settings.rs:123` : 30 000 ms | `packages/shared/src/playback/playbackSettings.ts:117` : 30 000 — égal ; l'écran borne à 15 s des deux côtés (`passages.rs:25`, `SegmentDelaySlider.tsx:18`) | Aucun écart Rust/TS ; mais la borne d'écran n'est écrite que dans deux vues. |
| E6 | `ACC/settings/family_card.rs:15-16` et `apps/web/…/FamilySection.tsx:165` : 6 en dur | `CORE/family/client/types.rs:148-150` et `packages/shared/src/family/familyRules.ts:96-100` : limite de l'administration | Limite réglée à autre chose que 6 : la phrase de capacité ment sur le web ET le bureau ; la règle (refus d'ajout) est juste. |
| E7 | `SOC/notifications/destination.rs:18-20` : une page d'extension n'a jamais de chevron | `packages/shared/src/notifications/notificationDestination.ts:74-81` : chevron si la page existe (extensions installées) | Bureau : pas de chevron sur une notification qui ouvre pourtant une page d'extension. |

Valeurs vérifiées ÉGALES entre `core/` et le TypeScript : délais d'aperçu (500/800/1200/2000, défaut 800) ; « Vous regardez encore ? »
(choix, défauts, bornes : `settings.rs:36-48` ↔ `stillWatchingSettings.ts:28-40`) ; `HERO_MODES` (`hero.rs:94` ↔ `heroModes.ts:25`) ;
limites de la Famille (6, 3, 20, 4) ; décompte suivant 1–60 s.

Règles de la zone que `core/` porte SANS cas de parité trouvé : `CORE/accounts/playback_prefs.rs` (`detect_preset`, `preset_settings` —
aucun fichier de `core/parity/` ne les nomme) ; `CORE/accounts/settings_here.rs` et `settings_scope.rs` (le modèle « ici » et la portée
RÉELLE : essais Rust seulement) ; `CORE/discovery/trailer_preview_settings.rs` › `flag_of` (essais Rust ; d'où E4) ;
`CORE/community/notification_center.rs` (regroupement par période : les cas `notification-{ago,text,unread,visual}` existent, pas le
groupement) ; `CORE/accounts/pref_shapes.rs` (formes en direct : essais Rust). Avec parité : catalogue, `dataSaver`, `hints`,
`stillWatching.{choices,settings}`, `octave/mode`, `stats-{axis,badges,format,rhythm}`, `trailerGuide`, `parseTrailerPreviewDelay`.

## 7. Ce qui ne passe par aucune règle testée

Essais présents dans la zone : `settings/{appearance,up_next,up_next_preview,before_end_fields,security_rows}.rs`,
`help/{mod,about_updates,licenses}.rs`. **Aucun essai** dans `SOC/notifications/` ni dans `SOC/stats/`.

Décisions sans essai : la lecture et l'écriture de « Vous regardez encore ? » (n° 1) ; le verre d'Octave vu par les Réglages (n° 2) ;
les clés d'aperçu et d'économie de données (n° 5, 6) ; la condition de la ligne du délai (n° 9) ; `downloads: !profile_session`
(n° 10) ; les défauts et l'écriture des recommandations (n° 12) ; les sources du bandeau offertes (n° 13) ; la retouche avec
anti-rebond des réglages de lecture (n° 16) ; le filtre des bibliothèques musicales (n° 19) ; le mot de passe (n° 20) ; tous les gestes
de la Famille (n° 22 à 25) ; la suppression du compte (n° 28) ; le sondage de la cloche et la destination d'une ligne (n° 30, 31) ;
tous les seuils des statistiques (n° 32, 33) ; le fuseau de l'appareil (n° 35) ; l'adresse du lien de partage (n° 34).
