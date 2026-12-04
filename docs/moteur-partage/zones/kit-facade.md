# Zone « kit, façade, binaire » — ce qui décide hors de `core/`

Audit du 04/12/2026, lecture seule, worktree `v4k-coeur-0eea55` (W). Chemins depuis W.
Abréviations : KIT = `apps/desktop/crates/tentacle-gpui-kit/src`, FAC = `apps/desktop/crates/tentacle-client/src`,
BIN = `apps/desktop/crates/tentacle-gpui/src`, CORE = `core/crates/tentacle-core/src`.

## 1. Couverture

**Lus en entier** — KIT : `lib.rs`, `engine/{mod,cache,prefetch,resource}.rs`, `runtime.rs`, `session.rs`, `when.rs`,
`device.rs`, `package.rs`, `activity.rs`, `settings_slot.rs`, `view_slot.rs`, `outlet.rs`, `keys.rs`, `bench.rs`,
`images/{mod,loader,pipeline,types,slots,eviction,fit,spill,local}.rs`, `i18n/{mod,catalog,pair_label,plural}.rs`,
`route/{mod,address,guards,keys,legacy,pattern,place}.rs`, `glass/setting.rs`. FAC : `lib.rs`, `client.rs`, `error.rs`,
`json.rs`, `local.rs`, `native.rs`, `transport.rs`, `typed.rs`, `bridge/{mod,collate,memory}.rs`, `types/mod.rs`.
BIN : `octave_launch.rs`. CORE : `text/{clock,when}.rs`, `library/cards/image_url.rs` (l. 1-110).

**Parcourus par `rg` seulement** (constantes, `Duration`, minuteries, `env::var`, `reqwest`, fichiers, `tentacle_client::`,
`device::`) — KIT : `rail/*`, `bar.rs`, `debug.rs`, `debug/*`, `playback/*` (lu par un autre agent), `page.rs`, `focus.rs`,
`wheel.rs`, `layers.rs`, `components/*`, `paint/*`, `motion/*`, `glass/*` (hors `setting.rs`), `theme/*`, `icons.rs`,
`images/{approach,diagnose,image_box,boxed,encoded,pins,owners,scope,glide,paint_layer,svg,trace,blur,pixels,raw}.rs`.
FAC : `types/*.rs` par extraction mécanique des `pub use` (862 types, 60 fonctions ou modules, 22 constantes),
`web/*` (en-têtes), `tests/door_parity.rs` (en-tête). BIN : `main.rs`, `allocator.rs`, `big_alloc.rs`, `code_pages.rs`,
`settings_slots.rs` (constantes et en-têtes). CORE : `door/`, `host/`, `session/`, `net/`, `capabilities/` (listes de
fichiers et `rg` ciblés seulement).

**Non lus** (consigne) : KIT `cards/`, `connectivity*`, `arrival.rs`. **Non lus faute de temps** : les corps de
`bridge/tests.rs`, `web/{worker,snapshot}.rs`, `big_alloc.rs`, `code_pages.rs`, `allocator.rs` ; le détail de
`CORE/host/*`, `session/*`, `capabilities/*`.

