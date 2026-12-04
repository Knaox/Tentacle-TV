# Inventaire des règles TypeScript face au moteur Rust

Relevé du 04/12/2026 sur `…/Tentacle-TV/.claude/worktrees/v4k-coeur-0eea55` (HEAD `47181a2f2`), en lecture seule.
Base commune du clone Rust : `0660079d1` (12/11/2026).

## 0. Méthode, chiffres, et trois faits à savoir d'abord

**Méthode.** Chaque module TypeScript hors essais, hors `i18n/`, hors `index.ts` (1 192 modules) a été croisé avec
le moteur par un script (pas à la main) :

- **R — repris** : son chemin est dans `core/tools/retired/*.json` (96 règles, 12 fichiers d'axe) ;
- **P — pendant dans `core/`, hors registre** : un fichier de `core/crates/tentacle-core/src` CITE son nom
  (`<module>.ts` dans un commentaire `//!`, l'usage du moteur) ou porte son nom en snake_case ;
- **B — pendant dans le bureau seulement** : même recherche dans `apps/desktop/crates/` ;
- **A — absent** : ni l'un ni l'autre. Pour les manques qui comptent, une seconde recherche par CONCEPT
  (expression régulière dite à chaque ligne) a été faite dans `core/` et `apps/desktop/crates/`.

Limites : un portage sous un autre nom et sans citation sort « A » (corrigé à la main là où le concept a été
trouvé : « A par nom, concept présent ») ; un homonyme sort « P » à tort (`tv-core/remote/intents.ts` ↔
`family/intents.rs` : signalé). Le compte auto est donc un ordre de grandeur, pas une preuve module par module.

| Paquet | Modules | R registre | P pendant `core/` | B bureau seul | A absent |
|---|---|---|---|---|---|
| `packages/shared/src` (hors i18n) | 468 | 40 | 273 | 11 | 144 |
| `packages/tv-core/src` | 213 | 4 | 33 (dont ~5 homonymes) | 7 (dont 5 homonymes) | 169 |
| `packages/offline-core/src` | 110 | 20 | 68 | 1 | 21 |
| `packages/api-client/src` | 401 | 25 | 125 | 6 | 245 (crochets React pour l'essentiel) |
| **Total** | **1 192** | **89** | **499** | **25** | **579** |

Cas de parité : **488 fichiers** `core/parity/<domaine>/*.cases.json` — playback 171, library 73, offline 58,
extensions 44, octave 42, discovery 37, watch_together 14, family 12, admin 10, community 8, accounts 7,
setup 4, text 3, jellyfin 2, session 2, capabilities 1.

**Trois faits qui changent la lecture de tout le reste :**

1. **Le registre dit « supprimé », le dépôt dit « toujours là ».** 74 des 96 règles du registre ont
   `keptFor: null` (« le module ne doit plus exister ») ; **91 des 96 modules existent encore ici** et la TV,
   le mobile et le web les jouent. Dans CE dépôt, toute règle « reprise » vit donc EN DOUBLE aujourd'hui :
   TypeScript pour TV / mobile / web / LG, Rust pour le bureau. Le registre décrit l'état du clone, pas celui-ci.
2. **Rien ne tient plus la parité ici.** `find packages apps -name '*.parity.test.ts'` → 0 fichier ; les 488
   fichiers de cas sont un instantané du 12/11 que seuls les essais Rust relisent. Une règle TypeScript changée
   depuis ne fait échouer AUCUN essai (§ 4 : c'est déjà arrivé).
3. **Le pont n'est pas dans ce dépôt.** `packages/core` (porte typée, types générés) et `packages/core-native`
   (module React Native) que cite `core/README.md` n'existent pas ici (`ls` : absents) ; ni `apps/tv` ni
   `apps/mobile` ne dépendent du moteur. Avant toute règle, c'est le premier bloc à rapporter (§ 6).

## 1. Table par dossier de règles

Colonne « Compte auto » : R/P/B/A du script. « Employé par » : nombre de fichiers de l'app qui importent une
VALEUR (fonction, constante) définie dans le dossier, d'après les `import { … } from "@tentacle-tv/…"` ;
« (types) » : seulement des types ; « via » : un autre paquet l'importe (la TV passe surtout par `tv-core` et
`api-client`).

### `packages/shared/src`

| Dossier | Fichiers | Ce qu'il décide | État face au moteur (R registre · P pendant hors registre · B bureau seul · A absent) | Compte auto R/P/B/A | Cas de parité | Employé par (fichiers qui importent une VALEUR) |
|---|---|---|---|---|---|---|
| `(racine)` | 6 | constantes, adresses (`serverConnection`), identité Jellyfin | R `serverConnection` → `connect.identify` ; P `session/validate.rs`, `session/discovery/` | 1/5/0/0 | session 2 | TV 19 · mobile 20 · web 33 · LG 1 ; via tv-core, api-client, offline-core |
| `accountAbilities` | 1 | contrat de ce que le compte peut régler | P `accounts/settings_abilities.rs` (nom différent) | 0/0/0/1 | — | web (types) ; via api-client |
| `accountAccess` | 3 | accès suspendu / hors plage : règle et écran | P `accounts/access/{rule,view}.rs` | 0/3/0/0 | accounts/access | TV 2 · mobile 2 · web 3 ; via api-client |
| `adminAttention` | 2 | « À régler » / « Recommandations » du tableau de bord | P `admin/attention/` | 0/2/0/0 | admin/attention, jellyfinAdvice | web 2 |
| `adminInvites` | 1 | invitations de l'administration | P `admin/invites.rs`, `invites_page/` | 0/1/0/0 | — | web 6 |
| `adminSessions` | 7 | sessions de l'admin : état, transcodage, commandes | P `admin/session_rules/`, `sessions.rs` (`delivery`, `listening` : concept présent, non cités) | 0/5/0/2 | admin/sessions | mobile 7 · web 8 ; via api-client |
| `avatars` | 3 | catalogue de la troupe, invitation unique | P `accounts/avatars/{catalog,invite}.rs` | 0/3/0/0 | accounts/avatars | TV (types) · mobile 6 · web 7 ; via tv-core |
| `brandIntro` | 15 | ouverture du démarrage : courbes, caméra, partition du son, quand partir | **A** (rg `brandIntro|boot_?intro|intro_(camera…)|bootSound` : seulement des clés de réglages) | 0/0/0/15 | — | TV 2 · mobile 4 |
| `connectivity` | 1 | les trois cas « plus de serveur » et leur message | R `library.connectivityCase/Notice` ; `library/health/connectivity.rs` | 1/0/0/0 | library/connectivity-* 3 | TV 3 · mobile 2 · web 4 · LG 1 ; via api-client |
| `data` | 1 | licences des médias (données) | P (données citées) | 0/1/0/0 | — | mobile 1 · web 1 |
| `databaseMigration` | 2 | vue de la migration MariaDB → SQLite | P `library/health/migration.rs` | 0/2/0/0 | library/database-migration | TV 1 · mobile 1 · web 3 ; via api-client |
| `extras` | 7 | bonus de la fiche : plan, libellés, tuiles | R `ficheExtras` → `library.ficheExtrasPlan` ; P `library/detail/{extras,extra_labels,item_extras}.rs` ; B `catalogExtras` ; A `extraEntries`, `ficheExtraTiles`, `extrasSeasonNames` (noms non cités ; `gpui-detail/media/extras.rs` joue les tuiles) | 1/2/1/3 | library/fiche-extras-plan, local-extras-to-fetch | TV 1 · mobile 1 · web 3 ; via api-client |
| `family` | 33 | contrat, routes, règles, droits, PIN, parental, « Qui regarde ? » | P `family/` (30/33 cités : `rules/`, `routes/`, `rights.rs`, `picker*.rs`, `parental*.rs`, `pin_entry.rs`…) ; A `familyTvContract`, `familyBodies`, `familyLibraries` | 0/30/0/3 | family 12 | TV 15 · mobile 43 · web 55 ; via tv-core, api-client, offline-core |
| `firstRun` | 4 | premier lancement : catalogue des invites, ordre, remise à zéro | **A** `firstRunFlow/Catalog/Plan` (rg `firstRun|first_run` : rien) ; P `promptsReset` → `family/prompts_reset.rs` | 0/1/0/3 | — | mobile 3 · web 3 |
| `help` | 5 | rappels masquables, guide des bandes-annonces | R `dismissibleHints` → `accounts.hints`, `trailerHint` → `discovery.shouldShowTrailerHint` ; P `trailerGuide` → `discovery/guide.rs` ; A `packagedHelp`, `remoteAccessGuide` | 2/1/0/2 | accounts/hints, discovery/trailerGuide, shouldShowTrailerHint | mobile (types) · web 21 ; via api-client |
| `hero` | 5 | héros de l'accueil : choix, modes, images | R `heroPick` → `library.heroPick` ; P `library/home/hero.rs`, `remote/hero_slides.rs` (images et source sous d'autres noms) | 1/1/0/3 | library/hero-images, hero-modes, hero-pick | TV 5 · mobile 4 · web 8 ; via tv-core, api-client |
| `home` | 1 | bibliothèque vide | P `library/` (`library-empty`) | 0/1/0/0 | library/library-empty | mobile 1 · web 2 |
| `jellyfinCompat` | 4 | compatibilité de Jellyfin (manifeste, verdict, rapport) | P partiel `admin/compat_view/` ; B `gpui-admin/services/compat.rs` ; règle surtout SERVEUR | 0/0/1/3 | — | web 1 ; via api-client |
| `latestAdditions` | 1 | types des derniers ajouts | P `library/home/latest*.rs` | 0/1/0/0 | library/latest-* 4 | — |
| `library` | 2 | contrats rescan / visibilité des bibliothèques | contrat serveur ; visibilité lue par `offline/rights/offline_hidden.rs` | 0/0/0/2 | — | mobile (types) ; via api-client, offline-core |
| `libraryDelete` | 2 | sélection de suppression | R → `library.deletionSelect/Preview/Run` | 1/1/0/0 | (via porte) | mobile 2 · web 8 ; via api-client |
| `licenses` | 11 | catalogue des licences par plateforme | données ; P partiel `library/detail/license` | 0/2/0/9 | — | TV 1 · mobile 3 · web 2 · LG 1 |
| `metadata` | 1 | métadonnées manquantes | B `gpui-admin/services/setup/` ; A dans core | 0/0/0/1 | — | TV 1 · mobile 1 · web 1 · LG 1 ; via api-client |
| `music` | 23 | contrat musique : types, clés, import, ordre, humeurs, mosaïque | R `musicListOrder` ; P `octave/{keys,import/,library/,lists/}` (13 cités) ; A noms `musicShare`, `shazamLink`, `musicReleases`, `albumNotes`, `musicImportSkip`… (concepts partage/sorties présents : `octave/door/sharing.rs`, `pages/releases.rs`) | 1/13/1/8 | octave 42 (partagé) | mobile 10 · web 16 ; via api-client, offline-core |
| `notices` | 4 | avis : mise à jour du serveur, baisse de qualité | P `app_update/server_notice.rs`, `playback/quality/drop*.rs` ; A `adminKeyHealth` | 0/3/0/1 | playback/quality.dropNotice* | mobile 2 · web 2 ; via api-client |
| `notifications` | 10 | centre de notifications : état, groupes, route, visuel | P `community/notification_*.rs`, `extensions/notification_target.rs` ; A `notificationTap`, `rowSwipe`, `extensionSection` | 0/7/0/3 | community/notification-* 4 | mobile 9 · web 5 ; via api-client |
| `octave` | 87 | Octave : lecteur, file, sources, reprise, listes, pages, sélection, moteur audio | R 12 (`octave.player`, `playerEngine`, `listView`, `shelves`, `musicEvent`) ; P 43 (`octave/{queue,player,lists,selection,twins,pages,mode,playability}`) ; A 31 (détail § 3) | 12/43/1/31 | octave 42 | mobile 98 · web 69 ; via api-client, offline-core |
| `octaveRights` | 1 | contrat des droits musique | P `octave/rights.rs`, `admin/user_sheet/octave_group.rs` (non cité par son nom) | 0/0/0/1 | octave/rights | — ; via api-client |
| `pairing` | 1 | adresse du serveur transmise au jumelage | P `session/pairing.rs` | 0/1/0/0 | — | mobile 2 · web 1 |
| `person` | 3 | fiche personne, filmographie, distribution | P `library/detail/{person,person_page,cast_credits}.rs` | 0/3/0/0 | library/person-facets, person-profile | mobile 4 · web 11 ; via api-client |
| `playback` | 35 | plan de flux, profils de moteur, droits de lecture, passages, « toujours là ? » | R 7 (`playback.overlayFrame`, `openBuiltStream`) ; P 27 (`playback/{plan,device,segments,still_watching,engines}`) ; A `playbackSettingsStore` (concept : `accounts/playback_prefs.rs`) | 7/27/0/1 | playback 171 (domaine) | TV 13 · mobile 12 · web 17 · LG 1 ; via api-client, offline-core |
| `player` | 11 | dérive WT, saut d'intro, baisse de qualité, changement de source, saut transcodé | R 3 ; P `playback/quality/{source_switch,transcode_seek,drop}.rs`, `recovery/{outage_copy,jellyfin_return}.rs`, `tracks/description.rs` ; A `displayModeChoice`, `contentFrameRate` (fréquence d'écran : fonction TV) | 3/6/0/2 | playback/quality.* 20 | TV 8 · mobile 5 · web 5 ; via tv-core, api-client |
| `plugins` | 15 | navigation, récupération côté client, vues déclaratives des extensions | P `extensions/{navigation,views/}`, `octave/client_fetch/` (13/15) ; A `pluginServerRuntime`, `pluginSetup` (serveur) | 0/13/0/2 | extensions 44 | mobile 5 · web 3 ; via api-client |
| `problems` | 14 | problèmes de lecture : classer, décrire, détails | P `playback/problems/` (10/14) ; A `fromError`, `problemJournal`, `problemDiagnostics`, `problemSources` (rg : rien) | 0/10/0/4 | playback/problems.* 7 | mobile 15 · web 13 |
| `quickConnect` | 1 | connexion rapide : routes, codes, refus, lien du QR | P `session/rapid/` (constantes identiques ; lien écrit différent, § 4) | 0/1/0/0 | session/rapid_codes | — |
| `reco` | 1 | types de la page « Pour vous » | P `discovery/reco_*.rs` | 0/1/0/0 | discovery/reco* 5 | TV (types) · mobile (types) · web (types) · LG (types) ; via api-client |
| `remoteAccess` | 7 | accès à distance : plan, verdict, extraits de mandataire, guides | P `admin/remote/plan.rs`, verdict (3/7) ; A `proxySnippets`, `routerGuides`, `checkProtocol` (serveur/admin web) | 0/3/0/4 | admin/remotePlan, remoteVerdict | web 10 |
| `saga` | 3 | saga d'un film | P `library/detail/saga*.rs` (`sagaLabels`, `sagaTypes` non cités) | 0/1/0/2 | — | TV 1 · mobile 2 · web 4 · LG 1 ; via api-client |
| `search` | 12 | recherche : texte, libellés, surbrillance, titres d'extension, saisons à demander | P `library/search/`, `extensions/{titles,title_*,season_pick,search}.rs` (11/12) ; A `searchSuggestions` (B `gpui-browse/library/empty.rs`) | 0/11/0/1 | library/search-* 4, extensions (titres) ~30 | TV 22 · mobile 13 · web 29 · LG 4 ; via tv-core, api-client |
| `segmentPlugins` | 1 | contrat des greffons de passages | B `gpui-admin/services/setup/run.rs` ; P `playback/segments/plugins.rs` | 0/0/1/0 | playback/segments.plugins | web 1 |
| `serverCapabilities` | 1 | liste FERMÉE des capacités | P `capabilities/table.rs` (GÉNÉRÉ de ce fichier, identique : § 5) | 0/1/0/0 | capabilities/resolve | mobile (types) · web 3 ; via api-client |
| `serverHost` | 2 | protocole de l'hôte Windows du serveur | serveur seulement — hors moteur | 0/0/0/2 | — | web 1 |
| `serverLinks` | 2 | liens du serveur, verdict | P `admin/links*.rs` | 0/2/0/0 | admin/serverLinks, linkHostKind | web 2 |
| `serverUpdate` | 3 | mise à jour du serveur : état, commandes | P `admin/server_update/` (`updateCommands`) ; contrat/état non cités | 0/1/0/2 | admin/serverUpdate, updateCommands, serverVersions | web 3 ; via api-client |
| `settingsCatalog` | 8 | catalogue des réglages (mobile/étroit et large) | R `settingsCatalogRules` → `accounts.settingsView` ; P `accounts/settings_catalog/` | 1/7/0/0 | accounts/settingsCatalog, dataSaver | mobile 9 · web 14 ; via api-client |
| `setupWizard` | 9 | assistant d'installation : parcours, aide, liens | P `setup/{flow,help}.rs` (3/9) ; contrats serveur non portés | 0/3/0/6 | setup 4 | mobile 1 · web 10 |
| `subtitles` | 4 | SRT, VTT, balises, assainissement | P `playback/tracks/subtitles/` | 0/4/0/0 | playback/tracks.{srt,vtt,sanitize,subtitleTags} | TV 2 · mobile 1 · web 1 |
| `theme` | 5 | jetons de thème | présentation — B `gpui-kit/theme/` (généré) | 0/1/2/2 | — | TV 1 · mobile 8 |
| `tickets` | 1 | langue d'un message de ticket | A (rg `messageLanguage|message_language` : rien) | 0/0/0/1 | — | mobile 1 |
| `trailers` | 18 | bandes-annonces : catalogue, rang, liste, machine d'aperçu, délai, lecteur | R `previewMachine(Selectors)` → `discovery.previewReduce` ; P `discovery/{trailer_*,preview/}` (10) ; A `trailerChoices`, `trailerSubtitleMemory`, `trailerCodecs`, `previewArbiter`, `previewMachineRules` | 2/10/1/5 | discovery/trailer* ~22, preview* 5 | TV 17 · mobile 6 · web 31 ; via tv-core, api-client |
| `types` | 14 | types d'API (média, WT, sockets, stats) | types — P `jellyfin/models/`, `watch_together/messages.rs` | 0/7/0/7 | — | TV (types) · mobile 6 · web 7 · LG (types) ; via tv-core, api-client, offline-core |
| `userRights` | 3 | droits d'un compte : contrat, patch, routes | P `accounts/user_rights/` | 0/3/0/0 | accounts/userRights | web 3 ; via api-client |
| `utils` | 25 | cartes (marqueurs, survol, qualité), épisodes, échelle de qualité, trickplay, langues | R 5 (`library.cardMarkers/cardOverlay/externalCardOverlay/qualityBadges/localExtras`) ; P 16 ; B `playbackRates` ; A `scrubStep`, `cardMarkerGlyphs`, `trailingSlashes` | 5/16/1/3 | library/card-* 5, playback/quality.*, trickplay.* 3 | TV 28 · mobile 47 · web 94 · LG 5 ; via tv-core, api-client, offline-core |
| `viewingStats` | 9 | statistiques : badges, format, rythme | P `community/stats_view/` (4/9) ; A `titleReasons`, `publicStats`, `statsFormatter`, `timeZone` | 0/4/1/4 | community/stats-* 4 | mobile 10 · web 15 ; via api-client |
| `watchTogether` | 17 | WT : état de salle, « tous prêts », reprise planifiée, avis, interface | R 2 (`engineRender`, `playerBuffering`) ; P 9 (`watch_together/{room_state,ready_gate,room_notices,schedule,session_rules,reaction_bursts,presentation,ui_model}.rs`) ; A `affinityText`, `homeStrip`, `inboxRule`, `inboxShown`, `groupPanelLayout` | 2/9/1/5 | watch_together 14 | mobile 19 · web 18 ; via api-client |

### `packages/tv-core/src`

| Dossier | Fichiers | Ce qu'il décide | État face au moteur (R registre · P pendant hors registre · B bureau seul · A absent) | Compte auto R/P/B/A | Cas de parité | Employé par (fichiers qui importent une VALEUR) |
|---|---|---|---|---|---|---|
| `avatars` | 3 | galerie, photo d'appareil, invitation sur TV | A par nom ; métier en double : `accounts/avatars/{invite,upload}.rs` (pendants de shared) | 0/0/0/3 | — | TV 9 |
| `cards` | 19 | carte TV : appui, maintien, panneau, zone d'aperçu, carte qui s'ouvre, échelle de note | R `trailerPreviewTv#temps` → `discovery.previewTimingFor` ; P `trailerPreviewWarmTv`/`Dwell` (concept : `discovery/trailer_preview_warm*.rs`, parité `previewSessionDwellLeft`) ; A le reste (17) | 1/1/0/17 | discovery/trailerPreviewTimingFor, previewSessionDwellLeft | TV 59 · mobile 1 |
| `device` | 6 | palier de rendu de l'appareil (cœurs, mode Lite) | A — propre à la TV | 0/0/0/6 | — | TV 8 |
| `focus` | 27 | focus : entrées, grilles, révélation, colonnes tenues | A — navigation TV | 0/1/2/24 | — | TV 72 · LG 5 |
| `groups` | 3 | « Ranger par » : groupes d'une bibliothèque, d'une liste | R → `library.libraryGroupRows`, `library.groupItems` | 2/1/0/0 | library/group-*, library-group* 4 | TV 5 |
| `hero` | 5 | bannière TV : rotation, GAUCHE/DROITE, source, ambilight | A par nom ; métier en double pour la rotation (`library/home/billboard.rs`, 8 000 ms des deux côtés) et la source (`accounts/settings_scope.rs`) | 0/0/0/5 | library/billboard* (web) | TV 8 · mobile 2 |
| `input` | 4 | touches : verrou, appui long, cadence de répétition | A — télécommande | 0/1/0/3 | — | TV 2 · LG 2 |
| `nav` | 31 | rail (épinglage par profil, préconfiguration), Retour en couches, raccourcis | P 4 : `railPinning`, `railProfileStore`, `railProfiles`, `railSetup` → `accounts/rail/{store,profiles,setup}.rs` ; A 27 (Retour, rail au focus, menus) | 0/4/0/27 | accounts/rail | TV 44 · LG 1 |
| `panels` | 6 | panneaux : cycle de vie, entrée du choix, écrans accès/migration | B `migrationScreen` ; A par nom (`accountAccessScreen` : concept `accounts/access/view.rs`) | 0/0/1/5 | — | TV 16 |
| `playback` | 3 | présence de l'app, reprise à froid | P `playback/tracking/{app_presence,cold_start,cold_start_resume}.rs` | 0/3/0/0 | playback/tracking.appPresence*, coldStart* 5 | TV 4 |
| `player` | 44 | lecteur TV : télécommande, scrub, récupération, panne, lecteur de bandes-annonces | P 14 (récupération : `playback/recovery/*`, `device/{hevc_tag,mpv_guard,network_shortfall}.rs`) ; A 30 (télécommande, scrub, contrôles, BA) | 0/14/0/30 | playback/recovery.* 16 | TV 45 · LG 8 |
| `reco` | 1 | rangées reco de la TV (`tvRecoShelves`) | **A** (rg `tvRecoShelves|recoShelves|reco_shelves` : rien) — le bureau a `discovery/reco_view.rs` | 0/0/0/1 | — | TV 2 · LG 2 |
| `remote` | 10 | intentions, tables tvOS / Android TV, contextes | A — télécommande (homonymes sans rapport) | 0/3/3/4 | — | TV 7 |
| `render` | 14 | profils de rendu, mise en scène des rangées, mode Lite | A — rendu TV | 0/0/0/14 | — | TV 16 |
| `search` | 6 | recherche TV : sections, soumission, focus | **A** (rg `searchSections|search_sections|searchSubmit` : rien) — le bureau a `library/search/{omnibox*,view}.rs` | 0/0/0/6 | — | TV 7 · LG 2 |
| `session` | 23 | TV : jumelage, session de profil, PIN, gestion de la Famille, déjumelage | R `passwordPairing` → `tvServer.pairPassword` ; P 5 (`family/{pin_entry,parental_age,parental_libraries,profile_refusal,prompts_reset}.rs`) ; B `ownPin` ; A 16 | 1/5/1/16 | family/pinEntry, parental* | TV 29 · LG 4 |
| `titles` | 8 | titres absents sur TV : porte Vigie, origine, saisons, avancement | A par nom (8) ; concepts présents : `extensions/{title_gate,title_request,season_pick,titles_mine}.rs` | 0/0/0/8 | extensions (titres) | TV 18 · mobile 1 |

### `packages/offline-core/src`

| Dossier | Fichiers | Ce qu'il décide | État face au moteur (R registre · P pendant hors registre · B bureau seul · A absent) | Compte auto R/P/B/A | Cas de parité | Employé par (fichiers qui importent une VALEUR) |
|---|---|---|---|---|---|---|
| `catalog` | 9 | ce que l'appareil garde : groupes, vue d'ensemble, sélection, épisode suivant local | P `offline/rules/catalog/` (7/9) ; A `localMediaView`, `deviceIndex` (rg : rien) | 0/7/0/2 | offline/catalog.* 8 | mobile 19 · web 20 |
| `connectivity` | 4 | machine en ligne / hors ligne, hystérésis, Wi-Fi seul | P `offline/rules/connectivity/`, `connectivity/` | 0/4/0/0 | offline/connectivity.* 5 | mobile 3 · web 1 |
| `core` | 42 | le moteur hors ligne : file, transferts, reprises, soins, base, fichiers | R 18 (`offline.engineOpen`, `driverOutcome`, `fetchSubtitles`, `sweepRetries`…) ; P 23 (`offline/engine/*`) ; A `utf8` | 18/23/0/1 | offline/engine.* 9, retry.* 5, snapshot.* 2 | TV (types) · mobile 13 · web 1 |
| `live` | 5 | barre et estimation en direct, activité en direct (iOS) | P `offline/rules/live/` (`liveBar`, `liveEstimate`, `livePublish` en parité) ; A `liveTransfer`, `liveSurfaceRepair` (surface native mobile) | 0/2/0/3 | offline/live.* 3 | mobile 2 |
| `music` | 24 | musique gardée : plan de synchro, règles, modèle d'appareil, lecture hors ligne | P 16 (`octave/offline/*`, `octave/net/offline_*`, `octave/door/offline_*`) ; B `playlistRemoval` ; A 7 (`keptMusicStore`, `keptSearch`, `keptRenames`, `keptPlaylistRows/Art`, `coverPlan`→`offline/music_covers.rs` par concept, `syncSignals`) | 0/16/1/7 | octave/offline*, order-* (partagé) | mobile 25 · web 26 |
| `node` | 4 | pilote Node (ancien bureau Electron) | R 2 → `offline.transfer` ; A `nodeFiles`, `nodeDatabase` (remplacés par l'hôte natif) | 2/0/0/2 | — | — |
| `playback` | 8 | lecture locale : langues, pistes, passages, échec, progression | P `offline/rules/local_playback/` | 0/8/0/0 | offline/localPlayback.* 11 | mobile 8 · web 6 |
| `prefs` | 2 | préférences de pistes en cache | **A** (rg `trackPrefsCache|userTrackConfig|track_prefs` : rien) | 0/0/0/2 | — | mobile 5 |
| `react` | 4 | crochets React | reste TS (présentation) | 0/0/0/4 | — | mobile 12 · web 12 |
| `rights` | 4 | à qui appartient le hors ligne, droit de garder | P `offline/rights/` | 0/4/0/0 | offline/rights.* 7 | mobile 8 · web 4 |
| `sync` | 2 | rapport de lecture différé, capacités | P `offline/rules/sync/` | 0/2/0/0 | offline/sync.* 2 | mobile 3 · web 3 |
| `variants` | 2 | variantes (Original / Allégé), support par plateforme | P `offline/rules/variants/` | 0/2/0/0 | offline/variants.* 5 | mobile 8 |

### `packages/api-client/src`

| Dossier | Fichiers | Ce qu'il décide | État face au moteur (R registre · P pendant hors registre · B bureau seul · A absent) | Compte auto R/P/B/A | Cas de parité | Employé par (fichiers qui importent une VALEUR) |
|---|---|---|---|---|---|---|
| `hooks` | 118 | crochets React Query (118) | R 5 ; P 33 cités ; le reste = React | 5/33/0/80 | — | TV 127 · mobile 222 · web 372 · LG 26 ; via offline-core |
| `jellyfin` | 10 | client Jellyfin, en-tête d'auth, PlaybackInfo | P 8 (`jellyfin/`) ; A `directStreaming`, `playbackInfo` par nom (concept `playback/open/negotiate.rs`) | 0/8/0/2 | jellyfin 2 | TV 8 · mobile 3 · web 7 · LG 1 |
| `libraryDelete` | 4 | index des supprimables, cache | R `deletableIndex` → `library.deletionIndex` ; P 1 | 1/1/0/2 | — | web 4 |
| `music` | 20 | crochets et caches de la musique (20 à la racine) | P 4 ; B 1 ; A 15 (crochets React Query) | 0/4/1/15 | — | mobile 27 · web 35 |
| `music/import` | 8 | import de playlists | P 4 ; B 2 ; A `releaseOrder`, `useMusicImport` | 0/4/2/2 | octave/import-report | mobile 6 · web 5 |
| `music/octave` | 32 | Octave : recherche, possession, gestes de playlists | P 2 ; B 2 ; A 28 (crochets ; `acquireRules`, `ownedSearch`, `duplicateAsk` sont des règles) | 0/2/2/28 | — | mobile 34 · web 29 |
| `music/octaveCache` | 4 | cache persistant d'Octave | A (rg `octaveCache|octave_cache` : rien) — cache React Query | 0/0/0/4 | — | mobile 3 · web 2 |
| `music/orderOutbox` | 4 | boîte d'envoi de l'ordre | P `octave/lists/order_outbox.rs` ; A crochets | 0/1/0/3 | octave/order-* | mobile 1 · web 1 |
| `music/player` | 6 | construction du lecteur Octave, reprise, radio de recherche, cadence des rapports | R `retainedSources` ; P 1 ; **A** `playerResume`/`playerResumeStore` (cadence d'écriture), `socketReportPacing`, `searchRadio` (rg : rien) | 1/1/0/4 | octave/resume-save, resume-revive (règle pure) | mobile 1 · web 3 |
| `music/releases` | 5 | sorties à importer | A par nom (concept `octave/pages/releases.rs`) | 0/0/0/5 | — | mobile 8 · web 11 |
| `net` | 4 | politique réseau, avis de connectivité | P 2 (`net/`) ; A `pixelDensity`, `useConnectivityNotice` (concept `library/health/connectivity.rs`) | 0/2/0/2 | — | mobile 4 · web 8 · LG 1 |
| `playback` | 20 | coquille de lecture : cadre des recouvrements, panne, saut transcodé | R 6 → `playback.overlayFrame` ; P 6 ; A 8 (crochets + `transcodeSeekController` : concept `playback/quality/transcode_seek.rs`) | 6/6/0/8 | playback/segments.overlayFrame, recovery.outage* | TV 11 · mobile 11 · web 12 |
| `pluginMusic` | 13 | fournisseur de musique d'extension | P 8 (`octave/extension/`, `client_fetch/`) | 0/8/0/5 | octave/client-fetch.* 4, extension* | mobile 13 · web 14 |
| `reco` | 19 | « Pour vous » : clés, retrait au lâcher, tendances en tête, titres demandés | P 10 (`discovery/reco_*`) ; A 9 par nom (retrait : concept `library/cards/held_row.rs` + `discovery/reco_dismiss.rs` ; `trendingHead` : `wantsTrendingHead` en parité) | 0/10/0/9 | discovery/reco*, wantsTrendingHead, removeRecoItem | TV 12 · mobile 17 · web 38 · LG 4 |
| `rights` | 7 | droits en direct, capacités du compte | P 1 ; A 6 (crochets ; concept `accounts/settings_abilities.rs`) | 0/1/0/6 | — | TV 1 · mobile 7 · web 12 |
| `rows` | 2 | rangée tenue | P `library/cards/held_row.rs` | 0/1/0/1 | library/held-row | web 2 |
| `socket` | 5 | socket partagé, horloge, canal de session | P 4 (`library/live/server_channel.rs`, `watch_together/clock_sync.rs`) ; **A** `keepaliveBeat` (§ 4) | 0/4/0/1 | watch_together/clock_sync | TV 7 · mobile 6 · web 4 · LG 6 |
| `swipe` | 5 | Affiner : paquet de cartes | R `swipeDeckState` → `discovery.refineReduce` ; P 1 ; A 3 | 1/1/0/3 | discovery/refineReduce, swipeGesture | mobile 5 · web 5 |
| `titles` | 7 | titres d'extension : états groupés, saisons | A par nom (crochets + `titleKeyBatcher`) ; concept `extensions/title_state.rs` | 0/0/0/7 | extensions/readTitleStates… | TV 9 · mobile 3 · web 4 |
| `trailers` | 6 | catalogue, flux d'aperçu | P 2 ; A crochets | 0/2/0/4 | discovery/trailerCatalog* | TV 2 · mobile 3 · web 8 |
| `utils` | 10 | filtres de médias, favoris, Ma liste, collection, préférences | R 4 (`library.homeResume/NextUp/Latest`, `collectionFilter`, `favoritesOverview`, `watchlistOverview`) ; P 3 ; A `preferencesPatch`, `pluginPresence` (concept `extensions` › `isPluginActive`), `ticketMeta` | 4/3/0/3 | library/watchlist-*, favorites-overview, collection-* | TV 3 · mobile 16 · web 29 |
| `watchTogether` | 9 | séance par appareil, décompte de saut, refus de saut d'intro | P 4 (`watch_together/{server,drive,playback_link}`) ; B `useGroupPlaybackHandlers` ; A `useGroupSkipCountdown` (concept `playback_link`), `introSkipRefusal`, `useAffinityDeck` | 0/4/1/4 | — | mobile 17 · web 22 |
| `watchTogether/affinity` | 4 | affinité (match) | P `watch_together/affinity/` (2/4) | 0/2/0/2 | — | mobile 17 · web 22 |
| `watchTogether/chat` | 5 | chat, frappe | P `watch_together/chat/` (2/5) ; A crochets | 0/2/0/3 | watch_together/chat_rate | mobile 17 · web 22 |
| `watchTogether/engine` | 8 | moteur de synchronisation WT | R 7 (`watchTogether.engineRender`, `channelMessage`, `playerSnapshot`…) ; P 1 | 7/1/0/0 | watch_together/engine_trace, drift, clock_sync | mobile 1 · web 2 |
| `watchTogether/session` | 7 | séance : invitations, bascule, resynchronisation | P 1 ; A 6 par nom (`sessionSwitch`, `joinPlayback`, `reconnectResync`… concepts dans `watch_together/server/`) | 0/1/0/6 | — | mobile 17 · web 22 |
Pour `api-client`, n'apparaissent que les dossiers qui portent de la logique hors React ; `hooks/` (118),
`exports/` (26), `family/` (6 clients d'API), `accountAccess/`, `databaseMigration/`, `notices/`, `persist/`,
`userRights/` sont des crochets ou des clients HTTP : le moteur les remplace par ses intentions
(`family.*`, `accounts.*`, `library.health*`), pas par un portage fichier à fichier.

## 2. Ce que la TV joue et que le moteur n'a PAS

`tv-core` : 213 modules, 169 sans pendant. Les deux tiers sont de la navigation, que tv-core tient déjà en
« une seule source » pour Apple TV et Android TV — **ils peuvent rester en TypeScript** : le bureau n'a ni
télécommande, ni focus, ni rail ; il n'y a rien à diverger. Le dernier tiers est du MÉTIER que le bureau joue
aussi, en Rust : là est le risque.

### 2.1 Navigation / télécommande / rendu propres à la TV — restent en TypeScript (≈ 120 modules, ≈ 11 000 lignes)

| Dossier | Modules sans pendant | Motif cherché (rien dans `core/` ni le bureau) |
|---|---|---|
| `remote/` | `intents`, `contexts`, `backTakers`, `translate`, `signals`, `input`, `bindings/{tvos,androidtv,hints,types}` | noms seuls (les « P/B » du script sont des homonymes : `family/intents.rs`, `gpui-player/stage/input.rs`) |
| `input/` | `keyLock`, `longPress`, `repeatPacing`, `keys` | `longPress\|long_press` |
| `focus/` (27) | tout : `gridFocus`, `gridColumnHold`, `rowRewind`, `burstFollow`, `screenEntry`, `previewZoneLayout`, `revealMotion`… | noms seuls |
| `nav/` (27 sur 31) | `backLayers`, `backResolve`, `backCross`, `screenBack`, `rail{Keys,Menu,Focus,Scroll,Select,Shortcuts,Stack,Switcher,Column,Hint,Spec,Pages,Back,Order,Requests}`, `arrange`, `detailChain`, `startupWindows`, `railSetupScreen`, `pinSetupScreen` | `backLayers\|back_layers\|backResolve`, `railMenu\|railShortcuts`, `startupWindows` |
| `panels/` | `choiceEntry`, `confirmPress`, `overlayFocus`, `panelLifecycle` | noms seuls |
| `player/` (télécommande) | `arrowArbiter`, `arrowHold`, `holdMotor`, `holdTiming`, `scrub{Machine,Controller,Countdown,CountdownSettings,TouchTuning}`, `touchScrub`, `seekTuning`, `playerRemote`, `playerFocus`, `playerBack`, `playerControls`, `playerStage`, `playerTimers`, `pressGuards`, `osdReveal`, `overlayAutoHide`, `trailer{Focus,Back,Controls,Chrome,Panels}` | `holdMotor\|touchScrub`, `scrubCountdown`, `trailerControls\|trailerPanels\|trailerChrome` |
| `cards/` (gestes et mise en page) | `cardHold`, `cardPress`, `pressGuard`, `sheetEntry`, `sheetKeys`, `previewRemote`, `trailerPreviewGrid`, `openCard`, `cardSize`, `previewZone`, `previewZonePlayback`, `previewZoneText` | `cardHold\|cardPress`, `previewZone\|preview_zone`, `previewRemote`, `gridLineEntries`, `openCard\|OPEN_CARD` (un seul homonyme dans `gpui-detail/media/seasons.rs`) |
| `search/` (focus) | `searchFocus`, `searchShelfReturn`, `searchTopExit`, `searchSubmit`, `searchSubmitFlow` | `searchSubmit\|search_submit` |
| `render/` (14), `device/` (6) | profils de rendu, mode Lite, palier de l'appareil | `renderTier\|render_tier` |
| `titles/seasonsShortcut`, `hero/heroNav`, `hero/ambilight` | raccourcis et effets TV | `seasonsShortcut`, `heroNav` ; `ambilight` existe au bureau sous une autre forme (`gpui-browse/library/glow.rs`) |

`packages/shared/src/brandIntro/` (15 modules, 1 609 lignes : courbes, caméra, chorégraphie, partition du son,
« quand partir ») est dans le même cas : TV (2 fichiers) et mobile (4) seulement, le bureau n'a pas d'ouverture
(`rg 'brandIntro|boot_?intro|intro_?(camera|timeline|pose|score)|bootSound'` : trois fichiers du catalogue des
réglages, qui n'en nomment que les interrupteurs). Règle pure, déterministe, une seule copie : **reste en TypeScript**.

### 2.2 Règles MÉTIER en double : TypeScript pour la TV, Rust pour le bureau

| Règle | TypeScript (TV) | Rust (bureau) | État |
|---|---|---|---|
| Rail par profil, préconfiguration | `tv-core/nav/{railPinning,railProfileStore,railProfiles,railSetup,railSetupApply}.ts` | `core/…/accounts/rail/{store,profiles,setup,door}.rs` (parité `accounts/rail`) | pendant hors registre — à brancher |
| Récupération du lecteur | `tv-core/player/{startGate,startupWait,serverOutage,segmentTimeout,producerDeath,prefetchVolume,playerErrors,playbackRecovery,playerItemFallback,networkShortfall,mpvDecoderGuard,hevcTag}.ts` | `core/…/playback/recovery/*.rs`, `playback/device/{hevc_tag,mpv_guard,network_shortfall}.rs` (parité `recovery.*` 16) | pendant hors registre |
| Présence de l'app, reprise à froid | `tv-core/playback/{appPresence,coldStart,coldStartResume}.ts` | `core/…/playback/tracking/{app_presence,cold_start,cold_start_resume}.rs` | pendant hors registre |
| PIN, contrôle parental, refus de profil, remise à zéro | `tv-core/session/{pinEntry,parentalAge,parentalLibraries,profileRefusal,promptsReset}.ts` | `core/…/family/{pin_entry,parental_age,parental_libraries,profile_refusal,prompts_reset}.rs` | pendant hors registre |
| Jumelage par mot de passe | `tv-core/session/passwordPairing.ts`, `apps/tv/src/auth/pairingTransport.ts` | `core/…/session/tv/password.rs` (`tvServer.pairPassword`) | **repris** (registre `tv-connexion`) |
| « Ranger par » | `tv-core/groups/{libraryGroups,listGroups}.ts` | `core/…/library/groups/` | **repris** (registre `parcourir`) |
| Rythme de l'aperçu | `tv-core/cards/trailerPreviewTv.ts`, `trailerPreviewDwell.ts`, `trailerPreviewWarmTv.ts` | `core/…/discovery/preview/timing.rs`, `trailer_preview_warm*.rs` (parité `trailerPreviewTimingFor`, `previewSessionDwellLeft`) | repris pour les temps ; préchauffage : pendant |
| **Session de profil de la TV** | `tv-core/session/{tvProfileSession (216 l),profileLaunch (154),profileResume,profileEntrance,profileRole,profileRoleName,knownProfiles,profilesListingCache,tvProfileKeys}.ts` | `core/…/family/profile_session.rs` (« d'un appareil HORS TV », dit son en-tête), `family/picker*.rs` (pendants de `familyPickerClient.ts`) | **absent pour la TV** (`rg 'tvProfileSession\|tv_profile'`, `'profileResume\|profileEntrance'`, `'knownProfiles\|listing_cache'` : rien) |
| **Gérer la Famille depuis la TV** | `tv-core/session/{familyManage (245),familyManageSheet (123),pinSetup (102),ownPin}.ts` | contrat seul dans `core/…/family/{answers,callers}.rs` (`manage_unlock`) ; l'écran : `gpui-accounts/settings/{family_locked,own_pin}.rs` | règle TV absente (`rg 'pinSetup\|pin_setup'` : rien) |
| **Déjumelage, révocation** | `tv-core/session/{unpairJournal (282),revocationDrain (86),authVerdict (48),loginForm}.ts` | une mention dans `session/tv/mod.rs` | **absent** (`rg 'authVerdict'`, `'unpairJournal'` : rien d'équivalent) |
| **Titres absents sur TV (Vigie)** | `tv-core/titles/{titlesGate,tvOrigin,absentActions,arrivals,liveProgress (relecture 10 s),seasonTitle,seasonsSheet}.ts` | `core/…/extensions/{title_gate,title_request (origine « tv »),season_pick,titles_mine}.rs` ; `gpui-browse/titles/seasons.rs`, `gpui-kit/arrival.rs` | concepts présents, règles TV non portées (`rg 'seasonTitle\|season_title'`, `'absentActions'` : rien ; droit d'invité `requestTitles` : rien dans `extensions/`) |
| **Rangées reco de la TV** | `tv-core/reco/recoShelves.ts` (`tvRecoShelves`, 148 l) | `core/…/discovery/reco_view.rs` (page prête à afficher) | **double** (`rg 'tvRecoShelves\|recoShelves\|reco_shelves'` : rien) |
| **Bannière : rotation, source** | `tv-core/hero/{rotation (HERO_ROTATE_MS 8 000, HERO_MAX_ITEMS 5),heroSource,heroSourceSettings}.ts` | `core/…/library/home/billboard.rs` (`BILLBOARD_ROTATE_MS` 8 000, porté du WEB), `accounts/settings_scope.rs` | **double** : même durée, deux règles |
| **Sections de la recherche** | `tv-core/search/searchSections.ts` (115 l) | `core/…/library/search/{omnibox*,view}.rs` | **double** (`rg 'searchSections\|search_sections'` : rien) |
| **Qualité au focus** | `tv-core/cards/qualityBadgeStore.ts` (un titre lu après 300 ms de focus) | règle `library/cards/quality.rs` reprise ; pas de magasin | magasin absent (`rg 'qualityBadgeStore'` : rien) |
| **Panneau d'actions, échelle de note** | `tv-core/cards/{sheetActions,ratingRuler}.ts` | `core/…/library/cards/overlay.rs` (modèle repris) | ajouts TV absents (`rg 'sheetActions\|sheetRows'`, `'ratingRuler\|RATING_ENTRY'` : rien) |
| **Synopsis en phrases entières** | `tv-core/cards/previewZoneSynopsis.ts` (144 l) | — | absent (`rg 'previewZoneSynopsis'` : rien ; `synopsis` : mots d'interface du bureau seulement) |
| **Témoins de saut, « toujours là ? »** | `tv-core/player/{skipFlash,stillWatchingTv,troublePanel}.ts` | `core/…/playback/overlay/flash.rs` (porté du web), `playback/still_watching/` | **double** (`rg 'stillWatchingTv'` : rien) |
| **Lecteur de bandes-annonces** | `shared/trailers/player/{trailerChoices,trailerQueue,trailerSubtitleMemory}.ts`, `tv-core/player/{trailerStream,trailerRequest,trailerSubtitleMemory}.ts` | `core/…/discovery/trailer_stream.rs` ; la visionneuse : `apps/desktop/crates/tentacle-gpui-player/src/trailer/{mod,source,view}.rs` (portage de `TrailerModal.tsx`) | flux : pendant ; choix et mémoire des sous-titres : **absent** (`rg 'trailerChoices'`, `'trailerSubtitleMemory\|subtitle_memory'` : rien) |
| **Avatars sur TV** | `tv-core/avatars/{avatarGallery,avatarOffer,avatarPhoto}.ts` | `core/…/accounts/avatars/{invite,upload,catalog}.rs` (pendants de `shared/avatars`) ; `gpui-accounts/avatars/` | règle TV absente par nom, concept présent |
| **Écrans accès suspendu / migration** | `tv-core/panels/{accountAccessScreen,migrationScreen}.ts` | `core/…/accounts/access/view.rs`, `library/health/migration.rs` ; `gpui-shell/migration_screen.rs` | **double** |
| Fréquence d'écran | `shared/player/{displayModeChoice,contentFrameRate}.ts` (TV : `apps/tv/src/utils/playerHelpers.ts`) | — | absent (`rg 'displayModeChoice\|contentFrameRate'` : rien) — fonction TV |

Côté `shared`, pour la TV : `subtitles/` (4) a son pendant (`playback/tracks/subtitles/`), `hero/` aussi
(`library/home/hero.rs`, `remote/hero_slides.rs`), `problems/` pour 10 modules sur 14 (restent `fromError`,
`problemJournal`, `problemDiagnostics`, `problemSources` : `rg` rien — mobile et web seulement) ; `firstRun/`
(`firstRunFlow`, `firstRunCatalog`, `firstRunPlan` : `rg 'firstRun|first_run'` rien) n'est joué que par le
mobile et le web.

## 3. Ce que le mobile joue et que le moteur n'a PAS

### 3.1 Le hors ligne — `packages/offline-core/src` (110 modules) face à `core/…/offline/` (241 fichiers, 33 281 lignes)

C'est le bloc le MIEUX couvert : 20 au registre, 68 pendants, 58 fichiers de cas. Le moteur (`engine`, `worker`,
`transfer`, `retry`, `networkRetry`, `retryAfter`, `heal`, `preparePhase`, `musicLane`, `engineHold`, `segments`,
`trickplay`, `snapshot`) est **repris** (`offline.engineOpen`, `driverOutcome`, `sweepRetries`, `fetchSubtitles`,
`engineLimits`, `engineStatus`, `finalized`, `pause`, `repairUsage`). Le moteur Rust va même plus loin que le
TypeScript (photo du titre `offline/photo/`, « Jellyfin local » `offline/local_server/` : vague 4I).

Ce qui manque (21 modules, 2 104 lignes) :

| Module | Lignes | Motif cherché | Nature |
|---|---|---|---|
| `prefs/trackPrefsCache.ts`, `prefs/userTrackConfig.ts` | 406 | `trackPrefsCache\|userTrackConfig\|track_prefs` : rien | métier (pistes préférées en cache pour la lecture locale) — mobile seul |
| `catalog/localMediaView.ts`, `catalog/deviceIndex.ts` | 314 | `localMediaView\|deviceIndex` : rien | métier (ce que la fiche locale montre, index de l'appareil) ; le moteur sert ces lectures par `local_server/` — à vérifier fonction par fonction |
| `music/keptMusicStore.ts`, `keptSearch`, `keptRenames`, `keptPlaylistRows`, `keptPlaylistArt`, `syncSignals`, `coverPlan` | 514 | `keptMusicStore\|keptSearch\|keptRenames` : seulement des mentions ; `kept_playlist\|syncSignals` : rien ; `coverPlan` : concept dans `offline/music_covers.rs` | métier Octave hors ligne |
| `live/liveTransfer.ts`, `liveSurfaceRepair.ts`, `livePublish.ts` | 372 | `liveTransfer\|liveSurfaceRepair` : rien (`livePublish` est en parité) | activité en direct iOS : pont natif mobile |
| `react/*` (4), `node/nodeFiles`, `node/nodeDatabase`, `core/utf8` | 478 | — | présentation / ancien pilote Node : rien à porter |

Ce que le TypeScript ne dit pas et qui reste à écrire pour le mobile, hors règles : **l'hôte natif** (service de
premier plan Android et tâche headless `TentacleOfflineTransfers`, `URLSession` d'arrière-plan et
`SessionWake.swift` sur iOS, push `offline:prepared`). `engineHold` est repris (`retry.engineHold` en parité),
mais ce qui le tient éveillé est du code d'app, pas une règle.

### 3.2 Octave — `shared/octave` (87) + `shared/music` (23) + `api-client/music` (84) face à `core/…/octave/` (195 fichiers, 29 909 lignes)

Repris au registre : 14 (`octave.player`, `octave.playerEngine`, `octave.listView/listMove`, `octave.shelves`,
`octave.musicEvent`). Pendants : 43 + 13 + ~12. Cas de parité : 42.

| Manque | Modules | Motif | Bureau |
|---|---|---|---|
| **Pont du moteur audio natif** | `shared/octave/engine/{bridgeAudioEngine (290),deferredEngine (232),audioBridgeContract (183),engineShared (131),midTrackRecovery (72)}.ts` | `bridgeAudioEngine\|audioBridgeContract\|deferredEngine\|midTrackRecovery` : rien | le bureau a SON moteur (`gpui-octave/audio/desktop_audio.rs`) ; le contrat avec le moteur est `octave.playerEngine` |
| **Cadence des rapports app derrière** | `shared/octave/playbackReports.ts`, `api-client/music/player/socketReportPacing.ts`, `socket/keepaliveBeat.ts` | § 4 | absent |
| **Écriture de la reprise** | `api-client/music/player/{playerResume,playerResumeStore}.ts` | `tentacle_octave_player\|PLAYING_SAVE\|playerResume` : rien dans `core/` ni le bureau (le cœur n'a que la règle pure `resumeSave` / `resumeRevive`) | absent |
| **Radio après une recherche** | `api-client/music/player/searchRadio.ts` (102 l) | `searchRadio\|search_radio\|RADIO_REFILL` : rien | absent |
| **Lien partagé vers Octave (extension de partage)** | `shared/octave/mode/{octaveOpenLink,sharedImport,sharedLinkReaders,sharedReleaseFiles}.ts` (234 l), `shared/music/shazamLink.ts` (120) | `octaveOpenLink\|sharedImport\|sharedLinkReaders\|shared_link`, `shazam` : rien | mobile seul |
| **Modèles des pages** | `shared/octave/pages/{homeModel,homeMix,searchHomeModel,libraryModel,revealModel,searchListens,searchPicks,recentShelves,albumWarmup,albumPreview,unavailableAlbum,stableOrder,resultsPrefetch,rowClick,deviceStore}.ts` (~800 l) | `homeModel\|searchHomeModel\|albumModel\|artistModel` : 2 citations ; `revealModel`, `unavailableAlbum` : rien | en partie DANS LE BUREAU, pas dans le cœur : `gpui-octave/data/{search_history,visits,known}.rs` — à remonter dans `core/` pour que le mobile lise la même chose |
| **Listes : glisser, choix, nettoyage** | `shared/octave/lists/{dragGeometry,chooserSections,listStats,playlistCleanup}.ts`, `libraryFirst.ts` | `dragGeometry`, `playlistCleanup`, `libraryFirst` : rien ; `chooser` : 6 fichiers du bureau | présentation (glisser) + métier (nettoyage) |
| **Sorties, notes d'album, partage** | `shared/music/{musicReleases,albumNotes,musicShare,musicPlaylistMembers,musicImportSkip}.ts`, `api-client/music/releases/*` (5) | `musicReleases\|releaseFlow`, `albumNotes` : rien ; partage et membres : `octave/door/sharing.rs` | concepts présents, noms non cités — à vérifier |
| Cache persistant | `api-client/music/octaveCache/*` (4) | `octaveCache\|octave_cache` : rien | cache React Query : disparaît avec les crochets |

### 3.3 Watch Together — `shared/watchTogether` (17) + `api-client/watchTogether` (33) face à `core/…/watch_together/` (117 fichiers, 18 337 lignes)

Repris : 9 (tout le moteur de synchronisation `api-client/watchTogether/engine` → `watchTogether.engineRender`,
`channelMessage`, `channelStatus`, `playerSnapshot`, `playerPlayState`, `playerBuffering` ; `groupSchedule`,
`driftController`). Pendants : `room_state`, `ready_gate`, `room_notices`, `schedule`, `session_rules`,
`reaction_bursts`, `presentation`, `chat/`, `affinity/`, `clock_sync`, `seek_token`. 14 fichiers de cas.

| Manque | Modules | Motif |
|---|---|---|
| Règles d'interface | `shared/watchTogether/ui/{inboxRule,inboxShown,homeStrip,groupPanelLayout}.ts`, `affinityText.ts` (164 l) | `homeStrip`, `groupPanelLayout\|panel_layout`, `affinityText` : rien ; `inbox` : `watch_together/direct/invites/inbox.rs` (concept présent pour le mode direct) |
| Séance par appareil (crochets) | `api-client/watchTogether/session/{useWatchTogetherSession (262),sessionSwitch,joinPlayback,reconnectResync,usePendingInvites,useInboxAutoOpen}.ts` | `sessionSwitch` : rien ; `joinPlayback\|group/arrive`, `reconnectResync`, `pendingInvites` : présents dans `watch_together/server/` — le cœur porte la séance, les crochets disparaissent |
| Refus de saut d'intro, décompte de groupe | `api-client/watchTogether/{introSkipRefusal (92),useGroupSkipCountdown (66)}.ts` | `introSkipRefusal\|skip_refus`, `skip_countdown` : `watch_together/playback_link/mod.rs` — concept présent, à vérifier règle par règle |
| Frappe | `shared/watchTogether/typingLabel.ts`, `api-client/…/chat/useWtTyping.ts` | `typing` : présent (`chat/`) |

Le mobile joue donc Watch Together presque entièrement sur des règles que le moteur a DÉJÀ : le travail est le
branchement (port `WtPlayerPort` → `watchTogether.player*`), pas un portage.

## 4. Les règles TypeScript changées APRÈS le portage (`0660079d1` → HEAD)

`git diff --name-status 0660079d1 HEAD -- packages/{shared,tv-core,api-client,offline-core}/src`, hors essais et
i18n : **29 fichiers** (17 ajoutés, 12 modifiés), 2 577 lignes ajoutées. Aucun dans `tv-core` ni `offline-core`.

| Fichier | Ce qui a changé | Le moteur aujourd'hui | Verdict |
|---|---|---|---|
| `shared/octave/playbackReports.ts` (M, +63) | Deux cadences : `PROGRESS_EVERY_MS` 15 000 au premier plan, `BACKGROUND_PROGRESS_EVERY_MS` 60 000 app derrière (`ReportSinks.background`) ; `beat()` : au battement du socket la progression part dès 55 000 ms (`BEAT_PROGRESS_EVERY_MS`) ; battements vivants si le dernier a < 45 000 ms (`BEAT_ALIVE_MS`), alors secours à 95 000 ms (`BEAT_FALLBACK_MS`) ; `pendingPositionMs` remis à zéro à la pause, à l'arrêt, au changement de titre | `core/crates/tentacle-core/src/octave/player/reports.rs:10` : `PROGRESS_EVERY_MS = 15_000.0`, seule cadence (`:53`) ; ni `background`, ni `beat`, ni position en attente | **ÉCART confirmé** — et le registre range ce module parmi les « repris » (`octave.player`) |
| `api-client/music/player/socketReportPacing.ts` (A, 36), `socket/keepaliveBeat.ts` (A, 25) | Le battement : appelé après chaque ping du socket ; branche l'état « app derrière » au rapporteur | `core/…/library/live/server_channel.rs:32` (`PING_INTERVAL_MS` 30 000) et `:185` envoient le ping, sans rien en dire à personne (`rg 'keepaliveBeat'` : rien) | **ABSENT** |
| `api-client/socket/tentacleSocket.ts` (M) | Le ping passe par `sendSocketMessage` et émet le battement ; constantes inchangées (1 000 / 30 000 / 30 000) | `server_channel.rs:30-32` : `INITIAL_BACKOFF_MS` 1 000, `MAX_BACKOFF_MS` 30 000, `PING_INTERVAL_MS` 30 000 | identique, hors battement |
| `api-client/music/player/playerResume.ts` (M) | `PLAYING_SAVE_MS` 15 000 → **30 000**, et l'écriture régulière ne bat que pendant l'écoute (`wantsPlay`) ; `CHANGE_SAVE_MS` 800 inchangé | pas de cadence dans le cœur : `octave/resume.rs` et `octave/door/queue.rs:230-273` ne portent que la règle pure (`resumeSave`, `resumeRevive`) | **ABSENT** (la cadence et le stockage sont à l'hôte ; le bureau n'écrit pas `tentacle_octave_player` : `rg` rien dans `apps/desktop/crates`) |
| `api-client/music/player/playerResumeStore.ts` (A, 80) | Clé `tentacle_octave_player`, `MAX_OWNERS` 4, écriture par morceaux sans tout relire, une session identique n'écrit rien | — | **ABSENT** |
| `api-client/music/player/buildOctavePlayer.ts` (M) | Paramètre `pacing` (`background`, `onBeat`), passé par le mobile seul | — | absent (suit les deux lignes du haut) |
| `shared/octave/octavePlayer.ts` (M, 5 l) | `position.set` → `position.update` : un état qui redit la même position ne réveille aucun abonné | non vérifiable par `rg` (le cœur émet des évènements, pas un magasin) | coût, pas comportement — à relire au branchement mobile (lot « bat ») |
| `shared/family/familyRules.ts` (M) | `capacityError(kind, counts, maxProfiles = 6)`, `canAcceptInvitation(counts, maxProfiles = 6)`, `familyProfilesLimitOf(stored)` (entier borné 2..6, sinon 6) | `family/rules/capacity.rs:27-35` (`capacity_error_within`), `family/client/actions.rs:100`, `admin/family_settings.rs:139-144` (`profiles_limit_of`, borné) | **identique pour `capacityError`** ; `can_accept_invitation` (`capacity.rs:46-48`) compare toujours à `FAMILY_MAX_PROFILES` fixe : **petit écart** (règle jouée par le serveur à l'acceptation, pas par un client) ; `profiles_limit_of` ne lit qu'un nombre (`as_i64`), le TypeScript lit aussi une chaîne — sans effet tant que le serveur rend un nombre |
| `shared/family/familyLimits.ts` (M) | `FAMILY_PROFILES_LIMIT_MIN = 2` | `family/limits.rs:8,11` : 6 et 2 | identique |
| `shared/family/familyClient.ts` (M), `familyContract.ts` (M) | `familyActions` lit `overview.limits.maxProfiles` ; `FamilyAdminSwitchesDto.maxProfiles` | `family/client/types.rs:131-150` (`max_profiles()`), `family/client/actions.rs:100` | identique |
| `shared/serverCapabilities/serverCapabilities.ts` (M, +21) | Trois clés en 1.50.0 : `plugins.views`, `family.profilesLimit`, `account.quickConnect` | `capabilities/table.rs` (généré) : les trois y sont | identique (§ 5) |
| `shared/quickConnect/quickConnectContract.ts` (A, 253) | Routes, `QUICK_CONNECT_CODE_TTL_S` 300, `CLAIM_WINDOW_S` 120, `POLL_INTERVAL_S` 2, codes 6 et 8 signes, alphabet de 31 signes, 13 refus, `SEAL_INFO`, lien du QR | `session/rapid/start.rs:25-27` (300, 120, 2), `codes.rs:21-24` (6, 8, même alphabet), `approve.rs:27` (13 refus, même ordre), `deliver.rs:24` | identique, **sauf le lien** : le TypeScript ÉCRIT `https://tentacletv.app/c#…` et ne lit que cette base et `tentacle://quick-connect` ; le moteur écrit `<serveur>/c#…` (`codes.rs:26,127-131`), lit les trois (`:175-181`) et dit de la forme du site « encore LUE, plus jamais écrite » (`:27-28`). Aucun client TypeScript n'emploie ce contrat (`rg quickConnect` dans `apps/tv`, `apps/mobile`, `apps/web`, `api-client`, `tv-core` : une donnée de labo) : seul le serveur (miroir) |
| `shared/plugins/views/*` (12 A, ~2 020 l) | Contrat d'interface déclaratif v1 : `VIEW_CONTRACT` 1, `VIEW_MAX_DEPTH` 6, `VIEW_MAX_NODES` 1 500, 7 paramètres réservés, 41 icônes, 23 sortes de nœuds | `extensions/views/model.rs:15-21`, `node.rs:20-21`, `read.rs:15` : mêmes constantes, 41 icônes identiques dans le même ordre, les 23 nœuds reconnus | identique (l'en-tête diffère de casse seulement : `x-tentacle-view` / `X-Tentacle-View`) ; aucun client TypeScript ne l'emploie (serveur seul) |
| `shared/index.ts`, `api-client/exports/music.ts` (M) | réexports | — | sans objet |

Bilan : **3 écarts de comportement** (cadence des rapports Octave app derrière ; battement du socket ; écriture
de la reprise à 30 s et son stockage), **2 écarts de contrat mineurs** (lien du QR de la connexion rapide ;
`can_accept_invitation` sans la limite réglée), le reste identique. Les trois écarts de comportement portent la marque du même lot (« bat », batterie d'Octave mobile : c'est ce que disent
leurs commentaires), sont entrés dans cette branche après la base, et ne touchent que le mobile.

## 5. Les capacités

`packages/shared/src/serverCapabilities/serverCapabilities.ts` contre `core/crates/tentacle-core/src/capabilities/table.rs`
(GÉNÉRÉ par `core/tools/gen-capabilities.mjs` depuis le premier) — comparaison par script :

- **74 clés des deux côtés, même ordre** ;
- clés présentes d'un seul côté : **aucune** ;
- versions `since` différentes : **aucune** ;
- le miroir du serveur (`apps/backend/src/serverCapabilities/serverCapabilities.ts`) est identique octet pour octet.

Les trois clés ajoutées après la base (`plugins.views`, `family.profilesLimit`, `account.quickConnect`, toutes
1.50.0) sont dans la table Rust, et `core/FEATURES.md` les emploie (`extensions.views` : « serveur si `plugins.views` »).
Rien à faire, tant que la table est régénérée à chaque clé nouvelle — c'est le seul lien TypeScript → Rust
encore outillé dans ce dépôt.

## 6. Chiffrage

Petit < ½ j · moyen ½-2 j · gros > 2 j. Ordres de grandeur d'un portage de RÈGLES avec ses cas ; le branchement
des écrans n'y est pas.

### Avant tout (TV et mobile)

| Bloc | Taille | Pourquoi |
|---|---|---|
| Rapporter `packages/core` + `packages/core-native` (porte typée, types générés, module React Native) et les `*.parity.test.ts` | **gros** | absents de ce dépôt ; sans eux ni pont, ni preuve de parité |
| Mettre le registre d'accord avec le dépôt (`keptFor: null` sur 91 modules vivants) | petit | sinon la garde `retired-ts-check.mjs` échoue ou ment |

### Avant la TV

| Bloc | Taille | Détail |
|---|---|---|
| Session de profil de la TV, jeton « profils seuls », déjumelage, révocation | **gros** | 16 modules, ~1 700 lignes sans pendant (`tvProfileSession`, `profileLaunch`, `unpairJournal`, `revocationDrain`, `authVerdict`, listes en cache) |
| Gérer la Famille depuis la TV, PIN | moyen | `familyManage`, `familyManageSheet`, `pinSetup` (470 l) ; le contrat est déjà dans `family/` |
| Titres absents (Vigie) | moyen | 7 modules, ~500 l ; porte, origine et saisons existent dans `extensions/` |
| Rangées reco + bannière (rotation, source) | moyen | `recoShelves` 148 l, `hero/` ~240 l ; unifier avec `billboard.rs` |
| Sections de la recherche | petit à moyen | 115 l, à poser sur `library/search/` |
| Cartes : qualité au focus, « Plus d'infos », échelle de note, synopsis | moyen | ~400 l |
| Lecteur : `stillWatchingTv`, `skipFlash`, lecteur de bandes-annonces (choix, file, mémoire des sous-titres) | moyen | ~450 l ; la récupération (14 modules) est DÉJÀ dans le cœur |
| Brancher ce qui a déjà son pendant (rail, récupération, présence, PIN, parental, écrans accès/migration) | moyen | aucune règle à écrire, ~35 modules à débrancher |
| Fréquence d'écran | petit | 71 l, fonction TV |

### Avant le mobile

| Bloc | Taille | Détail |
|---|---|---|
| Hôte natif du hors ligne (arrière-plan iOS / Android) | **gros** | hors règles : le moteur est repris, pas ce qui le tient éveillé |
| Pont du moteur audio natif d'Octave + reprise à mi-titre | **gros** | ~900 l sans pendant ; à poser sur `octave.playerEngine` |
| Lot « bat » : rapports app derrière, battement, reprise à 30 s et son stockage | petit | § 4 ; ~200 l, un seul auteur, à porter AVANT de brancher |
| Modèles des pages d'Octave à remonter du bureau dans le cœur | moyen à gros | ~800 l côté TypeScript, une partie déjà en Rust dans `gpui-octave/data/` |
| Lien partagé, Shazam, radio de recherche | moyen | ~460 l, absents partout |
| Hors ligne : préférences de pistes, vue locale, magasin de la musique gardée | moyen | ~1 230 l |
| Watch Together : règles d'interface, refus de saut d'intro | petit | ~260 l ; le moteur et la séance existent |
| Premier lancement, notifications (toucher, glisser), journal des problèmes, statistiques | petit chacun | ~900 l en tout |

### Ce qui peut rester en TypeScript sans risque de divergence

- **Toute la navigation TV** de tv-core : `remote/`, `input/`, `focus/`, `nav/` (hors magasin du rail), `panels/`
  (hors écrans accès/migration), la télécommande et le scrub de `player/`, les gestes et la mise en page de
  `cards/`, le focus de `search/`, `render/`, `device/` — ≈ 120 modules. Une seule source pour Apple TV et
  Android TV, aucun pendant au bureau : rien à garder en accord.
- **L'ouverture du démarrage** (`shared/brandIntro`, 15 modules) : TV et mobile seulement, pure, partagée.
- **La présentation** : `theme/`, `licenses/`, `data/`, `i18n/`, `types/`, les crochets React
  (`api-client/hooks`, `offline-core/react`), la géométrie du glisser d'Octave.
- **Les contrats du serveur** que les clients ne jouent pas : `serverHost/`, `setupWizard/*Contract`,
  `remoteAccess/{proxySnippets,routerGuides,checkProtocol}`, `jellyfinCompat/`, `plugins/pluginServerRuntime`.

À l'inverse, **ne peut pas rester en double** : tout ce qui est « R » ou « P » au § 1 et que la TV ou le mobile
importent encore (colonne « Employé par ») — c'est là que les deux implémentations vivent côte à côte sans
essai commun. Les plus exposés : `shared/playback` + `shared/player` (TV 21, mobile 17 fichiers), `shared/utils`
(cartes : TV 28, mobile 47), `shared/family` (TV 15, mobile 43), `shared/octave` (mobile 98),
`shared/watchTogether` (mobile 19), `shared/search` (TV 22, mobile 13), `shared/trailers` (TV 17).
