import playerChrome from "./playerChrome";
import mobile from "./playerMobile";
import tv from "./playerTv";

export default {
  pressToPlay: "Appuyez pour lire",
  skipIntro: "Passer l'intro",
  skipCredits: "Passer le générique",
  settings: "Paramètres",
  audio: "Audio",
  subtitles: "Sous-titres",
  subtitlesDisabled: "Désactivés",
  applyToSeries: "Appliquer à cette série",
  appliedToSeries: "Langues enregistrées pour cette série",
  applyToSeriesFailed: "Impossible d'enregistrer les langues pour cette série",
  seriesPreferenceCleared: "Préférence de langues retirée pour cette série",
  disabled: "Désactivé",
  quality: "Qualité",
  speed: "Vitesse de lecture",
  original: "Original",
  quality1080pHigh: "1080p Haut",
  quality1080p: "1080p",
  quality720p: "720p",
  quality540p: "540p",
  quality360p: "360p",
  previousEpisode: "Épisode précédent (P)",
  nextEpisode: "Épisode suivant (N)",
  skipBack: "-10s",
  skipForward: "+30s",
  nextEpisodeIn: "Prochain épisode dans",
  playNow: "Lire maintenant",
  // La forme décomptée de l'action, sur le modèle des sauts : le temps se lit
  // là où se trouve le geste, et la fiche n'a plus de pastille séparée.
  playNowIn: "Lire maintenant dans {{seconds}} s",
  tracks: "Pistes",
  tracksAudioSubtitle: "Pistes audio et sous-titres",
  audioLabel: "AUDIO",
  subtitlesLabel: "SOUS-TITRES",
  trackFallback: "Piste {{index}}",
  mpvError: "Erreur mpv : {{error}}",
  fallbackPlayerTitle: "Lecteur de secours",
  fallbackPlayerHint:
    "Le lecteur intégré ne répond pas ; la lecture continue avec le lecteur web, au même endroit. Le HDR et la qualité d'origine peuvent manquer.",
  secondsShort: "sec",
  nextEpisodeLabel: "Épisode suivant",
  scrubConfirmHint: "OK · Lire ici",
  scrubCancelHint: "Retour · Annuler",
  // Le décompte du défilement (TV) : ce qui se passera si l'on ne bouge plus
  // (entré en lecture, toutes entrées) — lire à la position visée, ou
  // revenir où l'on était (réglage « Avance rapide », Apple TV) — et, dessous,
  // le geste de l'autre choix.
  scrubPlayIn: "Lecture dans {{seconds}} s",
  scrubReturnToIn: "Retour à {{time}} dans {{seconds}} s",
  scrubOtherPlayHere: "OK : lire ici",
  scrubOtherGoBack: "Retour : revenir à {{time}}",
  nowPlaying: "En cours de visionnage",
  loadFailed: "Impossible de démarrer la lecture. Vérifie le serveur ou réessaie.",
  streamStartFailed: "Le flux vidéo n'a pas démarré. Réessayez ou changez de qualité.",
  mediaMissingTitle: "Fichier introuvable",
  mediaMissingHint:
    "Le fichier téléchargé n'est plus sur le disque. Réessayer relancera la lecture — en streaming si le serveur est joignable.",
  upNext: "À suivre",
  autoplayCountdown: "Épisode suivant dans {{seconds}} s",
  skipIntroIn: "Passer l'intro dans {{seconds}} s",
  dismiss: "Masquer",
  // L'affiche de fin : la refuser SORT du lecteur — le bouton dit où l'on va.
  backToDetails: "Retour à la fiche",
  rateJustWatched: "Notez l'épisode que vous venez de voir",
  // Les segments au-delà de l'intro — chaque libellé a sa forme décomptée.
  skipRecap: "Passer le résumé",
  skipRecapIn: "Passer le résumé dans {{seconds}} s",
  skipPreview: "Passer l'aperçu",
  skipPreviewIn: "Passer l'aperçu dans {{seconds}} s",
  skipCreditsIn: "Passer le générique dans {{seconds}} s",
  // Le générique s'arrête AVANT la fin : « passer » rejoint la scène qui suit,
  // il ne la saute jamais.
  skipToPostCredits: "Aller à la scène post-générique",
  skipToPostCreditsIn: "Scène post-générique dans {{seconds}} s",
  // Film ou dernier épisode : il n'y a rien à passer, le générique va au bout.
  // Le bouton dit donc ce qu'il fait — et reste manuel, jamais décompté.
  endPlayback: "Terminer la lecture",
  endPlaybackIn: "Terminer la lecture dans {{seconds}} s",
  // La pilule qui prend le relais de la fiche « à suivre » — pendant une
  // scène post-générique, ou quand la fiche est éteinte ou refusée.
  goToNextEpisode: "Aller à l'épisode suivant",
  playbackError: "Erreur de lecture vidéo",
  playbackGiveUp: "Impossible de lire cette vidéo sur ce téléviseur",
  qualityReduced: "Qualité réduite pour s'adapter au débit du réseau",
  qualityReducedDetail: "Qualité réduite : réseau mesuré à {{measured}} Mb/s, le fichier en demande {{source}} Mb/s",
  qualityAutoBadge: "Auto",
  // POURQUOI la qualité baisse en Auto (`player/qualityDrop.ts`) : le message
  // éphémère, puis sa ligne relisible dans le menu Qualité, sous « Auto ».
  qualityDropTitle: "Qualité réduite",
  qualityDropDismissed: "Masqué. La raison reste lisible dans le menu Qualité.",
  qualityDrop: {
    network: "Le réseau mesuré ({{measured}} Mb/s) ne porte pas ce fichier ({{source}} Mb/s) : la qualité s'adapte.",
    remoteLimit: "Jellyfin limite les connexions par Internet à {{limit}} Mb/s : ce réglage du serveur réduit la qualité.",
    server_videoFormat: "Le serveur convertit la vidéo, que cet appareil ne lit pas telle quelle : l'image perd un peu en finesse.",
    server_hdr: "Le serveur convertit la vidéo HDR pour cet écran : l'image perd un peu en finesse.",
    server_subtitles: "Le serveur incruste les sous-titres dans l'image : elle perd un peu en finesse.",
  },
  qualityDropMenu: {
    network: "Réseau mesuré à {{measured}} Mb/s, le fichier en demande {{source}}",
    remoteLimit: "Limite Internet de Jellyfin : {{limit}} Mb/s",
    server_videoFormat: "Vidéo convertie par le serveur pour cet appareil",
    server_hdr: "Vidéo HDR convertie par le serveur pour cet écran",
    server_subtitles: "Sous-titres incrustés par le serveur",
  },
  directSessionExpired: "Session Jellyfin expirée — reconfirmez le jumelage depuis un appareil connecté",
  // Le motif technique d'une erreur de lecture, replié.
  details: "Détails",
  retry: "Réessayer",
  back: "Retour",
  // Un fichier GARDÉ sur l'appareil se lit (bureau : la marque des commandes du lecteur).
  localPlayback: "Lecture locale",
  airplayActive: "Lecture sur un écran externe",
  episodes: "Épisodes",
  noEpisodes: "Aucun épisode",
  close: "Fermer",
  loading: "Chargement…",
  loadingMedia: "Chargement de {{title}}…",
  // Appelees avec un defaut litteral anglais par `PlayerControls` du web ;
  // la rangee de transport du televiseur, elle, les lit sans repli.
  play: "Lecture",
  pause: "Pause",
  // Les mots du son, du plein écran et de la barre (lecteur web, lecteur des
  // bandes-annonces) : ils étaient appelés avec un défaut anglais, sans clé.
  mute: "Couper le son",
  unmute: "Rétablir le son",
  volume: "Volume",
  fullscreen: "Plein écran",
  exitFullscreen: "Quitter le plein écran",
  // Bureau Linux, Wayland sans colle KWin avec un écran HDR : le plein écran est imposé.
  forcedFullscreenTitle: "Lecture en plein écran uniquement",
  forcedFullscreenBody:
    "Sur ce bureau Wayland, la lecture reste en plein écran : c'est ce qui garde le HDR. Pour regarder en fenêtre, passez en mode X11 (sans HDR) ; l'application va se relancer.",
  forcedFullscreenSwitch: "Passer en X11 et relancer",
  forcedFullscreenStay: "Rester en plein écran",
  seekbar: "Position de lecture",
  // L'image dans l'image du NAVIGATEUR — `pip`, plus bas, est celle du bureau.
  pictureInPicture: "Image dans l'image",
  // Le bouton qui ENTRE en mode deplacement. `scrubConfirmHint` et
  // `scrubCancelHint` sont des indices affiches PENDANT ; celle-ci nomme
  // l'action, et n'a d'emploi que la ou se deplacer est un mode — la
  // telecommande.
  seekMode: "Déplacement",
  // Écran de chargement tvOS : ce que PrismCore fait pendant l'ouverture.
  prismOpening: "Ouverture du fichier…",
  prismResolving: "Lecture des pistes…",
  prismIndexing: "Indexation (premier visionnage)…",
  prismPreparing: "Préparation…",
  prismStarting: "Démarrage de la lecture…",
  // Refonte de l'habillage TV : ce qui s'écrivait en dur (« -10s », « +30s »,
  // « E01 »). La légende d'un bouton de saut, le badge d'un saut OSD caché,
  // le numéro d'une ligne d'épisode.
  seekBackBy: "Reculer de {{seconds}} s",
  seekForwardBy: "Avancer de {{seconds}} s",
  seekFlashBack: "−{{seconds}} s",
  seekFlashForward: "+{{seconds}} s",
  previousEpisodeLabel: "Épisode précédent",
  episodeNumber: "Épisode {{number}}",
  // Le message-outil du lecteur, quand un serveur ne répond plus : ce qui se
  // passe, ce qui marche encore, ce qui va se passer, et les gestes utiles.
  troubleMediaTitle: "Jellyfin ne répond plus",
  troubleTentacleTitle: "Le serveur Tentacle ne répond plus",
  troubleNetworkTitle: "La connexion au serveur est perdue",
  // « Trop lent » ne vise que le réseau MESURÉ sous le besoin du flux (tv-core
  // `networkShortfall`) : un serveur qui transcode lentement n'est pas une
  // connexion lente.
  troubleSlowTitle: "La connexion est trop lente",
  troublePlayingOn: "La lecture continue : encore {{time}} chargées.",
  troublePlayingUnaffected: "La lecture n'en dépend pas : elle continue.",
  troubleResumesAt: "La lecture reprendra toute seule à {{position}}, sans rien perdre, dès que le serveur répondra.",
  troubleSlowDetail: "Réseau mesuré à {{measured}} Mb/s : cette qualité en demande {{needed}} Mb/s. Une qualité plus basse demande moins au réseau.",
  troubleStuckDetail: "Le serveur répond, mais la lecture ne repart pas à {{position}}.",
  troubleCheckingIn: "Nouvelle vérification dans {{seconds}} s",
  troubleChecking: "Vérification du serveur…",
  troubleStillDown: "Toujours injoignable — nouvelle vérification dans {{seconds}} s",
  troubleResuming: "Reprise de la lecture…",
  troubleBackTitle: "Le serveur répond de nouveau",
  troubleResumingAt: "La lecture reprend à {{position}}.",
  troubleSlowWaiting: "La lecture reprend dès qu'assez de vidéo est chargée",
  troubleStuckStatus: "Les essais automatiques n'ont pas suffi",
  troubleRetryNow: "Réessayer maintenant",
  troubleLowerQuality: "Baisser la qualité",
  troubleResumed: "La lecture a repris",
  troubleResumedDetail: "Le serveur répond de nouveau.",
  troubleSeconds: "{{count}} s",
  troubleMinutes: "{{count}} min",
  troubleStartMedia: "Jellyfin ne répond pas. La lecture démarrera d'elle-même dès son retour.",
  troubleStartTentacle: "Le serveur Tentacle ne répond pas. La lecture démarrera d'elle-même dès son retour.",
  troubleServerTakesOver: "La lecture passe par le serveur",
  troubleServerTakesOverDetail: "La lecture directe calait à ce passage : le serveur convertit désormais la vidéo.",
  audioOutputLostPlay: "La sortie audio ne répond pas. Vérifie le téléviseur ou l'ampli, puis appuie sur Lecture.",
  // Un arrêt sans coupable connu (lecture directe), et un transcodage qui
  // n'avance plus depuis deux minutes.
  troubleStallTitle: "La vidéo se fait attendre",
  troubleStallDetail: "Le serveur répond, mais la vidéo n'arrive plus.",
  troubleStallWaiting: "Nouvel essai automatique dans un instant",
  troubleTranscodeTitle: "Le transcodage n'avance plus",
  troubleTranscodeDetail: "Le serveur répond, mais aucune image n'est arrivée depuis deux minutes.",
  troubleTranscodeStatus: "Réessayer relance le transcodage, au même endroit",
  // La ligne discrète d'un transcodage lent (ouverture, changement de qualité,
  // arrêt en lecture) : rien n'est bloqué, le chargement continue.
  transcodeSlowHint: "Le transcodage peut prendre un peu plus de temps",
  // Après un saut pendant un transcodage (`player/transcodeSeek.ts`) : la
  // phrase sous l'indicateur, quand l'attente dépasse 5 s.
  seekPreparing: "Le serveur prépare la vidéo à ce passage…",
  networkSlowHint: "La connexion est trop lente pour cette qualité",
  // L'onglet « Réglages » du lecteur Apple TV : la qualité, et tout ce qui
  // n'est pas un choix de piste (« Pistes » ne garde qu'audio et sous-titres).
  playbackSettings: "Réglages",
  qualityGuideTitle: "Comment choisir",
  qualityGuideOriginal: "« Original » lit le fichier tel quel, sans conversion : la meilleure image, si le réseau suit.",
  qualityGuideConverted: "Les autres qualités sont converties par le serveur : plus légères pour le réseau, elles peuvent mettre un peu plus de temps à démarrer.",
  // Panne de Jellyfin pendant la lecture (`player/jellyfinOutageCopy.ts`) : un
  // titre par état, dit par le serveur Tentacle — jamais une erreur de lecture.
  jellyfinOutage: {
    restarting: "Jellyfin redémarre",
    shuttingDown: "Jellyfin s'arrête",
    down: "Jellyfin est arrêté",
    starting: "Jellyfin redémarre — presque prêt",
    hint: "La lecture reprendra toute seule, au même endroit.",
    longTitle: "Jellyfin ne répond toujours pas",
    longHint: "Votre position est gardée : la lecture reprendra dès son retour.",
    retry: "Réessayer",
  },
  // Le PiP du bureau (Linux, macOS — `apps/web/src/pictureInPicture/`) :
  // réduire la lecture dans une petite fenêtre et continuer dans l'application.
  pip: {
    reduce: "Lecture en incrustation",
    expand: "Revenir au lecteur",
    close: "Fermer la vidéo",
    dock: "Ranger dans l'application",
    undock: "Détacher sur le bureau",
    play: "Lecture",
    pause: "Pause",
    back10: "Reculer de 10 secondes",
    forward30: "Avancer de 30 secondes",
    // Les gestes de la petite fenêtre du mobile Android (±10 s, comme AVKit).
    forward10: "Avancer de 10 secondes",
  },
  // La diffusion du mobile Android vers une TV sans l'app (Google Cast).
  cast: {
    button: "Diffuser sur une TV",
    connecting: "Connexion à {{device}}…",
    playingOn: "Lecture sur {{device}}",
    playingOnTv: "Lecture sur la TV",
    hint: "Les commandes de ce téléphone pilotent la TV.",
    stop: "Arrêter la diffusion",
    failed: "La TV n'a pas pu lire ce titre.",
    notAllowed: "Votre compte ne permet pas d'envoyer ce titre à la TV : il faudrait le convertir. L'administrateur peut l'autoriser dans les droits de lecture de votre compte.",
  },
  // Ce que l'appareil ne décode pas et que le serveur convertit, dit une fois,
  // discrètement, à l'ouverture (`devicePlaybackVerdict`, Android TV).
  deviceNotice: {
    av1Converted: "Cet appareil ne lit pas l'AV1 : le serveur convertit",
  },
  // « Vous regardez encore ? » : l'encart en bas à droite, après un long moment
  // de lecture sans geste (réglage du compte, `stillWatchingSettings.ts`).
  stillWatching: {
    title: "Vous regardez encore ?",
    countdown_one: "La lecture se met en pause dans {{count}} seconde.",
    countdown_other: "La lecture se met en pause dans {{count}} secondes.",
    continue: "Continuer",
    pause: "Mettre en pause",
    pausedTitle: "Lecture en pause",
    pausedBody: "Personne n'a répondu : la lecture vous attend, là où vous l'avez laissée.",
    resume: "Reprendre",
  },
  // Les panneaux du lecteur mobile (pistes, qualité, épisodes), façon lecteur d'Apple.
  panels: {
    tracksTitle: "Audio et sous-titres",
    settingsTitle: "Réglages",
    audio: "Audio",
    subtitles: "Sous-titres",
    subtitlesOff: "Désactivés",
    quality: "Qualité",
    nowPlaying: "En cours",
    episodesTitle: "Épisodes",
    trackDefault: "Par défaut",
    trackForced: "Forcé",
    trackExternal: "Externe",
  },
  // La liste des épisodes du lecteur mobile : la carte qui s'ouvre.
  episodeBrowser: {
    watched: "vu",
    remaining_one: "Reste {{count}} min",
    remaining_other: "Reste {{count}} min",
    seasonWatched: "Saison vue",
    seasonPlaying: "Saison en cours",
  },
  // ── L'habillage de la refonte (playerChrome.ts) ──
  ...playerChrome,
  // Le lecteur du téléphone et de la tablette.
  mobile,
  // Celui de l'app Apple TV et Android TV.
  tv,
} as const;