## 2. Constats A / A-bureau

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée dans core/ | coût |
|----|---------------|---------------|-------------------|------------------------|------|
| 1 | `KIT/engine/cache.rs:43`, `KIT/engine/resource.rs:104`, `KIT/engine/prefetch.rs:26` | **Le cache des réponses du moteur vit dans le kit** : réponse plus jeune que `fresh` servie sans rien demander, plus ancienne montrée puis rafraîchie derrière, rafraîchissement refusé = valeur gardée, 256 entrées au plus (la plus ancienne part), une seule demande d'avance en vol par clé. La durée `fresh` est donnée par CHAQUE page : 31 `Resource::cached` et 9 `prefetch` dans les zones, de 8 s à 1 h (ex. `tentacle-gpui-browse/src/reco/mod.rs:43` : 60 s). **A** | En partie, et pas d'accord : `CORE/discovery/reco_query.rs:15` (`RECO_PAGE_STALE_TIME_MS` = 5 min, contre 60 s dans la vue), `CORE/library/remote/libraries_memo.rs:17` (5 min), `CORE/library/remote/cards.rs:29-30` (60 s, 10 min) | `CORE/door/` : la fraîcheur par intention (table fermée), puis le cache lui-même derrière `ask` | moyen (table de fraîcheur lue par le kit) ; gros (cache dans le moteur) |
| 2 | `KIT/session.rs:80` | Changement de session → TOUT le cache est oublié ; les autres invalidations (40 appels `invalidate*` dans les zones) sont décidées vue par vue, sur évènement. **A** (lié au n° 1) | non | `CORE/door/` : l'évènement dit quelles demandes il périme | moyen |
| 3 | `KIT/images/pipeline.rs:28` et `:31` | Relances d'une image en échec : 2 s, 8 s, 30 s, puis une par minute tant qu'elle sert ; un corps indécodable n'est plus retenté ; un échec qui ne sert plus est oublié (`KIT/images/eviction.rs:48`). **A** (testé : `images/retry_tests.rs`) | non (`CORE/net/retry.rs:20` ne vaut que pour les requêtes du moteur : 300, 700, 1 500, 4 000 ms) | `CORE/net/` (`image_retry.rs`), fonction pure `delay(failures)` | petit |
| 4 | `KIT/images/loader.rs:36`, `:41`, `:46`, `:52`, `:69`, `:139` | Le seul `reqwest` hors du moteur : client à part, 6 connexions (2 pour l'approche), délai total 30 s sans délai de connexion, agent « Tentacle TV - Desktop », `Accept` WebP/PNG/JPEG (pas AVIF, pas SVG). Un échec d'image ne dit rien au moteur. **C** pour le geste, **A** pour la politique | non : `CORE/net/policy.rs:19` (30 000 ms, même valeur, autre code) ; `core/crates/tentacle-core-native/src/http.rs:54` (délai de connexion 10 s, absent ici) | `CORE/net/policy.rs` (constantes d'image), ou les octets d'image par l'hôte HTTP du moteur | moyen |
| 5 | `KIT/glass/setting.rs:44` | « Liquid Glass dans Octave » absent du stockage = ALLUMÉ, quel que soit Tentacle. **A** | **DOUBLON** de `CORE/octave/mode/settings.rs:98` (`octave_liquid_glass_of`), qui dit AUTRE CHOSE : absent = la valeur de Tentacle | `CORE/octave/mode/settings.rs` (trancher, puis une seule règle) | petit |
| 6 | `FAC/bridge/collate.rs:34` (employé par `apps/desktop/crates/tentacle-gpui-shell/src/host.rs:106`) | Le tri de texte que le moteur demande à l'hôte : `PlainCollator` ignore la langue et les accents (« é » après « z »), `Base` ne replie que la casse. **A** (le geste d'hôte est C, la règle de tri est A) | non : `CORE/host/collation.rs:30-60` ne décrit que le contrat ; employé par `CORE/library/collection/{filter,favorites}.rs`, `admin/users_list/view.rs`, `family/candidates.rs`, `octave/lists/list_sort.rs` | `CORE/host/collation.rs` : un tri Unicode commun aux hôtes natifs (ou dans `tentacle-core-native`) | moyen |
| 7 | `KIT/i18n/mod.rs:22` et `apps/desktop/crates/tentacle-gpui-shell/src/engine_boot.rs:106` | Langue au premier lancement : `tentacle_language`, sinon FRANÇAIS — la langue du système n'est jamais lue. **A** | non (aucune règle `tentacle_language` dans `core/`) ; `CORE/text/when.rs:106` (`is_french`) refait la réduction fr/en de `KIT/i18n/mod.rs:30` | `CORE/text/` (`startup_language(stored, device_locale)`) | petit |
| 8 | `KIT/i18n/pair_label.rs:14` | Lecture de capacités dans le kit : cherche `account.pairTv` et `account.quickConnect` (clés en dur, filtre `available`) dans `FeaturesView`, puis appelle `pair_entry_with`. Sans essai. **A** | à moitié : `CORE/accounts/pair_entry.rs:103` a la règle, pas la lecture des capacités | `CORE/accounts/pair_entry.rs` (`pair_entry_of(&FeaturesView)`) | petit |
| 9 | `KIT/motion/billboard/backdrop.rs:33` | Une diapositive de la bannière attend 4 s au plus l'image de la suivante, puis passe (`SLIDE_WAIT_MS` du web). **A ?** — minuterie de comportement, mais d'un carrousel à la souris ; les autres durées de la bannière sont déjà dans le moteur. Testé (`backdrop_tests.rs`) | non (`CORE/library/home/billboard.rs` a `BILLBOARD_ROTATE_MS`, `_CROSSFADE_MS`, `_ENTRY_FADE_MS`, `_IDLE_MS`, pas celle-ci) | `CORE/library/home/billboard.rs` | petit |
| 10 | `KIT/components/toast.rs:20`, `:22`, `:24` | Un avis reste 4 s, 7 s avec une action ; trois à la fois au plus. Aucun genre d'avis (pas de durée propre à l'erreur). Sans essai. **A ?** — durée d'affichage d'un message, pas une animation | non | `CORE/library/health/` à côté des avis de connectivité, ou un petit module `notices` | petit |
| 11 | `KIT/route/legacy.rs:10` | Table des adresses héritées (`/family`, `/profile`, `/preferences`, `/libraries`, `/swipe`, `/setup`, `/profile/*`) et leurs cibles. **A-bureau**, pure, testée. Doute : le moteur ÉMET des adresses du web (`CORE/community/notification_route.rs`, `CORE/library/search/omnibox_lines.rs`), donc la grammaire des adresses est déjà partagée | à moitié : `CORE/accounts/settings_here.rs:72` (`settings_legacy_paths`, les rubriques des réglages seulement) | à côté de `settings_legacy_paths` si la TV ou le mobile reçoivent ces adresses | petit |
| 12 | `KIT/route/keys.rs:8` | « Une autre page ou la même » : sept premiers segments hors coquille, clé de groupe et de section. **A-bureau**, pure, testée, copie exacte de `apps/web/src/components/routeTransition/routeKeys.ts:18` | non | reste | — |
| 13 | `KIT/route/guards.rs:18` | Quatre redirections de gardes au plus par navigation. **A-bureau**, testée | non | reste | — |
| 14 | `KIT/glass/setting.rs:53` | Réglage Liquid Glass : allumé d'office sur un Mac capable, bascule unique de la 1.50.0 (marque `tentacle_liquid_glass_default_on`). **A-bureau**, pure, testée, identique à `apps/web/src/theme/liquidGlass.ts:33`. Doute : la clé est aussi celle du mobile | non | reste (ou `CORE/accounts/` si le mobile prend la même bascule) | — |
| 15 | `KIT/images/eviction.rs:25`, `KIT/images/mod.rs:73`, `:76`, `:83`, `KIT/images/spill.rs:34`, `KIT/images/approach.rs:17`, `:21`, `KIT/images/loader.rs:29` | Politique mémoire des images : 8 Mo de pixels inutilisés, 8 Mo d'octets encodés, 30 s d'âge, purge toutes les 5 s, 256 Mo sur disque, chargement à 400 px de l'écran, relâche à 800 px, deux décodages à la fois. **A-bureau** (propre à GPUI), parties pures testées (`slots`, `spill`, `pins`, `approach`) | non | reste | — |
| 16 | `KIT/activity.rs:85` | La page d'arrivée est retenue tant que SES premiers chargements courent (`pageSettled.ts`). **A-bureau**, testée | non | reste | — |
| 17 | `KIT/components/switch.rs:59` | Un clic d'interrupteur que l'appelant ne confirme pas est oublié après 5 s. **A-bureau**, testée | non | reste | — |
| 18 | `KIT/wheel.rs:23` à `:27` | À qui revient un geste de molette (28 ms pour « même geste », rapport 1,9, plancher 6). **A-bureau**, pure, testée | non | reste | — |
| 19 | `KIT/debug/platform.rs:82` | Ce que le menu de débogage montre selon la plateforme. **A-bureau**, pure, testée par plateforme | non | reste | — |
| 20 | `BIN/octave_launch.rs:15` et `:71` | Arrivée dans Octave au lancement : seulement depuis `/`, `/login` et `/who-is-watching` passent avant, toute autre page annule. Machine écrite dans l'assemblage, ni pure ni testée. **A-bureau** (la décision « Octave ou non » est dans `tentacle-gpui-octave::launch`, autre zone) | non vérifié | une fonction pure à côté de la règle d'Octave | petit |
| 21 | `KIT/package.rs:13` | Lecture du numéro de build compilé. **A-bureau**, pure, testée | non | reste | — |

