# Zone « PiP et natif de la vidéo » — audit « le bureau utilise-t-il le moteur ? »

Dépôt W = `/Users/damienrouge/Desktop/Projet - local/Tentacle-TV/.claude/worktrees/v4k-coeur-0eea55`.
Dans ce fichier, `P/` abrège `apps/desktop/crates/tentacle-gpui-player/src/` (hors du tableau des constats, où les
chemins sont entiers). Lecture seule : aucune compilation, aucun essai lancé — « testé » veut dire « un `#[test]`
existe dans le fichier ou son fichier d'essais », pas « je l'ai vu passer ».

## Verdict en trois phrases

La zone est, comme attendu, surtout de l'adaptateur (C) et des règles de fenêtre (A-bureau), et ces règles sont
presque toutes PURES, testées et hors de la vue : le PiP en est le bon exemple (`pip/rules.rs`, `geometry.rs`,
`resize.rs`, `docked.rs`, `flight.rs`, `remembered.rs`). Le lecteur ne décide d'AUCUN transcodage ni repli de flux :
il exécute une `LoadRequest` que la séance tient du moteur, et le bureau se déclare au moteur par un simple nom
(`PlaybackProfileRequest::Mpv`). Ce qui manque à `core/` tient en une poignée de petites règles du MOTEUR mpv
(budget de réserve et reprises réseau, garde d'après-saut, horloge datée de Watch Together, codes d'erreur) et de la
visionneuse de bandes-annonces (reprises, composition de la liste) : une TV ou un mobile sous mpv les réécriraient.

## 1. Couverture

**Lus en entier** (bureau) : `P/pip/{mod,rules,geometry,resize,docked,flight,remembered,loading}.rs` ;
`P/hardware_decoding.rs`, `P/hooks.rs`, `P/background_mac.rs`, `P/hdr/mod.rs` ;
`P/video/{mod,reserve,gpu_choice,load,options,inner,player,translate,host,subtitles,slot,diagnose,ending}.rs` ;
`P/video/mpv/{seek_guard,heaps,clock}.rs` ; `P/preview/{mod,types,options,stage,events,letterbox,view}.rs` ;
`P/trailer/{mod,source,view}.rs` ; `P/media_session/{mod,hub}.rs` ; `P/debug_actions/{verdict,failures}.rs`.

**Lus en partie** : `P/debug_actions.rs` (1-60), `P/debug_actions/test_page.rs` (1-60), `P/video/mpv/events.rs`
(20-80), `P/pip/linux_corner.rs` (44-68), `P/pip/linux_window_tests.rs`, `P/pip/linux_docked.rs` (20-30),
`P/video/pip_flight.rs` (36-50), `P/video/pip_linux.rs` (30-44) ; hors zone mais nécessaires : `P/stage/pip.rs`
(35-62), `P/stage/hdr_steps.rs` (1-45), `P/session/engine.rs` (85-115).

**Parcourus par `rg` seulement** (constantes, minuteries, appels aux règles pures, clés, E/S) :
`P/pip/{linux_window,linux_flight,macos_docking,macos_geometry,macos_host,macos_observe,macos_ops,macos_window,
windows_geometry,windows_hooks,windows_ops,windows_window,view,view_buttons,view_carry,view_input,view_pull,overlay,
resize_tests}.rs` ; `P/video/pip_{docked,flight,glide,link,linux,motion,popup,resize,screen,state,swap}.rs` ;
`P/video/surface/**` (11 fichiers) ; `P/video/mpv/{core,events,ffi,node,render_gl,render_sw,shot,trace,linux_probe,
mod}.rs` ; `P/video/{tests,vulkan_driver}.rs` ; `P/hdr/windows.rs` ; `P/media_session/{smtc,hub_tests}.rs` ;
`P/preview/render.rs` ; `P/trailer/tests.rs` ; `P/debug_actions/{sections,tests}.rs` et leurs sous-dossiers d'essais.

**Non lus** : le corps des surfaces natives (`video/surface/**`), de `mpv/{core,ffi,render_*}`, de `hdr/windows.rs`
et de `media_session/smtc.rs` au-delà des recherches ; les exemples de banc (`examples/player_bench/`).

**Moteur** : `core/crates/tentacle-core/src/playback/engines/{capabilities,mod}.rs`, `playback/device/{engines,
mpv_guard}.rs`, `playback/device/lite.rs` (125-149), `playback/open/built.rs` (100-160),
`discovery/preview/timing.rs`, `discovery/trailer_preview_settings.rs` lus ; le reste de `playback/` et de
`discovery/` par `rg`. **TypeScript** : `apps/web/src/pictureInPicture/pipGeometry.ts`,
`packages/shared/src/trailers/preview/{previewTiming,previewDelay}.ts` lus ; `packages/shared/src/playback/
engineCapabilities.ts`, `packages/tv-core/src/cards/trailerPreviewTv.ts`, `apps/web/src/lib/{hardwareDecoding,
hdrPreference}.ts`, `apps/web/src/hooks/mpvClock.ts`, `apps/tv/android/.../mpv/MpvOptions.kt` (1-80) par extraits.

