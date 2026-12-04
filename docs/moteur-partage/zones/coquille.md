# Zone « coquille » — `apps/desktop/crates/tentacle-gpui-shell` (fenêtre, barre, navigation, démarrage, profil, stockage)

Audit en lecture seule (rg, lectures), aucun cargo, aucune écriture dans le dépôt. Chemins depuis W.
Abréviation : `S/` = `apps/desktop/crates/tentacle-gpui-shell/src/`, `C/` = `core/crates/tentacle-core/src/`.

Verdict en une phrase : la coquille est PROPRE sur l'essentiel (la barre passe par `NavBarIntent`, la session par
`SessionIntent`, aucun `reqwest` ni socket de données dans la zone), mais elle porte encore neuf décisions qu'une TV ou
un mobile devraient réécrire — la COMPOSITION de la barre (moteur + pages d'extension), ce que la barre offre hors
ligne, la séquence de démarrage et ses réglages (délai, langue, thème), la liste des clés secrètes.

## 1. Couverture

**Lus en entier** : `lib.rs`, `app.rs`, `engine_boot.rs`, `host.rs`, `store.rs`, `secure.rs`, `exit.rs`, `menus.rs`,
`navigate.rs`, `page_host.rs`, `route_progress.rs`, `not_found.rs`, `top_nav.rs`, `nav_tabs.rs`, `nav_overflow.rs`,
`nav_menu.rs`, `nav_places.rs`, `nav_focus.rs`, `more_rules.rs`, `more_pages.rs`, `more_actions.rs`, `more_panel.rs`,
`bar_editor.rs`, `bar_editor_rows.rs`, `launch/profile/mod.rs`, `profile_import/{plan,mod,previous,offline}.rs`.
Hors coquille, pour comparer : `C/library/nav_bar/mod.rs` (entier), `C/library/nav_bar/rules.rs` (1-110),
`apps/desktop/crates/tentacle-gpui-kit/src/route/guards.rs`, `…/kit/src/layers.rs` (1-45),
`apps/web/src/components/nav/useNavDestinations.ts`, `navLayout.ts` (1-81), `apps/web/src/hooks/useNavBarLayout.ts`,
`usePinnedNav.ts` (1-80).

**Lus en partie** : `vault.rs` (30-160 / 184), `launch/mod.rs` (1-170 / 190), `launch/profile/rule.rs` (1-120 / 236),
`transition.rs` (1-110 / 157), `platform.rs` (1-130 / 159), `witness.rs` (1-80 / 225), `debug/mod.rs` (1-60),
`debug/state.rs` (76-116, 222-256), `gallery.rs` (1-30), `journal.rs` (1-40), `bench/mod.rs` (1-30).

**Parcourus par `rg` seulement** (constantes, clés, `Intent`, minuteries, fichiers, sockets) : `launch/profile/{backup,
dirs,lock,probe}.rs`, `profile_import/{files,local_storage}.rs`, `profile_import/leveldb/*`, `nav_clock.rs`, `marker.rs`,
`scrollbar.rs`, `parts.rs`, `background_windows.rs`, `glass/*`, `gallery_controls.rs`, le reste de `debug/` et de
`bench/`, tous les fichiers de tests (`*_tests.rs`, `tests.rs`).

**Non lus** (autres agents) : `update/`, `update_ui/`, `offline_*.rs`, `avatar_offline.rs`, `account_*.rs`,
`octave_switch.rs`, `queue_ring.rs`, `migration_screen.rs`. **Non lus faute de temps** :
`packages/shared/src/settingsCatalog/`, `packages/tv-core/src/nav/` (rail par profil : seulement constaté que le moteur
a `C/accounts/rail/` et le cas de parité `core/parity/accounts/rail.cases.json`), `apps/web/src/**/lazyPages.ts`,
`apps/web/src/components/nav/NavMorePanel.tsx` et `TopNav.tsx` (seulement `rg` des conditions).

## 2. Constats A / A-bureau

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée dans core/ | coût |
|----|---------------|---------------|-------------------|------------------------|------|
| A1 | `S/top_nav.rs:174` (+ `S/more_pages.rs:73`, `S/bar_editor.rs:30`) | La barre affichée = la barre du moteur PUIS les pages d'extension « dans la barre », toujours À LA FIN ; l'éditeur (`entries`) ne connaît pas les pages d'extension : ni ordre, ni retrait depuis « Personnaliser ». La fusion des deux moitiés est faite dans la vue. | À MOITIÉ : `C/library/nav_bar/mod.rs:146` (base, listes, bibliothèques) et `C/extensions/pages/nav.rs:149` (épingle d'une page) sont deux intentions séparées, jamais ordonnées ensemble. Le web les ordonne ensemble (`apps/web/src/components/nav/useNavDestinations.ts:156-158`). | `C/library/nav_bar` : `view()` reçoit les entrées d'extension (clé `plugin-<id>:<path>`) dans `defaults`, `NavBarView.bar` les porte, `NavBarOrder` les garde | moyen |
| A2 | `S/nav_menu.rs:147`, `:162`, `:169`, `:187`, `:190` ; `S/top_nav.rs:168-176`, `:209`, `:290` | Ce que la barre OFFRE : hors ligne → ni recherche, ni Watch Together, ni cloche, ni « Plus », onglets du hors ligne ; cloche seulement si `community.notifications` ; Octave et Watch Together si une zone les fournit (`bar::available`). Trois sources lues et combinées dans la vue. | Non comme règle : le registre des fonctions existe (`C/community/features.rs:8`), l'état hors ligne aussi (`C/connectivity/monitor.rs`), mais pas « les actions de la barre selon l'état ». Le web l'écrit dans `apps/web/src/components/nav/TopNav.tsx:64,97,105,106`. | `C/library/nav_bar` : un champ `actions` (ou `NavBarView.offered`) calculé par le moteur d'après connectivité + fonctions + séance | moyen |
| A3 | `S/bar_editor.rs:30` | L'éditeur recalcule « tout ce qui peut entrer dans la barre » et son ordre par défaut (base, listes, bibliothèques `watchable`). | DOUBLON de `C/library/nav_bar/mod.rs:184` (`every_key`) — même contenu, même ordre ; mais le moteur ne le REND pas (`NavBarView` n'a que `bar`, `libraries`, `lists`). | `NavBarView.entries` (clé, genre, épinglée) rendu par le moteur | petit |
| A4 | `S/top_nav.rs:25` | « A ? » — `CORE = ["home", "recommendations"]` : c'est la vue qui dit au moteur quelles destinations de base existent. Doute : c'est un paramètre voulu de l'intention (`core`), mais chaque plateforme l'écrira à sa main. | Non (le moteur le reçoit, `C/library/nav_bar/mod.rs:30`) | table par `Platform` dans `C/library/nav_bar` | petit |
| A5 | `S/engine_boot.rs:60` (séquence `:69`, `:70`, `:74`) | Le DÉMARRAGE du moteur vu de l'app : `Configure` → `Restore` → `Features`, dans cet ordre, les refus avalés, écrit dans la coquille. | En partie : `C/door/mod.rs:45` (`boot` → `session::boot`) fait le démarrage interne ; l'enchaînement des trois intentions n'existe pas côté moteur. | `SessionIntent::Boot { language, … }` → `{ session, features }` dans `C/session/mod.rs` | petit |
| A6 | `S/engine_boot.rs:65` | Le délai d'une requête : 12 000 ms, choisi par la coquille (le moteur vaut 30 000 d'office). | Le défaut seul : `C/net/policy.rs:19` (`DEFAULT_REQUEST_TIMEOUT_MS = 30_000`). La règle « 12 s là où le hors ligne existe » est écrite côté TS dans `apps/web/src/main.tsx:153`. | `C/net/policy.rs` : le délai par `Platform` (`DeviceInfo.platform`), plus de valeur passée par l'hôte | petit |
| A7 | `S/engine_boot.rs:107` (lecture `:108`) | La langue de l'interface au premier lancement : `tentacle_language` sinon le FRANÇAIS (défaut du kit). Le commentaire `:103-106` dit que la langue du compte ne se relit pas — faux depuis `apps/desktop/crates/tentacle-gpui-accounts/src/auth/account_language.rs:23` qui la relit. | Non (le moteur reçoit la langue par `Configure`, `C/session/mod.rs:98`). | `C/text` ou `C/session` : `initial_language(stored, system_locale)` — l'hôte ne prête que la locale du système | petit |
| A8 | `S/lib.rs:167` (lecture `S/lib.rs:162`) | « A ? » — Le thème : `tentacle_theme_mode` → `light` / `dark` / `auto`, défaut sombre, `auto` résolu UNE fois au lancement. Doute : le thème est de la présentation, mais la clé, ses valeurs et son défaut traversent (web, mobile). Pur et testé ici. | Non | `C/accounts/device_prefs.rs` (réglage d'appareil) ou rester A-bureau | petit |
| A9 | `S/secure.rs:22` | Quelles clés du stockage sont des SECRETS (4 : `tentacle_token`, `tentacle_credentials`, `tentacle_account_session`, `tentacle_admin_token`) : décidé par l'hôte, le moteur écrit tout par `store`. | Non — le moteur ne nomme pas ses secrets (`C/session/store.rs:26-35` ne dit que « au coffre » en commentaire). | `C/session/store.rs` : `pub const SECRET_KEYS`, ou mieux le moteur écrit lui-même ces clés par `services.vault` | petit |
| B1 | `S/host.rs:106` | A-bureau (adaptateur qui porte une RÈGLE) : le tri de texte prêté au moteur est `PlainCollator` (`apps/desktop/crates/tentacle-client/src/bridge/collate.rs:34`) : comparaison par point de code après minuscules, accents NON pliés. Le contrat du moteur dit « à l'identique d'`Intl.Collator` » (`C/host/collation.rs:1-8`). Testé ? non vérifié. | Sans objet (service d'hôte par conception) | reste hôte : un vrai tri (ICU4X ou `NSString compare:` / `CompareStringEx`) | moyen |
| B2 | `S/exit.rs:53` | A-bureau, NON testé : la sortie attend les derniers rapports de lecture 2 500 ms au plus (sondage 15 ms) — Linux SEULEMENT ; macOS et Windows font `cx.quit()` sans attente (`S/exit.rs:28`). | Non | hors core ; règle pure à extraire (`leave_when(has_last_words, elapsed)`) et à jouer sur les trois systèmes | petit |
| B3 | `S/more_rules.rs:36`, `:48` | A-bureau, pur, testé : `nudge` (monter/descendre d'un cran) et `moved` (glisser) calculent le nouvel ordre AVANT `NavBarOrder`. `nudge` = `apps/web/src/components/nav/navLayout.ts:51`, même règle. | Non (`C/library/nav_bar/rules.rs` a `reorder_pinned`, `append_pinned`, pas `nudge`) | optionnel : `rules.rs`, à côté de `reorder_pinned` | petit |
| B4 | `S/nav_overflow.rs:16`, `:25` | A-bureau, pur, testé : « priorité + » — les 2 premiers onglets restent toujours, les autres passent dans « Plus » selon la largeur (`fit_count`). Même constante que `apps/web/src/components/nav/usePriorityOverflow.ts:21`. | Non | reste bureau | — |
| B5 | `S/nav_tabs.rs:13` | A-bureau, NON testé : la table clé de barre → adresse (`/`, `/recommendations`, `/watchlist`, `/favorites`, `/library/<id>`) et l'onglet actif à l'ÉGALITÉ stricte (`S/top_nav.rs:182`) — le web le prend par préfixe (`useNavDestinations.ts:195-198`). | Non | reste bureau ; un essai | petit |
| B6 | `S/nav_menu.rs:97` | A-bureau, NON testé : ⌘K et « / » n'ouvrent pas la recherche dans `/watch/` ni `/octave`. | Non | reste bureau ; un essai | petit |
| B7 | `S/profile_import/plan.rs:18`, `:134` | A-bureau, pur, testé (`plan_tests.rs`, 7 essais) : la reprise du profil. Deux doublons à surveiller : `SESSION_KEYS` (15 clés) recopie les clés du moteur (`C/session/store.rs:26-37`, `C/session/impersonation.rs:26-28`, `C/family/profile_session.rs:18-19`) — une clé de session de plus dans le moteur ne serait pas reprise EN BLOC ; `version_of` refait `C/library/whats_new/select.rs:18` (`is_newer_version`) sans ôter un « v » de tête. | Clés : oui, éparses. Version : DOUBLON de `C/library/whats_new/select.rs:18`, pas la même lecture. | `C/session/store.rs` : `pub const SESSION_KEYS` que la coquille importe (elle dépend déjà de `tentacle-core`) | petit |
| B8 | `S/launch/profile/rule.rs:1`, `S/launch/profile/backup.rs:34`, `S/launch/profile/lock.rs:15`, `S/vault.rs:65`, `S/launch/mod.rs:110` | A-bureau, purs et testés (`rule_tests.rs` 10 essais, `backup_tests.rs` 6) : quel profil ouvre ce lancement, verrou d'instance (code 5), sauvegarde des bases (5 gardées, code 6), où vit le coffre. `PROFILE_ENTRIES` (`--fresh`) n'efface ni `tentacle-local.db` ni `downloads/`. | Sans objet | reste bureau | — |
| B9 | `S/navigate.rs:27`, `:32` ; `S/transition.rs:20-30` | A-bureau / B, testés : tenue de la page quittée (données 1 000 ms, images 300 ms, garde 1 500 ms), remplacement d'un coup pour le lecteur et la même section. Valeurs = `apps/web/src/components/routeTransition/pageSettled.ts:21-25`, `RouteExit.tsx:26` ; seul écart : 3 images calmes exigées ici (`transition.rs:28`), aucune sur le web. | Non | reste bureau | — |

**Hors de ma zone, à faire confirmer par l'agent des comptes** (réponses aux questions posées) :

- **L'ordre des portes du démarrage n'est NI dans la coquille NI dans le moteur.** La coquille ne fait qu'empiler des
  calques par rang (`kit/src/layers.rs:14-19` ; `S/lib.rs:137-138`). L'enchaînement « connexion / Qui regarde ? →
  nouveautés → invitation d'avatar » est écrit dans `tentacle-gpui-accounts` :
  `apps/desktop/crates/tentacle-gpui-accounts/src/whats_new/mod.rs:61` (`waits_on`) et
  `…/avatars/invite.rs:19` (`!crate::whats_new::decided(cx)`). Le moteur décide chaque porte SÉPARÉMENT
  (`C/library/whats_new/door.rs`, `C/accounts/avatars/invite.rs:44`), jamais leur ordre. Classe A, coût moyen, place :
  un registre des recouvrements du démarrage dans `C/accounts/` (le mobile a le sien en TS, `apps/mobile/src/startup/`).
- **La table des routes et des gardes est dans les zones**, pas dans le moteur : la coquille ne fait que rejouer les
  gardes (`S/lib.rs:118`, `S/navigate.rs:41` ; mécanisme `kit/src/route/guards.rs:16`, quatre redirections au plus).
  Qui ouvre `/admin` : `apps/desktop/crates/tentacle-gpui-admin/src/lib.rs:62` (`is_admin` ET fonction
  `account.administration`), `/support` : `…/admin/src/lib.rs:69` ; aussi `tentacle-gpui-social/src/stats/mod.rs:56`,
  `tentacle-gpui-browse/src/share/mod.rs:33`, `S/offline_mode.rs:70`, `tentacle-gpui-accounts/src/guard.rs:18`. Les
  FAITS viennent du moteur (session, registre des fonctions) ; la règle « cette adresse → cette redirection » est écrite
  cinq fois dans des crates de vue. Classe A, coût moyen.

## 3. Appels hors de la porte

Aucun `reqwest`, aucune socket de DONNÉES, aucun appel HTTP dans la zone auditée (les seuls `reqwest` de la crate sont
dans `update/` et `avatar_offline.rs`, hors zone).

| fichier:ligne | ce qu'il fait | classe |
|---|---|---|
| `S/host.rs:13` | `tentacle_core::host::{DeviceInfo, Platform}` : des TYPES, pour dire l'identité de l'appareil (`Desktop`, « Tentacle TV - Desktop », `S/host.rs:24`) | C |
| `S/launch/profile/mod.rs:18` | `tentacle_core::offline::engine::{profile_merge, schema::SCHEMA_VERSION}` : lit le palier de `tentacle-local.db` (`:84`) AVANT que le moteur n'existe, pour décider de la sauvegarde (`:132-139`) | A-bureau (la décision, pure, est dans `backup.rs`) ; l'accès direct est justifié (pas de moteur à cet instant) |
| `S/profile_import/offline.rs:17` | `profile_merge::{storage_root, candidate_items, merge}` (`:35`, `:69`, `:87`) : fusion des titres gardés de la 1.50 d'avant, fichiers déplacés ici | A-bureau ; la fusion elle-même est dans le moteur |
| `S/store.rs:22`, `:80` | lit et réécrit `tentacle-store.json` (remplacement atomique, 0600) | C |
| `S/vault.rs:98` (+ Trousseau `:107-136`) | `tentacle-vault.json` 0600, ou Trousseau `tv.tentacle.desktop` (`:31`) | C |
| `S/host.rs:93` | lit le fichier de session d'un banc (`TENTACLE_BENCH_SESSION`) et pose ses clés dans le stockage | C (banc) |
| `S/profile_import/previous.rs:25`, `:53`, `:59` ; `S/profile_import/local_storage.rs` ; `leveldb/*` | lit le `localStorage` d'Electron (LevelDB, lecture seule), le stockage et le coffre de la 1.50 d'avant ; copie `tentacle-core.db` et `avatars/` | C / A-bureau |
| `S/launch/profile/lock.rs:48`, `backup.rs:106-177`, `probe.rs:60-71` | verrou `tentacle-profile.lock`, `backups/`, sonde de l'app installée (`pgrep`, `SingletonLock`) | C |
| `S/launch/mod.rs:124-126` | `--fresh` : efface les entrées du profil | C |
| `S/journal.rs:72-75` | `logs/tentacle-gpui.log` | C |
| `S/bench/mod.rs:19` | `TcpListener` sur `127.0.0.1:<TENTACLE_BENCH_PORT>` : le canal de banc | C (banc, jamais sans la variable) |
| `S/debug/capture.rs:95`, `S/debug/screen.rs:112`, `S/debug/memory/linux.rs:105-155` | `spectacle`, `kscreen-doctor`, `nvidia-smi`, `/proc`, `/sys` : diagnostic du menu de débogage | C (essai seulement) |
| `S/engine_boot.rs:36` | donne au moteur le chemin de `tentacle-core.db` (`databasePath`) | C |
| `S/witness.rs:45`, `:68` | page témoin `/dev/temoin` : `LibraryIntent::RemoteData`, `RemoteCards` — PAR la porte | conforme |
| `S/top_nav.rs:50`, `:149` ; `S/bar_editor.rs:177-187` | `NavBarIntent::{NavBar, NavBarPin, NavBarOrder, NavBarReset}` — PAR la porte | conforme |
| `S/more_pages.rs:25`, `:99` | actions NOMMÉES `extensions::PinPage`, `extensions::Warm` (aucune dépendance vers la zone) | conforme (la zone des extensions passe au moteur) |

## 4. Clés de stockage

Format du stockage : `tentacle-store.json` = UN objet JSON plat `{ "clé": "valeur texte" }` (`S/store.rs:22-25`),
relu une fois au démarrage, réécrit en entier à chaque changement. Aucune « clé préchargée » : tout le fichier est en
mémoire. Le coffre en fichier a le même format (`S/vault.rs:98`).

| clé | fichier:ligne | format | lue / écrite par | TypeScript : même clé, même format ? |
|---|---|---|---|---|
| `tentacle_language` | `S/engine_boot.rs:108` | `fr` / `en` (tout ce qui commence par `fr` = français, sinon anglais) | LUE par la coquille ; écrite par `tentacle-gpui-accounts` (`auth/language.rs:26`, `auth/account_language.rs:47`) ; le moteur ne connaît pas la clé | Oui : `apps/web/src/main.tsx:86`, `apps/mobile/src/storage/RNStorageAdapter.ts:17`. Défaut DIFFÉRENT (§ 6, E4) |
| `tentacle_theme_mode` | `S/lib.rs:162` | `light` / `dark` / `auto` | LUE par la coquille ; le moteur ne la connaît pas | Oui : `apps/web/src/theme/colorScheme.ts:31`, valeurs `packages/theme/src/schemes/index.ts:23`, même défaut (sombre) |
| `tentacle_token`, `tentacle_credentials`, `tentacle_account_session`, `tentacle_admin_token` | `S/secure.rs:23-26` | opaques ; la coquille ne fait que les ROUTER vers le coffre | écrites et lues par le MOTEUR (`C/session/store.rs:26,35`, `C/family/profile_session.rs:19`, `C/session/impersonation.rs:28`) | Oui pour les noms. Liste des secrets : mobile 3 clés (`RNStorageAdapter.ts:94`), bureau 4 ; web : tout en `localStorage` (`apps/web/src/lib/impersonation.ts`) |
| `tentacle_server_url`, `tentacle_token`, `tentacle_user` | `S/host.rs:41`, `:44`, `:47` | adresse ; jeton ; objet JSON du compte en texte | ÉCRITES par la coquille pour un BANC seulement (`TENTACLE_BENCH_SESSION`) ; sinon le moteur (`C/session/store.rs:26-28`) | Oui (clés historiques du web) |
| toute clé `tentacle_*` d'une session de banc | `S/host.rs:50` | telle quelle | écrite par la coquille (banc) | sans objet |
| les 15 `SESSION_KEYS` : `tentacle_server_url`, `tentacle_token`, `tentacle_user`, `tentacle_device_id`, `tentacle_device_id_jf`, `tentacle_direct_session`, `tentacle_last_session_mode`, `tentacle_credentials`, `tentacle_account_session`, `tentacle_profile_session`, `tentacle_admin_token`, `tentacle_admin_user`, `tentacle_impersonation`, `tentacle_jellyfin_token`, `tentacle_jellyfin_url` | `S/profile_import/plan.rs:19-33` | recopiées TELLES QUELLES du `localStorage` d'Electron (ou effacées, sauf la graine `:36`) | écrites UNE fois par la coquille (reprise), ensuite par le moteur | Oui par construction (valeurs du web d'Electron) ; `tentacle_last_session_mode` et `tentacle_direct_session` n'existent dans AUCUN fichier TS (clés du moteur seul) ; `tentacle_jellyfin_*` : héritées, que le moteur efface (`C/session/store.rs:37`) |
| toute autre clé `tentacle_*` d'Electron (réglages, `tentacle_nav_bar`, `tentacle_pinned_nav`, `tentacle_profile_launch_stay`…) | `S/profile_import/plan.rs:108`, `:189-201` | telle quelle, 512 Kio au plus (`:49`), seulement si absente ici | écrite une fois par la coquille | Oui par construction |
| exclues de la reprise : `tentacle_query_cache_v1`, `tentacle_octave_art_known`, `tentacle_test`, `tentacle_tests`, `tentacle_probe`, `tentacle_debug_*`, `tentacle_downloads_root` | `S/profile_import/plan.rs:109`, `:122-127` | — | jamais écrites par la reprise | clés du web (`packages/api-client/src/persist/queryPersister.ts`, `apps/web/src/music/octave/components/artworkKnown.ts`) |
| `tentacle_whats_new_seen` | `S/profile_import/plan.rs:45` (écrite `:154`) | version `1.43.0` ; jamais un recul ; `1.49.0` si Electron trouvé sans valeur (`:47`) | écrite par la coquille à la reprise ; ensuite par le MOTEUR (`C/library/whats_new/door.rs:28`) | Oui : `apps/web/src/whatsNew/whatsNewStorage.ts:2`, même forme |
| `tentacle_profile_import` | `S/profile_import/plan.rs:15` (écrite `S/profile_import/mod.rs:46`, `:94`) | JSON `{ v:1, at:<ms>, from:[…], electron:"absent|read|unreadable", session:"kept|previous|electron|none", keys, failed, titles }` ou `{ v:1, at, skipped:"fresh" }` | coquille seule | Non (clé du bureau GPUI) |
| `tentacle_downloads_root` | `S/profile_import/offline.rs:23` (lue `:32`, écrite `:37`) | chemin absolu | coquille (reprise) et `tentacle-gpui-offline` (`settings::ROOT_KEY`) ; le moteur ne la lit pas (commentaire seul, `C/offline/engine/profile_merge.rs:113`) | Non (Electron la gardait dans sa base, `settings.storage_root`) |
| `tentacle_debug_bouton_pos`, `tentacle_debug_panel_pos` | `S/debug/state.rs:12-13` | JSON `{ "x": n, "y": n }` | coquille (menu de débogage) | Mêmes NOMS dans `apps/web/src/dev/DebugButton.tsx:27`, `PlayerDebugPanel.tsx:70` ; format non comparé (outil de développement, jamais repris) |
| `tentacle_debug_panel_size` | `S/debug/state.rs:14` | JSON `{ "w": n, "h": n }` | coquille | Même nom (`PlayerDebugPanel.tsx:72`), format non comparé |
| `tentacle_debug_onglet` | `S/debug/state.rs:15` | `diagnostic` ou autre | coquille | Même nom (`PlayerDebugPanel.tsx:39`) |
| `tentacle_debug_sections_pliees` | `S/debug/state.rs:16` | tableau JSON de noms | coquille | Même nom (`apps/web/src/dev/debugMenu/DebugDiagnosticView.tsx:8`) |
| `tentacle_debug_epingle`, `tentacle_debug_badge_hdr` | `S/debug/state.rs:19`, `S/debug/badge.rs:13` | `1` / `0` | coquille | Non trouvées dans le TS |
| `tentacle_nav_bar`, `tentacle_pinned_nav` | — (jamais touchées par la coquille) | `{ order, hidden }` ; `{ watchlist, favorites, pluginsUnpinned, … }` | MOTEUR seul (`C/library/nav_bar/rules.rs:14-15`, `C/extensions/pages/nav.rs`) | Oui : `apps/web/src/hooks/useNavBarLayout.ts:14`, `usePinnedNav.ts:4`, mêmes champs |

Fichiers du profil (pas des clés) : `tentacle-store.json`, `tentacle-vault.json`, `tentacle-core.db` (moteur),
`tentacle-local.db` (hors ligne), `tentacle-profile.lock`, `backups/opened.json`, `logs/tentacle-gpui.log`,
`cache/images/`, `avatars/`. Hors zone mais vue : `tentacle_app_last_run` (`S/update/fresh.rs:19`).

## 5. B et C — une ligne par module

- `app.rs` : présentation (racine, calques, bandeau des feux, cache de vue).
- `page_host.rs`, `scrollbar.rs`, `parts.rs`, `marker.rs`, `nav_places.rs`, `nav_focus.rs`, `not_found.rs`,
  `route_progress.rs` (barre après 300 ms), `transition.rs` : présentation.
- `more_panel.rs`, `more_actions.rs`, `bar_editor_rows.rs` : présentation (les gestes passent au moteur).
- `more_rules.rs` › `COMPACT_ABOVE`, `library_columns`, `library_icon`, `pin_label_key` ; `nav_tabs.rs` ›
  `sheltered_icon` : présentation (l'icône d'un type de bibliothèque est écrite deux fois, `more_rules.rs:23` et
  `nav_tabs.rs:78`).
- `nav_clock.rs` : mesure de banc.
- `menus.rs` : adaptateur (barre de menus de macOS, raccourcis ; F11 sous Linux, testé).
- `platform.rs` : adaptateur (lissage du texte, pilote Vulkan du paquet, « réduire les animations » relu toutes les 2 s,
  icône du Dock).
- `background_windows.rs`, `glass/*` : adaptateur (fenêtre de banc sous Windows, verre natif de macOS ; seuils de ton
  0,28 / 0,18 testés, budget de 8 surfaces).
- `store.rs`, `vault.rs`, `secure.rs` (hors la liste des secrets, A9), `journal.rs` : adaptateur.
- `launch/` : adaptateur + règles A-bureau pures (B8).
- `profile_import/` : adaptateur (LevelDB, Snappy, fichiers) + règles A-bureau pures (B7).
- `host.rs` : adaptateur (hors le tri, B1).
- `exit.rs` : adaptateur (hors l'attente, B2).
- `witness.rs`, `gallery.rs`, `gallery_controls.rs`, `debug/`, `bench/` : outils de développement et de banc.

## 6. Rust ≠ TypeScript

Règles de la zone qui existent des deux côtés : la disposition de la barre du haut.
`C/library/nav_bar/rules.rs` contre `apps/web/src/components/nav/navLayout.ts` : `apply_order` (`rules.rs:47` / `:31`),
`reorder_pinned` (`:59` / `:45`), `append_pinned` (`:65` / `:61`), `with_hidden` (`:72` / `:66`), `parse_layout`
(`:31` / `:72`) disent LA MÊME CHOSE. Les écarts sont autour :

| n° | core/ | TypeScript | ce qui diffère | ce que l'utilisateur verrait |
|----|-------|------------|----------------|------------------------------|
| E1 | `C/library/nav_bar/mod.rs:207-210` (`reset` : n'écrit que `tentacle_nav_bar`) | `apps/web/src/components/nav/useNavDestinations.ts:172-177` (`bar.reset()` PUIS désépingle Ma liste et Mes favoris, PUIS `resetPluginNav()`) | Le moteur ne remet pas `tentacle_pinned_nav` | « Réinitialiser » : sur le bureau GPUI, Ma liste et Mes favoris épinglés RESTENT dans la barre, et une page d'extension retirée n'y revient pas ; sur le web, la barre d'origine |
| E2 | `C/library/nav_bar/mod.rs:146-156` (défauts : base, listes, bibliothèques) et `:201` (`reorder_pinned(every_key…)`) | `useNavDestinations.ts:148-158` (les pages d'extension épinglables sont des entrées ORDONNÉES comme les autres) | Les extensions ne sont pas dans l'ordre du moteur ; `NavBarOrder` réécrit `order` sans les clés `plugin-…` | Une page d'extension est toujours le DERNIER onglet et n'apparaît pas dans « Personnaliser la barre » ; un ordre repris d'Electron qui la plaçait ailleurs est perdu au premier réordonnancement |
| E3 | `C/library/nav_bar/mod.rs:208` (écrit `{"order":[],"hidden":[]}`) | `apps/web/src/hooks/useNavBarLayout.ts:34` (efface la clé quand tout est vide) | Forme de l'état vide | Rien (les deux lectures sont tolérantes) |
| E4 | rien dans le moteur ; `S/engine_boot.rs:107-110` + défaut du kit `apps/desktop/crates/tentacle-gpui-kit/src/i18n/mod.rs:57-63` (français) | `apps/web/src/main.tsx:86` → `packages/shared/src/i18n/index.ts:72-82` (`detectLanguage` : la langue du système, anglais si elle n'est pas française) | Défaut sans `tentacle_language` | Sur un système en anglais, premier lancement : le bureau GPUI s'ouvre en français, le web et le mobile en anglais |
| E5 | `C/net/policy.rs:19` (30 000) ; le bureau passe 12 000 (`S/engine_boot.rs:65`) | `apps/web/src/main.tsx:153` (`if (isDesktop) setRequestTimeoutMs(12_000)`, 30 s sinon) | Mêmes valeurs, mais la règle « bureau = 12 s » vit dans la coquille | Rien aujourd'hui ; un mobile sur le moteur prendrait 30 s sauf à le réécrire |
| E6 | `S/secure.rs:22-27` (4 clés) | `apps/mobile/src/storage/RNStorageAdapter.ts:94` (3 clés, sans `tentacle_admin_token`) | La liste des secrets est par hôte | Rien de visible ; sur un mobile, un jeton d'administrateur mis de côté resterait en clair |
| E7 | `S/host.rs:106` (`PlainCollator`, point de code) | tri par `Intl.Collator` / `localeCompare` partout en TS (contrat `C/host/collation.rs:1-8`) | Accents et casse | Tout tri alphabétique fait par le moteur (lettres, groupes, listes locales) : « Écran » après « Zorro » sur le bureau, à sa place ailleurs |

**Sans aucun cas de parité** : `core/parity/library/` ne contient AUCUN cas pour la barre (`nav_bar` : ni
`apply_order`, ni `reorder_pinned`, ni la vue) — l'égalité avec `navLayout.ts` ne tient que par relecture. Rien non plus
pour les nouveautés sous `core/parity/library/` (non cherché ailleurs). `core/parity/session/` n'a que
`normalize_server_url` et `rapid_codes` : la restauration de session et les clés reprises n'ont aucun cas.

## 7. Ce qui ne passe par aucune règle testée

- `S/engine_boot.rs:60-79` : la séquence de démarrage et ses refus avalés ; `:107` la langue de l'appareil.
- `S/top_nav.rs:168-183` : composition des onglets (hors ligne, extensions à la suite, onglet actif à l'égalité).
- `S/nav_tabs.rs:13` (`tab_entries`) et `:41` (`split`) : aucun essai (seul `sheltered_icon` en a un).
- `S/nav_menu.rs:95-131` (recherche : exclusions, repli sur `/search`) et `:145-212` (actions de la barre).
- `S/bar_editor.rs:30` (`entries`) et `:63-76` (partage épinglées / étagère).
- `S/more_pages.rs:73` (`bar_tabs` : rien hors ligne).
- `S/exit.rs:53-70` : l'attente de 2 500 ms, et le fait que macOS et Windows n'attendent rien.
- `S/lib.rs:102-118` : l'ordre « routes d'avant → route de banc → route de reprise après mise à jour → gardes ».
- `S/host.rs:79-108` : l'ordre « session de banc → reprise du profil → moteur » (la reprise elle-même est testée).
- `S/navigate.rs:39-113` (`follow_route`) : la machine tenue / remplacement n'est testée que par `swaps` et
  `SettleState` ; le cas « nouvelle arrivée pendant la tenue » (`:94`) n'a pas d'essai.
- Hors zone, signalé : les gardes de route des zones et l'ordre des portes du démarrage (§ 2, fin).