Total : **10 A** (8 fermes, 2 « A ? ») — 6 petits (n° 3, 5, 7, 8, 9, 10), 4 moyens (n° 1, 2, 4, 6), le n° 1 devenant
gros si le cache entre dans le moteur — et **11 A-bureau**, dont un seul sans essai (n° 20).

Ce que la zone fait BIEN : aucune adresse d'image n'est construite dans le kit (elles viennent du moteur) ; les dates,
l'horloge d'un média et l'âge relatif sont la règle de `CORE/text/` (`KIT/when.rs` n'est qu'un adaptateur : fuseau de
l'appareil, langue, clés i18n) ; la session et les capacités sont LUES du moteur (`KIT/engine/mod.rs:58-66`), jamais
recalculées ; aucun délai d'expiration ni relance d'intention dans le pont.

## 3. Appels hors de la porte

| fichier:ligne | ce qu'il fait | classe |
|---------------|---------------|--------|
| `KIT/images/loader.rs:139` | `reqwest` GET d'une image (adresse donnée par le moteur), sur l'environnement tokio du moteur | C + politique A (n° 4) |
| `KIT/images/loader.rs:117` | `std::fs::read` d'une vignette `file://` (titres gardés hors ligne) | C |
| `KIT/images/spill.rs:57`, `:113`, `:128` | cache disque des images décodées : `<dossier>/<clé>.px` (largeur, hauteur en u32 LE, puis BGRA), écrit en `.part` puis renommé, élagué au-delà du budget | C + A-bureau (n° 15) |
| `KIT/i18n/catalog.rs:28` | `include_str!` des tables `generated/{fr,en}.json` | B |
| `KIT/when.rs:9`, `:15`, `:26` | appelle `format_when`, `iso_date_ms`, `format_day_text` du moteur (fonctions, pas des intentions) | règle dans core, hors porte |
| `KIT/rail/held.rs:52` | appelle `held_row_view` du moteur ; l'état du survol (photographie, dernières versions) est tenu par la vue, sans essai | règle dans core, hors porte |
| `KIT/i18n/pair_label.rs:25` | appelle `pair_entry_with` | règle dans core, hors porte (+ n° 8) |
| `KIT/motion/billboard/timing.rs:9` à `:15` | lit `BILLBOARD_*_MS` du moteur | constantes du moteur |
| `KIT/components/page_problem.rs:9` | `detail_text`, `js_number_string`, `problem_copy_text` | règle dans core, hors porte |
| `BIN/code_pages.rs:68`, `:134` | lit `/proc/self/statm`, `/proc/self/pagemap` | C |
| `FAC/bridge/mod.rs:44` | services d'hôte du moteur (stockage, coffre, identité, tri) | C (+ n° 6) |