## 2. Constats A / A-bureau

| n° | fichier:ligne | ce qui décide | déjà dans core/ ? | place visée dans core/ | coût |
|----|---------------|---------------|-------------------|------------------------|------|
| 1 | `apps/desktop/crates/tentacle-gpui-player/src/trailer/source.rs:16` (et `:18`, boucle `:63-85`) | **A.** La visionneuse redemande un flux « en préparation » 3 fois au plus (`TITLE_RETRIES`), en attendant ce que dit le serveur plafonné à 4 000 ms (`MAX_RETRY_WAIT_MS`). | Non pour cette boucle. La machine d'aperçu du moteur a d'autres valeurs : `max_retries: 2.0` (`core/crates/tentacle-core/src/discovery/preview/timing.rs:69`), plafond 10 000 ms (`:66`). Deux politiques de reprise pour la même route. | `discovery/trailer_preview_title.rs` : une intention « flux de la visionneuse » qui attend elle-même, ou la règle `retry` exposée | petit |
| 2 | `apps/desktop/crates/tentacle-gpui-player/src/trailer/mod.rs:121` | **A.** Composition de la liste de la visionneuse : entrées du catalogue dans l'ordre, puis les `remote` absentes (dédoublonnage par adresse), bandes-annonces Jellyfin écartées (`:109`) ; vidéo montrée d'abord = clé demandée, sinon cible du bouton, sinon la première. Pure, testée (`trailer/tests.rs:31`, `:51`), mais dans la crate. | Non (le moteur ne décide que `FicheTrailers.target`, `discovery/trailer_target.rs`). | `discovery/trailer_target.rs` (ou `trailers.rs`) : `viewer_choices` rendu avec `FicheTrailers` | petit |
| 3 | `apps/desktop/crates/tentacle-gpui-player/src/trailer/mod.rs:98` (et `:103`) | **A.** Adresse publique d'une vidéo construite à la main (`https://www.youtube.com/watch?v={id}`, `https://www.dailymotion.com/video/{id}`). | **DOUBLON** de `core/crates/tentacle-core/src/discovery/trailer_target.rs:56` (YouTube : même forme). Dailymotion : pas trouvé dans `core/`. Troisième copie dans `apps/desktop/crates/tentacle-gpui-detail/src/media/extras_online.rs:93` (hors zone). | `discovery/trailer_target.rs` : l'adresse publique portée par chaque `TrailerEntry` | petit |
| 4 | `apps/desktop/crates/tentacle-gpui-player/src/trailer/source.rs:33` | **A.** Lecture de la clé d'un titre absent (`movie:603`, `tv:1399` → identifiant TMDB > 0 et type) ; toute autre forme : rien. Testée (`trailer/tests.rs:59`). | Non : le moteur n'a que les libellés (`discovery/trailer_preview_title.rs:31-32`), pas la lecture de la clé. | `discovery/trailer_preview_title.rs` : l'intention accepte la clé telle quelle | petit |
| 5 | `apps/desktop/crates/tentacle-gpui-player/src/video/mpv/clock.rs:22` (et `:24`, `pick_sample` `:56`, `position_at` `:73`) | **A.** Position DATÉE que Watch Together lit : l'horloge du son si elle a moins de 400 ms et s'écarte de moins de 1 s de l'image, sinon l'image ; jamais une mesure d'avant un changement d'allure. Pure, testée (3 essais). | Non (`rg` : rien dans `core/`). Le moteur a `watch_together::transport` (`WtPlayerFacts`), qui REÇOIT cette position. | `watch_together/transport` (ou `playback/engines`, « horloge d'un moteur à deux horloges ») | petit |
| 6 | `apps/desktop/crates/tentacle-gpui-player/src/video/ending.rs:45` | **A.** Codes d'erreur de mpv traduits dans la liste fermée du lecteur : −13 → `MediaMissing` si le flux est local, sinon `Network` ; −18 à −16 → `Unsupported` ; −15 à −14 → `EngineFailed` ; le reste `Unknown`. **Aucun essai.** | Non (`rg LOADING_FAILED`, `-13` : rien dans `core/playback`). | `playback/problems` ou `playback/recovery` (le diagnostic part de ce code) | petit |
| 7 | `apps/desktop/crates/tentacle-gpui-player/src/preview/letterbox.rs:8` (et `:9`, `sample` `:12`) | **A.** Grille d'échantillonnage de la première image d'un aperçu : 64 × 144, moyenne par case, puis la règle du moteur. La règle de rognage est bien au moteur ; la grille (dont dépend le résultat) est recopiée ici. | Partiel : `letterbox_crop_scale` est dans `core/crates/tentacle-core/src/discovery/preview/letterbox.rs` ; la grille n'y est pas. | `discovery/preview/letterbox.rs` : `sample(pixels, w, h)` et ses deux constantes | petit |
| 8 | `apps/desktop/crates/tentacle-gpui-player/src/preview/stage.rs:21` | **A.** Le lecteur d'aperçu partagé est détruit après 30 s sans aperçu (`IDLE`). | Non (`rg idle` : rien dans `discovery/preview`). | `discovery/preview/timing.rs` (`PreviewTiming.player_idle_ms`) | petit |
| 9 | `apps/desktop/crates/tentacle-gpui-player/src/video/reserve.rs:41` (`:43`, `:46`, `:53`, `:55-56`, `behind_bytes_for` `:61`) et `apps/desktop/crates/tentacle-gpui-player/src/preview/options.rs:32` (`:33-35`) | **A ?** Budget de la réserve de mpv : 30 s et 64 Mio devant, 32 Mio derrière, rien de prêté ; débit connu → 20 s derrière, entre 8 et 32 Mio ; aperçu : 10 s, 32 Mio, 0 derrière. Pure, testée (3 essais). Doute : c'est une règle de MÉMOIRE mesurée sur le bureau ; mais elle vaut pour tout mpv, et les autres en ont déjà chacun une différente (voir § 6). | Partiel : le moteur porte déjà des options de mpv, pour le mode Lite seulement (`core/crates/tentacle-core/src/playback/device/lite.rs:146-147` : 32 Mio / 8 Mio). | `playback/engines` (ou `playback/device`) : `mpv_reserve(bitrate, usage)` rendue avec l'ouverture | petit |
| 10 | `apps/desktop/crates/tentacle-gpui-player/src/video/options.rs:68` (`:71`, `:74`) | **A ?** Reprises réseau de mpv : `cache-pause-wait` 15 s, `network-timeout` 30 s, reconnexion 8 fois au plus, délai 5 s au plus. Ce sont des minuteries de comportement (« un flux coupé se reprend »). Doute : valeurs reprises telles quelles de la référence (`apps/web/src/hooks/mpvRuntime.ts:339`, `:368-369`), jamais réglées ailleurs. Essai : seulement « aucune option posée deux fois ». | Non. | Avec le n° 9 : `mpv_network_options()` | petit |
| 11 | `apps/desktop/crates/tentacle-gpui-player/src/video/mpv/seek_guard.rs:18` (`:20`, `:22`) | **A ?** Garde d'après-saut : pendant 4 s après un saut, l'écart son/image relu toutes les 50 ms ; au-delà de 0,25 s, UN réalignement sur la position du son. Machine à quatre états, pure, horloge injectée, 4 essais. Doute : elle corrige un défaut de mpv sur un HLS transcodé — précisément ce que mpv lit sur Android TV. Sans équivalent TypeScript. | Non. | `playback/engines` (règle d'un moteur mpv) | petit |
| 12 | `apps/desktop/crates/tentacle-gpui-player/src/trailer/mod.rs:53` | **A ?** Langue d'office de la visionneuse : `"fr"` quand l'appelant ne dit rien. Doute : un défaut de désérialisation, mais il choisit la piste et la liste. | Non. | Le moteur lit la langue du compte quand `lang` manque | petit |
| 13 | `apps/desktop/crates/tentacle-gpui-player/src/hdr/mod.rs:103` | **A-bureau.** Politique du HDR automatique (Windows seul) : contenu `pq`/`hlg` → écran déjà en HDR : transmettre ; sinon basculer si l'option l'autorise ; sinon tone-mapping ; une évaluation par plage. **Pas pure** (deux statiques, appels natifs dans la fonction) et **aucun essai**. | Non (et n'a pas à y être). | — : extraire `decide(gamma, allowed, display_active)` dans la crate | petit |
| 14 | `apps/desktop/crates/tentacle-gpui-player/src/hardware_decoding.rs:115` (`:150`, `:182`) | **A-bureau.** Liste `hwdec` par système et par pilote ; sous Linux avec pilote NVIDIA (ou carte inconnue), pas de H.264 matériel (`hwdec-codecs=hevc,av1,vp9`), 6 fils, `vd-lavc-dr=no`. `linux_list` et `linux_decoding_options` pures et testées ; `mpv_hwdec_value` lit `cfg!` et une statique (ses branches macOS et Windows ne sont vues que par `video/options.rs:127`). | Non (voir § « Déclaration au moteur »). | — | — |
| 15 | `apps/desktop/crates/tentacle-gpui-player/src/pip/rules.rs:16` (`:19`, `:21-22`, `width_limits` `:64`) ; `pip/geometry.rs:62-70` ; `pip/resize.rs:128` ; `pip/docked.rs:43-99` ; `pip/flight.rs:72` | **A-bureau.** PiP : vidéo de 256 × 144 au moins, marge 20, 60 % de l'écran flottant / 45 % de la fenêtre ancré (largeur ET hauteur), molette 10 % par cran (pincement × 3), ratio tenu, coin d'en face immobile, place = part de la course libre. **Pures, testées, hors de la vue, communes aux trois systèmes** pour `rules`, `geometry`, `resize`, `remembered` (macOS : `pip/macos_window.rs:187-210` ; Windows : `pip/windows_window.rs:157-170`, `pip/windows_hooks.rs:196` ; Linux : `pip/linux_window.rs:221`, `:246`). | Non (et n'a pas à y être). | — | — |
| 16 | `apps/desktop/crates/tentacle-gpui-player/src/pip/mod.rs:33` (`:35`) | **A-bureau, écart entre systèmes.** `docked` (place libre retenue) et `flight` ne sont compilés que sous Linux : le PiP ancré se porte où l'on veut et retient sa place sous Linux seulement ; sous macOS et Windows il reste au coin bas-droit (`pip/macos_window.rs:205`, `pip/windows_window.rs:166` → `rules::corner_placement`). La règle elle-même n'a rien de propre à Linux. | Non. | — | — |
| 17 | `apps/desktop/crates/tentacle-gpui-player/src/pip/geometry.rs:125` | **A-bureau, règle morte.** `initial_width` (ancré : 28 % de la fenêtre, 320 au moins ; flottant : le quart de l'écran entre 320 et 640) est testée (`:210`) mais n'est appelée nulle part ; la taille de départ réelle est une constante dans la scène, `apps/desktop/crates/tentacle-gpui-player/src/stage/pip.rs:21` (`PIP_SIZE = (480, 270)`, lue `:51`), sans essai. | Non. | — : brancher la règle testée, retirer la constante | petit |
| 18 | `apps/desktop/crates/tentacle-gpui-player/src/pip/linux_docked.rs:20` | **A-bureau.** Marge de la carte ancrée : `MARGIN + 4 − ombre` (10 points sous Linux), calculée dans l'adaptateur. Aucun essai dans ce fichier. | Non. | — : la poser dans `pip/docked.rs` | petit |
| 19 | `apps/desktop/crates/tentacle-gpui-player/src/video/pip_linux.rs:36` | **A-bureau.** Le coin du PiP FLOTTANT n'est retenu qu'en mémoire (`thread_local LAST_CORNER`), le temps de la session ; la place ancrée, elle, est gardée sur l'appareil. Règle du coin visé pure et testée (`pip/linux_corner.rs:54`, `pip/linux_window_tests.rs:11`). | Non. | — | — |
| 20 | `apps/desktop/crates/tentacle-gpui-player/src/media_session/hub.rs:19` (`:21`, `elect` `:156`) | **A-bureau.** Session média du système : la source qui joue passe devant, sinon la dernière à avoir réclamé ; position renvoyée si elle s'écarte de 1,5 s en lecture, 0,5 s sinon. Pure, horloge injectée, testée (`hub_tests.rs:56`, `:76`). Seul Windows a un système branché (`media_session/mod.rs:137`). | Non. | — | — |
| 21 | `apps/desktop/crates/tentacle-gpui-player/src/video/gpu_choice.rs:48` (`:66`) | **A-bureau (Linux).** mpv reprend la carte de la page seulement s'il y a au moins 2 nœuds de rendu DRM ; une carte logicielle ou sans pilote ne s'impose pas. `card_of` pure et testée ; `mpv_device` / `render_nodes` (lecture de `/sys/class/drm`, `:73`) sans essai. | Non. | — | — |
| 22 | `apps/desktop/crates/tentacle-gpui-player/src/video/diagnose.rs:30` (`:68`) | **A-bureau.** Verdict HDR sur le COUPLE `video-params/gamma` / `video-target-params/gamma` (`pq`, `hlg` = HDR) : `Real`, `ToneMapped`, `Unknown`, `Sdr`. **Pur, testé (2 essais), hors de la vue.** Il ne sert que la trace, le menu de débogage (`debug_actions/verdict.rs:63`, `:225`) et le banc — aucun écran de l'app. | Non : `core/playback/open/verdict.rs` est un autre verdict (l'ouverture). `video/translate.rs:2` dit « le verdict HDR est au moteur » : c'est faux, il est ici. | — | — |

### Déclaration au moteur — ce que la zone ne décide PAS

- **Capacités de décodage.** Le bureau se déclare par un nom : `tentacle_client::PlaybackProfileRequest::Mpv`
  (`P/session/watch.rs:184`). Le moteur en tire la déclaration FIXE `mpv_engine()`
  (`core/crates/tentacle-core/src/playback/profile/mpv.rs:34` → `playback/engines/capabilities.rs:118-141` : HEVC,
  H.264, AV1, VP9, tout le HDR, 8 canaux, TS). Aucun `shared_engine`, `with_hdr` ni `EngineCapabilities` n'est
  construit dans la crate. `hardware_decoding.rs` ne règle que la FAÇON dont mpv décode ; il ne déclenche ni
  transcodage ni repli.
- **Ce que la machine sait vraiment décoder n'arrive pas au moteur.** `hwdec-current` est gardé pour Réglages
  (`P/stage/hdr_steps.rs:40` → `P/hardware_decoding.rs:98`) et rien d'autre : pas d'équivalent bureau de
  `mpv_decoder_verdict` (`core/.../playback/device/mpv_guard.rs:71`, Android TV Lite). Un AV1 4K décodé en logiciel
  sur une machine faible n'est jamais converti. C'est la règle du TypeScript aussi (`mpvEngine` fixe,
  `packages/shared/src/playback/engineCapabilities.ts:72-77`) : pas un écart, un choix à connaître avant un mobile mpv.
- **HDR / Dolby Vision.** Le lecteur rend des FAITS (`P/video/translate.rs:135-145` : primaires, transfert, pic,
  `colormatrix == "dolbyvision"`) ; l'écran ne se déclare pas au moteur (mpv tone-mappe). Le badge de la scène lit la
  source du moteur (`P/stage/panels.rs:231`, hors zone).
- **Aperçu au survol.** Aucun délai dans `P/preview/` : le module n'est qu'un lecteur (ticket, première image, fin).
  Les temps (200 ms de survol, 100 ms pointeur arrêté, 800 ms par défaut) sont au moteur
  (`core/.../discovery/preview/timing.rs:49-70`, `discovery/trailer_preview_settings.rs:13-14`) et lus par le kit
  (`apps/desktop/crates/tentacle-gpui-kit/src/cards/preview/{ask,drive,video}.rs` — hors de ma zone, non audité ici).
- **Bande-annonce.** Le choix de la SOURCE (relais du serveur, piste, doublage) est au moteur
  (`DiscoveryTrailersIntent::{FicheTrailers,TrailerStream,TrailerPreviewTitle}` par `client.ask`,
  `P/trailer/source.rs:54`, `:70`, `P/trailer/view.rs:76`). Pas de repli vers un lecteur YouTube : sans flux, le
  message et le lien (`P/trailer/view.rs:207`, `:249`). La crate déclare ce qu'elle sait relayer
  (`playable: [Youtube, Dailymotion]`, `P/trailer/view.rs:74`).

## 3. Appels hors de la porte

| fichier:ligne | ce qu'il fait | classe |
|---------------|---------------|--------|
| `P/preview/letterbox.rs:6` (appel `:48`) | Appelle en direct `tentacle_core::discovery::preview::letterbox::letterbox_crop_scale` (fonction pure, sans E/S) — pas par `ask`. La crate dépend de `tentacle-core` (`apps/desktop/crates/tentacle-gpui-player/Cargo.toml:15`). | A (n° 7 : la grille doit rejoindre la règle) |
| `P/debug_actions/failures.rs:33` | Type `tentacle_core::library::health::outage::JellyfinHealthState` pour simuler une panne (menu de débogage). | C (type seul) |
| `P/media_session/smtc.rs:147-148` | Windows va chercher lui-même la pochette par son adresse (`RandomAccessStreamReference::CreateFromUri`) : une requête réseau faite par le système, hors du moteur. | C — à vérifier : l'adresse porte-t-elle un jeton ? |
| `P/video/load.rs:43-56` et `:63` | mpv ouvre le flux lui-même, avec les en-têtes de la `LoadRequest` (le moteur donne l'adresse et les en-têtes). | C |
| `P/video/gpu_choice.rs:73` | `read_dir("/sys/class/drm")` : compte les cartes. | C |
| `P/video/options.rs:113` | `Path::exists("/sys/module/nvidia")` tant que la carte n'est pas connue. | C |
| `P/video/mpv/trace.rs:34-35` | `TENTACLE_VIDEO_TRACE` : journal ajouté dans un fichier. Lu par `std::env` SANS la garde de banc (`hooks::bench_var`) : un binaire livré l'honore. Les propriétés secrètes sont listées (`:64`). | C (diagnostic) |
| `P/video/mpv/ffi.rs:175-205` | Chargement de libmpv (`TENTACLE_LIBMPV` par la garde de banc ; `HOME` pour le dossier de développement). | C |
| `P/video/vulkan_driver.rs:22` | Lit `VK_DRIVER_FILES` / `VK_ICD_FILENAMES` avant d'épingler le pilote du paquet (macOS). | C |
| `P/video/pip_swap.rs:70`, `:168` | `TENTACLE_PIP_TRACE` lu sans garde de banc (trace du PiP). | C (diagnostic) |
| `P/debug_actions/test_page.rs:41` | `TENTACLE_DEBUG_FILE` : un fichier du disque pour la page d'essai (menu de débogage). | C |
| `P/trailer/view.rs:249` | `cx.open_url` vers l'adresse publique de la vidéo. | C |
| `P/hdr/windows.rs:84-138` | Bascule HDR de l'écran (Win32). | C |

Aucun `reqwest`, aucune socket, aucun fichier de DONNÉES dans la zone. (`reqwest` n'apparaît que dans
`P/stage/problem/probes.rs:75`, hors zone.)

## 4. Clés de stockage

Toutes par `tentacle_gpui_kit::device::{get,set,remove}` (stockage de l'appareil).

| clé | fichier:ligne | format | TypeScript : même clé, même format ? |
|-----|---------------|--------|--------------------------------------|
| `tentacle_pip_video_width` | `P/pip/remembered.rs:13` (lue `:31`, écrite `:37`) | Entier en texte, `floor(w + 0,5)` ; lue comme nombre fini ≥ 256, sinon rien. | Oui : `apps/web/src/pictureInPicture/pipGeometry.ts:144` (écrite `:160` `String(Math.round(width))`, lue `:150-151`). Nuance de lecture : `Number("")` vaut 0 (rejeté des deux côtés) ; `Number("0x200")` est accepté par JS, refusé par Rust — sans effet réel. |
| `tentacle_pip_width` (ancienne) | `P/pip/remembered.rs:16` (effacée `:38`, jamais lue) | — | Oui : `pipGeometry.ts:145`, effacée `:161`, jamais lue. |
| `tentacle_pip_docked_spot` | `P/pip/docked.rs:18` (lue `:121`, écrite `:126`) | `"x,y"`, quatre décimales, chaque part dans [0, 1] ; illisible : `1,1` (bas-droit). | **Non : clé du bureau GPUI seul**, et sous Linux seulement (`P/pip/mod.rs:33`). Dit dans l'en-tête du fichier. |
| `tentacle_hw_decode` | `P/hardware_decoding.rs:17` (lue `:71`, `:77` ; écrite `:82`) | `"auto"` \| `"copy"` \| `"off"` ; toute autre valeur : auto. | Oui : `apps/web/src/lib/hardwareDecoding.ts:35` (lue `:41-42`, écrite `:50`). |
| `tentacle_hw_decode_active` | `P/hardware_decoding.rs:18` (lue `:89`, écrite `:107`) | La valeur brute de `hwdec-current` (`no`, `vulkan`, `videotoolbox`…). | Oui : `hardwareDecoding.ts:68` (écrite `:73`, lue `:82`). Nuance : Rust rend « rien » pour une valeur vide (`:89`), le TypeScript la rend telle quelle. |
| `tentacle_hdr_auto` | `P/hdr/mod.rs:23` (lue `:62`, écrite `:67`) | `"1"` / `"0"` ; seul `"1"` allume. | Oui : `apps/web/src/lib/hdrPreference.ts:19` (lue `:24`, écrite `:33`). |

- `tentacle_pip_mode` : le TypeScript ne la lit plus (`apps/web/src/pictureInPicture/pictureInPictureStore.ts:91`,
  « toujours ancré ») ; le bureau non plus — le mode d'ouverture est fixé à `PipMode::Docked` (`P/stage/pip.rs:53`).
  Cohérent.
- Hors zone, dans la même crate : `tentacle_player_volume`, `tentacle_player_muted` (`P/stage/sound.rs:14-15`).
- Aucune clé du mobile ni de la TV dans cette zone (`rg` dans `apps/mobile/src`, `apps/tv/src`, `packages/` : rien).

## 5. B et C — une ligne par module

- `P/pip/view.rs`, `view_buttons.rs`, `view_carry.rs`, `view_input.rs`, `view_pull.rs`, `overlay.rs`, `loading.rs` :
  **B** — cadre, boutons, fondus (200 / 160 / 320 ms), bandes de saisie (6 points, coin à 28), glisser à partir de
  4 points ; ils n'émettent que des `PipSignal`, le lecteur applique les règles pures.
- `P/pip/macos_*.rs`, `windows_*.rs`, `linux_window.rs`, `linux_docked.rs`, `linux_flight.rs`, `linux_corner.rs` :
  **C** — fenêtres AppKit / Win32 / Wayland ; elles appellent `rules::*` et `resize::*` (sauf n° 18).
- `P/video/pip_{link,state,resize,motion,glide,screen,popup,docked,linux,flight,swap}.rs` : **C** — la couche prêtée,
  l'envol, l'attente du tampon de mpv (350 / 700 / 600 ms, 60 ms : synchronisation native avec le compositeur, pas
  une règle de produit).
- `P/video/surface/**` : **C** — CAMetalLayer, DirectComposition, sous-surface Wayland.
- `P/video/mpv/{core,ffi,events,node,render_gl,render_sw,shot,trace,linux_probe}.rs` : **C** — liaison à libmpv.
- `P/video/mpv/heaps.rs` : **C** — `malloc_trim` 2 s puis 12 s après un fichier remplacé, seuil `mmap` de glibc.
- `P/video/{inner,player,host,slot,subtitles,translate,load}.rs` : **C** — exécution de la `LoadRequest`, faits de mpv
  traduits ; position publiée à 8 Hz (`inner.rs:20`, cadence d'affichage) ; débit borné 0,1-4 (`player.rs:195`).
- `P/video/options.rs` : **C** pour la liste des options ; ses minuteries réseau sont le n° 10, la réserve le n° 9.
- `P/preview/{stage,events,render,view,types,options}.rs` : **C** — le lecteur d'aperçu partagé (sauf n° 8 et n° 9).
- `P/trailer/view.rs` : **B** — la modale (880 px, 16:9), son à plein volume, états chargement / lecture / indisponible.
- `P/media_session/{mod,smtc}.rs` : **C** — SMTC de Windows ; rien de branché sous macOS ni Linux.
- `P/hdr/windows.rs` : **C**. `P/background_mac.rs` : **C** (banc seulement). `P/hooks.rs` : **C** (gardes de banc).
- `P/debug_actions.rs`, `debug_actions/{sections,verdict,test_page,failures}.rs` : **B** — menu de débogage. À noter :
  `verdict.rs:154` déduit « transcodé » d'un `.m3u8` dans `path` au lieu de le lire de l'ouverture du moteur — sans
  conséquence hors débogage.

## 6. Rust ≠ TypeScript

**`core/` contre le TypeScript, pour les règles de la zone — aucun écart trouvé :**

- Moteur mpv : `core/.../playback/engines/capabilities.rs:118-141` et
  `packages/shared/src/playback/engineCapabilities.ts:72-77` — mêmes codecs vidéo dans le même ordre, même liste de
  13 codecs audio, 8 canaux, TS. AVPlayer, ExoPlayer et le repli sûr : identiques aussi (`:145-184` contre `:88-121`).
- Temps de l'aperçu : `core/.../discovery/preview/timing.rs:49-70` et
  `packages/shared/src/trailers/preview/previewTiming.ts:32-97` — les 20 valeurs sont égales. Salon :
  `timing.rs:81-97` et `packages/tv-core/src/cards/trailerPreviewTv.ts:31-55` (450 / 0 / 220 / 0,7 ; pas 450 / 350).
- Rognage des bandes noires : `core/.../discovery/preview/letterbox.rs:46-52` et
  `apps/web/src/trailerPreview/previewLetterbox.ts:32-38` (16, 24, 0,3, 2,4). L'ordre des octets (mpv rend du
  `bgr0`) ne change rien : la règle prend le maximum des trois canaux des deux côtés.
- Cas de parité présents (`W/core/parity/`) : `playback/{engineProfiles,engineHdr,profile.mpv,device.engines,
  device.mpvHwdec,device.mpvDecoderVerdict,device.lite}`, `discovery/{previewTimingFor,trailerPreviewTimingFor,
  parseTrailerPreviewDelay,previewLetterbox,previewReduce}`. Je n'ai contrôlé que leur présence et l'en-tête de
  `previewTimingFor` (il couvre le profil `tv`), pas leur contenu cas par cas. `retry_in_ms`
  (`discovery/trailer_preview.rs:163`) : aucun fichier de parité à son nom (peut-être couvert par `previewReduce`).

**Ce que la zone garde hors de `core/`, et qui diffère DÉJÀ d'une plateforme à l'autre :**

| règle | bureau | ailleurs | ce que l'utilisateur voit |
|-------|--------|----------|---------------------------|
| Réserve de mpv | 64 Mio devant, 32 derrière, rien de prêté, 20 s derrière si le débit est connu (`P/video/reserve.rs:43`, `:46`, `:53`) | Android TV : 64 + 64 Mio (`apps/tv/android/app/src/main/java/com/tentacletv/mpv/MpvOptions.kt:38-39`) ; Lite : 32 + 8 Mio (`core/.../playback/device/lite.rs:146-147`) ; Octave iOS : 48 + 8 Mio (`apps/mobile/modules/octave-audio/ios/AudioDeck.swift:97`) | Mémoire tenue et retour de 10 s sans réseau différents selon l'appareil ; quatre budgets écrits à quatre endroits. |
| Arrêt du lecteur d'aperçu | 30 s (`P/preview/stage.rs:21`) | TV : 30 s (`packages/tv-core/src/cards/previewZone.ts:50`) — même valeur, deux sources ; Android : 60 s d'après CLAUDE.md (non vérifié dans le code) | Rien aujourd'hui ; divergera à la première retouche. |
| Reprises de la visionneuse | 3 fois, 4 s au plus (`P/trailer/source.rs:16`, `:18`) | Machine d'aperçu du moteur : 2 fois, 10 s au plus (`core/.../discovery/preview/timing.rs:69`, `:66`) | Une bande-annonce « en préparation » abandonne plus ou moins tôt selon qu'on passe par la carte ou par la fiche. |

**Écarts entre la crate et sa RÉFÉRENCE TypeScript (bureau seul, sans portée TV ni mobile) :**

- Ratio du PiP : `safe_aspect` n'a pas de bornes (`P/pip/rules.rs:30-36` : tout ratio > 0,1) ; la référence borne à
  [0,5 ; 3] (`apps/web/src/pictureInPicture/pipGeometry.ts:83-86`). Un contenu très large ou vertical donne un PiP
  d'une autre forme.
- Plafond du PiP : Rust borne aussi la HAUTEUR par la part permise (`P/pip/rules.rs:67`) ; la référence ne borne que
  la largeur (`pipGeometry.ts:89-91`). Lignée différente, assumée (les règles de la coquille CEF).
- Taille de départ du PiP : 480 points fixes (`P/stage/pip.rs:21`) ; la référence : 28 % de la fenêtre ou le quart de
  l'écran (`pipGeometry.ts:117-119`) — voir n° 17.
- Adresse publique d'une vidéo : sans encodage (`P/trailer/mod.rs:98`) ; `packages/shared/src/trailers/player/
  trailerQueue.ts:124-125` passe l'identifiant par `encodeURIComponent`. Sans effet sur un identifiant YouTube.
- Horloge de Watch Together : mêmes valeurs des deux côtés (`P/video/mpv/clock.rs:22`, `:24` ;
  `apps/web/src/hooks/mpvClock.ts:43`, `:46`).
- Reprises réseau de mpv : mêmes valeurs (`P/video/options.rs:68-74` ; `apps/web/src/hooks/mpvRuntime.ts:339`,
  `:368-369`). Réserve : 64 + 32 Mio contre 512 + 32 dans la référence — voulu, mesuré (`P/video/options.rs:11-14`).

## 7. Ce qui ne passe par aucune règle testée

- `P/video/ending.rs:45` — la traduction des codes d'erreur de mpv (n° 6) : aucun essai, alors que tout le
  diagnostic d'un échec en part.
- `P/hdr/mod.rs:103` et `:140` — la politique du HDR automatique (n° 13) : ni pure, ni testée ; jamais lancée sur
  une vraie machine d'après CLAUDE.md.
- `P/trailer/source.rs:45-88` — la boucle de reprise (n° 1) : seule `title_key` est testée.
- `P/stage/pip.rs:21` (hors zone) — la taille de départ du PiP, pendant que la règle testée dort (n° 17).
- `P/pip/linux_docked.rs:20` — la marge de la carte ancrée (n° 18).
- `P/video/gpu_choice.rs:66` — « une carte imposée seulement s'il y en a plusieurs » (n° 21).
- `P/hardware_decoding.rs:115` — les branches macOS et Windows de `mpv_hwdec_value` ne sont vérifiées que sur le
  système qui compile (`P/video/options.rs:127`).
- `P/preview/stage.rs:234-253` — l'arrêt au repos (n° 8) : la minuterie n'a pas d'essai.
- `P/video/pip_linux.rs:36` — le coin flottant retenu en mémoire (n° 19).
- `P/video/options.rs:68-75` — les reprises réseau (n° 10) : aucune valeur n'est vérifiée par un essai.