**La façade réexporte des règles, contre sa propre consigne** (`FAC/types/mod.rs:5-6` : « Jamais une fonction ni un
module entier »). Relevé mécanique des `pub use` de `FAC/types/*.rs`, avec le nombre de fichiers du bureau qui s'en
servent :

- `accounts.rs` : `pair_entry` (2), `pair_entry_with` (3), `quick_connect_outcome_key` (1), `resolve_data_saver` (1),
  `DATA_SAVER_STORAGE_KEY` (1).
- `admin.rs` : `is_private_ipv4`, `plan_ports`, `admin_filter_countries`, `admin_is_http_url`, `admin_button_status`,
  `admin_format_clock`, `admin_humanize_reason`, `admin_live_position_ticks`, `rights_bits_from_mbps`,
  `rights_mbps_from_bits`, `user_family_rights`, `user_octave_rights`, `admin_medium_date_time`, `iso_date_ms` (3),
  `SYNC_PLAY_ACCESS`, `USER_RIGHTS_FIELDS` ; `INVITE_EXPIRY_HOURS_LIMIT` et `INVITE_MAX_USES_LIMIT` (0 emploi).
- `community.rs` : `stats_percent`, `stats_watch_time`, `analyze_rhythm`, `heat_level`, `nice_axis`.
- `discovery.rs` : `reco_visit`, `reco_elision` (module), `COLD_START_TARGET`.
- `extensions.rs` : `names` (module), `progress_at`, `state_text` (3), `season_pick`, `title_key` (14),
  `title_media_type` (2).
- `family.rs` : `candidate_view`, `pick_poster_invitation`, `profile_color_stops` (2), `guest_parental_none`,
  `parental_model` (module, 9).
- `library.rs` : `search_labels`, `search_highlight`, `search_text` (modules), `held_row` (0), `held_row_view` (2),
  `billboard_activity`, `billboard_idle`, `remaining_in_cycle` (0), `CARD_STATUS_ORDER` (3), `BILLBOARD_*_MS`.
- `octave.rs` : `stored_crossfade_ms`, `CROSSFADE_{DEFAULT_MS,MAX_S,MIN_S,STORAGE_KEY}`.
- `playback.rs` : `js_number_string` (2), `detail_text` (2), `page_problem_of_refusal` (2), `problem_copy_text` (2),
  `BEFORE_END_MAX_RULES`, `NEXT_BEFORE_END_{PERCENT,SECONDS}_{MIN,MAX}`.
- `rapid.rs` : `RAPID_QR_QUIET_ZONE`. `session.rs` : `server_address_label` (3).
- `text.rs` : `civil_from_days`, `civil_time`, `days_from_civil`, `media_clock`, `media_clock_ms`, `format_day_text`,
  `format_when` ; `month_long`, `month_short`, `UNKNOWN_CLOCK` (0 emploi).

Ces règles restent du code de `core/` : le bureau ne diverge pas. Le risque est ailleurs : `FAC/tests/door_parity.rs:1-3`
dit que les clients React Native passent par le JSON (`Core::dispatch`). Une règle qui n'existe que comme fonction Rust
leur est inaccessible. Sondage (heuristique `rg`, à confirmer) : `format_when` n'est appelée par aucune porte (ses seuls
appelants dans `CORE` sont `text/when.rs` et ses essais), `held_row_view` non plus (la porte a `CardsIntent::HeldRow`,
`CORE/library/cards/door.rs:118`, que le bureau n'emploie pas) ; idem, a priori, pour `pair_entry_with`,
`billboard_activity`, `stats_*`, `admin_*`, `media_clock`, `server_address_label`, `page_problem_of_refusal`.

**Les vues contournent la façade** (hors zone, cité pour le coordinateur) : `tentacle-gpui-player` et
`tentacle-gpui-offline` importent `tentacle_core::…` directement — ex.
`apps/desktop/crates/tentacle-gpui-player/src/stage/outage.rs:14`,
`apps/desktop/crates/tentacle-gpui-player/src/session/still_watching.rs:16`,
`apps/desktop/crates/tentacle-gpui-offline/src/pages/bulk.rs:8`,
`apps/desktop/crates/tentacle-gpui-offline/src/driver/mod.rs:35-39` (qui emploie aussi `ask_raw`, 4 fois). Et
`apps/desktop/crates/tentacle-gpui-accounts/src/pair/expiry.rs:7` et `:18` redéfinissent `days_from_civil` et
`civil_from_days`, que la façade réexporte déjà.

**Intentions du moteur que le bureau n'emploie jamais** — heuristique : recherche littérale de `Enum::Variante` dans
`apps/desktop/crates/tentacle-gpui*` et `tentacle-updater`. Une variante construite autrement (import `use Enum::*`,
alias) y échappe ; deux alias vérifiés (`WtAffinityIntent`, `LibraryBrowseIntent`) sont bien employés. Résultat : 105
énumérations `*Intent`, 936 variantes, **552 jamais écrites dans le bureau**, 37 énumérations jamais citées ; 20
énumérations ne sont même pas réexportées par la façade.

- Règles pures offertes par la porte pour un client JSON, que le bureau obtient autrement (intention composite ou
  fonction directe) : `HomeIntent` (16), `HeroIntent` (5), `DetailIntent` (10), `CatalogIntent`, `CollectionIntent`,
  `GroupsIntent`, `SearchIntent`, `HealthIntent` (8), `PlaybackPlanIntent` (5), `PlaybackSegmentsIntent` (10),
  `PlaybackTrackingIntent` (9), `PlaybackRecoveryIntent` (7), `PlaybackDeviceIntent` (6), `PlaybackOutageIntent` (9),
  `FamilyRulesIntent` (28 sur 31), `TitlesIntent` (23), `ExtSearchIntent` (15), `UserRightsIntent`,
  `SettingsCatalogIntent`, `OctaveIntent` (55 sur 56 : le bureau passe visiblement par une autre énumération).
  Personne hors de `core/` ne les appelle aujourd'hui (`rg` de `HomeRowsReconcile`, `PlanStream`, `HeroPick` : `core/`
  seul). Ce n'est pas du code mort si la TV et le mobile s'y branchent ; c'est du code que le bureau n'éprouve pas.
- Sans objet sur le bureau : `SetupIntent` et ses trois filles (assistant d'installation), `TvServerIntent`,
  `RailIntent` (rail de la TV), `ProbeIntent`.
- À regarder de près, parce que le bureau devrait peut-être les envoyer : `SessionIntent::NetworkChanged`,
  `JellyfinRouteFailed`, `JellyfinRoute` ; `CapabilitiesIntent::Refresh` ; `AppUpdateIntent::SetPlaying` ;
  `ConnectivityIntent::View` ; `OfflineKeepIntent::PauseAll` et `ResumeAll` ; `AccountPrefsIntent::Hints` ;
  `CommunityIntent::NotificationsList`, `NotificationsUnread`, `TicketsList`, `ShareItem` ; `AdminIntent` (12 sur 40 :
  `Attention`, `JellyfinAdvice`, `ServerUpdate`, `UpdateCommands`, `Sessions`, `Invites`, `RemotePlan`,
  `RemoteVerdict`, `ImpersonationStop`, `ImpersonationState`, `DatabaseMigration`, `Remigrate`).

## 4. Clés de stockage

| clé | fichier:ligne | format | TypeScript |
|-----|---------------|--------|------------|
| `tentacle_liquid_glass` | `KIT/glass/setting.rs:20` (lue `:67`, `:116` ; écrite `:124` ; retirée `:71`) | `"true"` / `"false"` ; absente = allumé sur un Mac capable | même clé, même format : `apps/web/src/theme/liquidGlass.ts:18` (`String(next)`) ; préchargée par le mobile (`apps/mobile/src/storage/RNStorageAdapter.ts:17`) |
| `tentacle_liquid_glass_default_on` | `KIT/glass/setting.rs:22` (lue `:68`, écrite `:72`) | `"1"` | même clé, même valeur : `apps/web/src/theme/liquidGlass.ts:20` |
| `tentacle_octave_liquid_glass` | `KIT/glass/setting.rs:24` (lue `:75`, écrite `:96`) | `"true"` / `"false"` ; absente = allumé | même clé : `packages/shared/src/octave/octaveDeviceSettings.ts:20`. Même format, mais le DÉFAUT diffère selon la source (section 6, écart 1) |
| toute clé `tentacle_*` | `KIT/device.rs:33`, `:37`, `:43` | passe-plat vers le stockage de l'app (celui du moteur) ; aucun format ici | chaque zone y lit ses clés (`tentacle_theme_mode`, `tentacle_language`… : autres zones) |

Hors stockage : le cache disque des images (`<clé>.px`, propre au bureau) ; les variables de banc
`TENTACLE_IMAGE_CACHE_MB`, `_ENCODED_MB`, `_DISK_MB`, `_DECODES`, `_GHOST`, `TENTACLE_NET_TRACE`, `TENTACLE_DEBUG_MENU`,
`TENTACLE_MODAL_BLUR`, `TENTACLE_GLASS_STYLE`, `TENTACLE_SURFACE_STYLE`, `TENTACLE_MENU_BOX`, `TENTACLE_CODE_RELEASE`.

## 5. B et C

- `KIT/components/*`, `paint/*`, `theme/*`, `icons.rs`, `focus.rs`, `layers.rs` : présentation (hors n° 10 et 17).
- `KIT/motion/*` : présentation ; les durées de la bannière viennent du moteur (hors n° 9).
- `KIT/glass/*` (hors `setting.rs`) : présentation et verre natif (C).
- `KIT/rail/*` : présentation (entrée d'une rangée : 20 % visibles, 450 ms, abandon à 2 s ; pas de flèche de 600 px ou
  85 %) ; la rangée tenue applique la règle du moteur.
- `KIT/page.rs`, `bar.rs`, `settings_slot.rs`, `view_slot.rs`, `outlet.rs` : plomberie de présentation, aucune règle.
- `KIT/when.rs`, `i18n/catalog.rs` : formatage d'un texte déjà décidé.
- `KIT/keys.rs` : libellé et frappe du raccourci selon le clavier (C, une table de trois lignes).
- `KIT/bench.rs`, `debug.rs`, `debug/registry.rs` : outillage de banc et de débogage.
- `KIT/playback/*` : relais entre zones (lu par un autre agent ; rien n'y est ressorti au `rg`).
- `KIT/runtime.rs`, `device.rs` (fuseau, mouvement réduit, espace libre) : C.
- `KIT/images/{svg,blur,pixels,raw,paint_layer,glide,fit,local,diagnose,trace}.rs` : décodage et dessin (C et B).
- `FAC/{client,transport,local,json,native,typed,error}.rs`, `bridge/{mod,memory}.rs` : transport, aucune règle, aucune
  relance, aucun délai. `FAC/web/*` (453 lignes) : hôte wasm du web Rust mis de côté — non compilé pour le bureau.
- `BIN/{main,allocator,big_alloc,code_pages,settings_slots}.rs` : assemblage et mémoire du processus (C).

## 6. Rust ≠ TypeScript

1. **« Liquid Glass dans Octave », valeur par défaut.** `CORE/octave/mode/settings.rs:98` : absent = la valeur de
   Tentacle — comme `packages/shared/src/octave/octaveDeviceSettings.ts:23`, employé par le mobile
   (`apps/mobile/src/octave/settings/octaveSettings.ts:45`). Mais `apps/web/src/theme/octaveAppearance.ts:30` : absent =
   allumé, et `KIT/glass/setting.rs:44` suit le web. Deux règles TypeScript qui se contredisent, le moteur a pris l'une,
   le bureau l'autre. Visible : Tentacle sans verre et clé d'Octave absente → verre allumé dans Octave sur le bureau,
   alors que la réponse du moteur (`CORE/octave/door/device_settings.rs:110`) dit « coupé ».
2. **Tri des textes.** `FAC/bridge/collate.rs:34` contre `Intl.Collator` / `localeCompare` (7 fichiers de
   `packages/shared/src` hors essais). Visible : dans Mes favoris triés par nom, « Élite » passe après « Zorro » sur le
   bureau, sous « E » ailleurs ; même effet sur la liste des utilisateurs, les candidats de la Famille, les listes
   d'Octave. Le fichier le dit lui-même (`:7` : « le bureau le remplacera »).
3. **Langue au premier lancement.** `apps/web/src/main.tsx:86` : `tentacle_language`, sinon `detectLanguage()`
   (`packages/shared/src/i18n/index.ts:72`, la langue du navigateur). Bureau : `tentacle_language`, sinon français
   (`apps/desktop/crates/tentacle-gpui-shell/src/engine_boot.rs:106`, `KIT/i18n/mod.rs:22`). Visible : un système en
   anglais ouvre le bureau en français, le web et le mobile en anglais.
4. **Avis.** `apps/web/src/components/Toast.tsx:33` : succès et information 4 000 ms, erreur 6 000 ms ;
   `apps/web/src/contexts/ToastContext.tsx:22` : quatre visibles. `KIT/components/toast.rs:20` et `:24` : 4 000 ms pour
   tous, trois visibles. Avec action : 7 000 des deux côtés (`Toast.tsx:34`, `toast.rs:22`).
5. **Relances d'image.** `apps/web/src/components/cards/CardImage.tsx:15` : 2 s, 8 s, puis abandon.
   `KIT/images/pipeline.rs:28-31` : 2 s, 8 s, 30 s, puis une par minute. Écart voulu et commenté.
6. **Réduction fr/en**, trois écritures : `packages/shared/src/i18n/index.ts:90` (`startsWith("fr")`, sensible à la
   casse), `KIT/i18n/mod.rs:30` (minuscules, espaces retirés), `CORE/text/when.rs:106` (insensible à la casse).
   « FR-fr » : anglais pour le TypeScript, français pour les deux Rust. Sans effet en pratique.
7. **Taille des images demandées à Jellyfin** (hors zone, à vérifier) : `packages/api-client/src/jellyfin/urlBuilder.ts:46-48`
   multiplie par la densité de l'écran et plafonne la qualité ; `CORE/library/cards/image_url.rs:6` attend des pixels
   RÉELS, et les zones passent des constantes — `apps/desktop/crates/tentacle-gpui-browse/src/ask.rs:13`
   (`poster_height: 450`), `apps/desktop/crates/tentacle-gpui-detail/src/ask.rs:155-157`,
   `apps/desktop/crates/tentacle-gpui-shell/src/witness.rs:17-19`. Si la densité n'y est pas comptée, une affiche est
   demandée moins fine qu'elle n'est dessinée sur un écran à l'échelle 2. Je n'ai pas lu ces appelants.
8. **Adresses héritées.** `KIT/route/legacy.rs:17` envoie `/profile` vers `/settings/playback` ; le web garde une page
   (`apps/web/src/App.tsx:231`). Voulu (bureau). Le reste de la table est celui d'`App.tsx:147`, `:175`, `:181`, `:230`,
   `:306`.

D'accord des deux côtés : pluriel fr/en (`KIT/i18n/plural.rs:7`), clés et bascule du Liquid Glass de Tentacle, clés de
transition de page, 4 s d'attente d'une diapositive (`apps/web/src/components/hero/useLoadedSlide.ts:5`).

**Parité** (`core/parity/`) : `text/` a `mediaClock`, `when`, `whenDay` — les dates et l'horloge sont prouvées contre
`Intl`. `capabilities/` n'a que `resolve` ; `session/` que `normalize_server_url` et `rapid_codes` : rien pour
`address_label`, la route Jellyfin, le jumelage. Aucun dossier `host` : le tri de texte n'a aucun cas de parité.
`octave/mode.cases.json` (l. 354-361) prouve le défaut du Liquid Glass d'Octave contre `shared`, donc contre la règle
que le bureau n'applique pas. Doublons internes au moteur relevés en passant : `format_position`
(`CORE/library/detail/watch_state.rs:50` et `CORE/playback/tracking/watch_state.rs:56`), `format_database_version`
(`CORE/admin/services_page.rs:90` et `CORE/admin/activity.rs:45`), `format_clock`
(`CORE/admin/session_rules/format.rs:7`) à côté de `media_clock` (`CORE/text/clock.rs:13`).

## 7. Ce qui ne passe par aucune règle testée

Aucun essai (`rg` de `#[test]` et `#[cfg(test)]` dans le fichier) :

- `KIT/engine/cache.rs`, `resource.rs`, `prefetch.rs` : fraîcheur, rafraîchissement refusé, éviction à 256, demande
  d'avance unique — le patron de TOUS les écrans.
- `KIT/session.rs` : oubli du cache au changement de session.
- `KIT/i18n/mod.rs` (ordre de recherche : forme du pluriel, clé nue, `_other` ; repli sur l'autre langue puis la clé ;
  interpolation), `plural.rs`, `pair_label.rs` ; aucun essai d'i18n non plus dans `apps/desktop/crates/tentacle-gpui-kit/tests`
  (dossier absent).
- `KIT/when.rs` (`ago_text`), `KIT/components/toast.rs`, `KIT/images/eviction.rs` (budget, âge, ordre d'éviction).
- `KIT/route/mod.rs` (historique, retour, avance) et `route/place.rs` (« la page reste en place »).
- `KIT/rail/held.rs` (l'état du survol autour de la règle du moteur), `KIT/playback/{mod,farewell}.rs`.
- `BIN/octave_launch.rs` (machine d'arrivée dans Octave).
- `FAC/bridge/collate.rs` : aucun essai dans le fichier ; `bridge/tests.rs` l'emploie, je n'ai pas lu ce qu'il y prouve.
