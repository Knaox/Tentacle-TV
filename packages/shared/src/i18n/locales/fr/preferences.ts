export default {
  changePasswordTitle: "Mot de passe",
  changePasswordDescription: "Modifiez le mot de passe de votre compte Jellyfin. Le mot de passe actuel est requis.",
  currentPassword: "Mot de passe actuel",
  newPassword: "Nouveau mot de passe",
  confirmNewPassword: "Confirmer le nouveau mot de passe",
  passwordTooShort: "Le nouveau mot de passe doit contenir au moins 6 caractères",
  passwordMismatch: "Les mots de passe ne correspondent pas",
  passwordChanged: "Mot de passe modifié avec succès",
  passwordChanging: "Modification...",
  passwordChangeError: "Échec du changement de mot de passe",
  showPassword: "Afficher le mot de passe",
  hidePassword: "Masquer le mot de passe",
  title: "Préférences de langues",
  subtitle: "Configurez les pistes audio et sous-titres par défaut pour chaque bibliothèque.",
  interfaceLanguage: "Langue de l'interface",
  offlineSavedLocally: "Hors ligne : les modifications sont enregistrées localement et seront synchronisées au retour en ligne.",
  offlineNoCacheHint: "Bibliothèques inconnues hors ligne — repasse en ligne une fois pour les mémoriser.",
  appearance: "Apparence",
  appearanceDescription: "Choisissez le thème de l'application.",
  theme: "Thème",
  themeLight: "Clair",
  themeDark: "Sombre",
  themeAuto: "Auto",
  themeAutoHint: "Suit le réglage du système",
  effects: "Effets",
  liquidGlassTitle: "Liquid Glass",
  // Formulation volontairement neutre : le mobile s'appuie sur le rendu natif
  // d'iOS 26, le web sur une réfraction SVG. Mentionner iOS ici serait faux sur
  // desktop, où cette même clé est affichée.
  liquidGlassDescription: "Ajoute une réfraction aux surfaces translucides. Désactivé, l'application revient à l'effet verre classique.",
  liquidGlassUnavailable: "Non disponible sur ce moteur de rendu — l'effet verre classique est utilisé.",
  // Bureau macOS 26 : le verre NATIF du système (NSGlassEffectView). L'interrupteur
  // n'apparaît que là ; sur un macOS d'avant, la section se tait.
  liquidGlassNativeDescription: "Le verre de macOS : les barres, les menus et le lecteur prennent le matériau du système. Désactivé, l'application retrouve son apparence d'avant.",
  // L'ouverture du démarrage (Apple TV) : un réglage d'APPAREIL.
  opening: "Ouverture",
  bootSoundTitle: "Son au démarrage",
  bootSoundDescription: "Le « ta-dum » joué à chaque lancement de l'application. Il se mêle à une musique déjà en cours, sans la couper.",
  // Le mobile (iPhone, iPad, Android) : l'animation se coupe aussi, et le son suit le mode silencieux.
  bootIntroTitle: "Animation d'ouverture",
  bootIntroDescription: "Le logo s'anime au lancement de l'application, puis s'ouvre sur votre premier écran. Jamais avec « Réduire les animations » du système.",
  bootSoundDescriptionMobile: "Le « ta-dum » de l'animation d'ouverture. Il respecte le mode silencieux et se mêle à votre musique sans la couper.",

  // ── Sections de la coquille de réglages ──
  // Titre ombrelle de l'écran (atterrissage mobile). `title` reste le titre
  // historique de la seule page Lecture (« Préférences de langues »).
  settingsTitle: "Réglages",
  sectionAccount: "Compte",
  sectionSecurity: "Sécurité",
  sectionAppearance: "Apparence",
  sectionPlayback: "Lecture",
  sectionDownloads: "Téléchargements",
  sectionData: "Données",
  sectionPersonalization: "Personnalisation",
  persoHomeTitle: "Accueil",
  persoHomeCaption: "Le bandeau, l'ordre des rangées et la taille des cartes de votre accueil.",
  persoHeroMode: "Bandeau principal",
  persoHeroResume: "Reprendre",
  persoHeroRandom: "Aléatoire",
  persoHeroReco: "Recommandation",
  persoHeroFixed: "Sélection fixe",
  persoHeroFixedPick: "Choisir parmi vos favoris",
  persoHeroFixedEmpty: "Ajoutez d'abord un titre à vos favoris pour pouvoir l'épingler ici.",
  persoHeroFixedNone: "Aucun titre choisi",
  persoDensity: "Densité des cartes",
  persoDensityCompact: "Compacte",
  persoDensityNormal: "Normale",
  persoDensityLarge: "Large",
  persoRowsTitle: "Rangées de l'accueil",
  persoRowsHint: "Glissez-déposez pour réordonner, ou utilisez les flèches. L'interrupteur masque une rangée sans la supprimer.",
  persoRowsDragHint: "Glisser pour réordonner",
  persoRowsHintMobile: "Les flèches réordonnent ; l'interrupteur masque une rangée sans la supprimer.",
  persoRowMoveUp: "Monter la rangée",
  persoRowMoveDown: "Descendre la rangée",
  persoRecoTitle: "Recommandations",
  persoRecoCaption: "Ce que le moteur peut vous proposer, et ce qu'il a le droit d'utiliser.",
  persoRecoPersonalized: "Recommandations personnalisées",
  persoRecoPersonalizedHint: "Des suggestions construites sur vos notes, favoris et visionnages.",
  persoRecoTrending: "Tendances actuelles",
  persoRecoTrendingHint: "La première rangée de « Pour vous » : ce qui se regarde le plus cette semaine, sans tenir compte de vos goûts.",
  persoRecoVigie: "Inclure les titres hors bibliothèque",
  persoRecoVigieHint: "Propose aussi des titres demandables via le catalogue Vigie.",
  persoRecoCommunity: "Recommandations communautaires",
  persoRecoCommunityHint: "La rangée « Les utilisateurs de Tentacle regardent aussi ».",
  persoRecoShareHistory: "Mon historique alimente les recommandations communautaires",
  persoRecoShareHistoryHint: "Désactivé, votre visionnage n'entre plus dans les calculs communs. Aucune paire n'est jamais montrée sous cinq comptes.",
  persoBalance: "Équilibre des suggestions",
  persoBalanceHint: "Vers « Sûr », des valeurs proches de vos goûts ; vers « Aventureux », plus de découvertes.",
  persoBalanceSafe: "Sûr",
  persoBalanceAdventurous: "Aventureux",
  persoBalanceValue: "{{value}} sur 100",
  persoResetProfile: "Réinitialiser mon profil de goût",
  persoResetProfileBody: "Le profil calculé et les rangées en cache seront effacés, puis reconstruits depuis vos notes et votre historique. Vos notes, favoris et exclusions sont conservés.",
  persoResetProfileConfirm: "Réinitialiser",
  persoAccountsTitle: "Comptes liés",
  persoAccountsCaption: "Où vos notes voyagent, et sous quelle identité.",
  persoTmdbTitle: "TMDB (session invitée)",
  persoTmdbHint: "Vos notes sont envoyées ANONYMEMENT à TMDB, via une session invitée propre à ce compte — jamais rattachées à un compte TMDB. Une seule session, partagée entre vos appareils.",
  persoTmdbUnavailable: "Ce serveur n'a pas de clé TMDB : les notes restent locales.",
  persoTmdbLinked: "Session invitée active",
  persoTmdbCreate: "Activer",
  persoUnlink: "Délier",
  persoSyncTitle: "Synchronisation des notes",
  persoSyncCounts: "{{synced}} synchronisées · {{pending}} en attente · {{failed}} en échec",
  persoSyncFailedHint: "Des notes n'ont pas pu partir — la resynchronisation les rejouera.",
  persoSyncNow: "Resynchroniser maintenant",
  sectionHelp: "Aide",
  sectionDanger: "Zone sensible",
  back: "Retour",

  // ── Sécurité (regroupe ce qui était dispersé sur 4 écrans) ──
  securityDescription: "Mot de passe, appareils jumelés et connexion au serveur.",
  securityPassword: "Mot de passe",
  securityPasswordHint: "Modifier le mot de passe du compte Jellyfin",
  securityDevices: "Mes appareils jumelés",
  securityDevicesHint: "Téléviseurs et applications autorisés sur ce compte",
  securityServer: "Serveur",
  securityServerHint: "Changer de serveur Tentacle",
  audio: "Audio",
  subtitles: "Sous-titres",
  subtitleMode: "Mode sous-titres",
  default: "Par défaut",
  none: "Aucun",
  reset: "Réinitialiser",
  modeDisabled: "Désactivés",
  modeAlwaysOn: "Toujours affichés",
  modeForcedOnly: "Forcés uniquement",
  modeSignsSongs: "Panneaux et chansons",
  langOriginal: "VO (langue originale)",
  langFr: "Français",
  langFrVff: "Français VFF",
  langFrVfq: "Français VFQ",
  langEn: "English",
  langJa: "Japonais",
  langDe: "Allemand",
  langEs: "Espagnol",
  langIt: "Italien",
  langPt: "Portugais",
  langRu: "Russe",
  langKo: "Coréen",
  langZh: "Chinois",
  langAr: "Arabe",
  langPl: "Polonais",
  langNl: "Néerlandais",
  langCs: "Tchèque",
  langHi: "Hindi",
  langTh: "Thaï",
  langSv: "Suédois",
  langNo: "Norvégien",
  langFi: "Finnois",
  langTr: "Turc",
  langHu: "Hongrois",
  langRo: "Roumain",
  langEl: "Grec",
  langDa: "Danois",
  langHe: "Hébreu",
  langVi: "Vietnamien",
  langId: "Indonésien",
  langMs: "Malais",
  langUk: "Ukrainien",
  langBg: "Bulgare",
  langHr: "Croate",
  langSr: "Serbe",
  langCa: "Catalan",
  langTa: "Tamoul",
  langTe: "Télougou",
  langFa: "Persan",

  // Bascule HDR de l'écran (bureau Windows avec lecteur natif)
  hdrAutoTitle: "Basculer l'écran en HDR pendant la lecture",
  hdrAutoHint:
    "Un film HDR s'affiche alors avec toutes ses couleurs. Le changement de mode noircit l'écran une seconde ou deux, et l'état d'origine est rétabli à la fin de la lecture. Désactivé, le film est adapté à votre écran sans changer son mode.",
  // Choix de session graphique (bureau Linux avec lecteur natif)
  linuxSessionTitle: "Affichage vidéo (Wayland ou X11)",
  linuxSessionHint:
    "Wayland permet le HDR. Sur KDE Plasma, la lecture suit votre fenêtre — fenêtrée ou plein écran, comme partout ailleurs. Sur les autres bureaux Wayland, la lecture native passe obligatoirement en plein écran (le système n'y laisse pas une application placer ses fenêtres) ; X11 reste alors le recours fenêtré, sans HDR. « Auto » suit le bureau : sur ces autres bureaux, il choisit X11 (lecture fenêtrée) tant qu'aucun écran HDR n'est branché, et Wayland dès qu'il y en a un. Le changement prend effet au prochain lancement.",
  linuxSessionAuto: "Auto — suivre le bureau",
  linuxSessionWayland: "Wayland — support HDR intégré",
  linuxSessionX11: "X11 — sans HDR",
  linuxSessionCurrent: "Montage actuel : {{montage}}",
  linuxSessionRestart: "Relancer maintenant",
  // Toast unique, à la première lecture native sous Wayland — renvoie ici.
  linuxSessionFullscreenToast:
    "Lecture en plein écran : sous Wayland, c'est le prix du HDR. Pour regarder en fenêtré, un réglage X11 existe dans les Préférences.",

  // Passages d'un épisode et fin d'épisode. Ces réglages suivent le COMPTE et
  // non l'appareil : celui posé sur le portable vaut devant le téléviseur.
  //
  // Le MODE est en tête parce que c'est la seule question que la plupart des
  // gens se posent ; le détail vit sous un repli.
  playbackModeTitle: "Sauts et enchaînement",
  playbackModeLabel: "Ce que fait le lecteur",
  playbackModeDefault: "Par défaut",
  playbackModeDefaultHint: "Le réglage livré : le générique de début et l'aperçu du suivant se passent seuls, le résumé et le générique de fin vous sont proposés.",
  playbackModeManual: "Me proposer",
  playbackModeAutomatic: "Faire tout seul",
  playbackModeCustom: "Personnalisé",
  playbackModeManualHint: "Le lecteur propose, vous décidez. Rien ne se passe tout seul.",
  playbackModeAutomaticHint: "Le lecteur passe les génériques et enchaîne l'épisode suivant. Un film ne se ferme jamais tout seul.",
  playbackModeCustomHint:
    "Vos réglages ne correspondent à aucun des deux modes. Le détail est ci-dessous ; choisir un mode le remplacera.",
  playbackAdvancedToggle: "Réglages avancés",
  playbackAdvancedOnDesktop:
    "Le réglage fin — quel passage, quel délai, quel déclencheur — se fait depuis Tentacle sur ordinateur. Il suit votre compte et s'applique ici.",
  playbackSegmentsTitle: "Passages d'un épisode",
  playbackSegmentsSummary: "Générique de début, résumé, générique de fin, aperçu.",
  upNextSummary: "La fiche « à suivre », le compte à rebours, et quand les proposer.",
  playbackSegmentsHint: "Le lecteur ne devine rien : il n'agit que sur les passages que le serveur lui signale.",
  playbackSettingsAccount: "Ces réglages suivent votre compte, sur tous vos appareils.",
  // Deux boutons plutôt qu'un interrupteur sur le téléviseur : à la
  // télécommande, un pouce qui coulisse ne veut rien dire.
  reglageActive: "Activé",
  reglageDesactive: "Désactivé",
  // Réglage d'appareil Android TV (TVDevicePlaybackSection) : le tunneling ExoPlayer.
  exoTunnelingLabel: "Décodage tunnelisé",
  exoTunnelingHint:
    "Le décodeur et l'affichage travaillent directement ensemble, sans passer par l'application : l'image et le son se recalent mieux, et le boîtier chauffe moins. Certains appareils le supportent mal — image noire, ou image figée quand on met en pause pour se déplacer dans le film. Si quelque chose cloche, éteignez-le. Le changement prend effet à la lecture suivante.",

  // Réglage d'appareil Android TV : la bascule de fréquence d'affichage.
  exoMatchFrameRateLabel: "Adapter la fréquence d'affichage",
  exoMatchFrameRateHint:
    "Le téléviseur passe à la cadence du film (24 Hz pour la plupart des films) : les travellings sont parfaitement fluides, sans le léger saccadé d'un film à 24 images par seconde affiché en 60 Hz. En contrepartie, l'écran reste noir une à trois secondes au lancement, le temps que le téléviseur change de mode. Le changement prend effet à la lecture suivante.",

  // L'aperçu vivant du panneau avancé : la vraie pilule du lecteur, montée dans
  // un cadre qui imite l'image. Voir `settings/PlaybackPreview.tsx`.
  previewTitle: "Aperçu",
  previewCaptionOff: "Rien ne s'affiche : le passage se déroule comme le reste du film.",
  previewCaptionButton: "Le bouton attend votre clic. Sans clic, rien n'est passé.",
  previewCaptionAuto: "Le bouton se remplit, puis le passage est sauté. La croix arrête le décompte.",
  previewCaptionAutoSilent: "Le passage est sauté au bout de {{seconds}} s, sans que rien ne l'annonce.",

  // L'aperçu de la fin d'épisode : les trois réglages y sont indépendants, et
  // c'est ce que les mots peinent à dire. Voir `NextEpisodePreview.tsx`.
  previewNextCaptionOff: "La fin de l'épisode reste nue : aucune fiche ne paraît.",
  previewNextCaptionCard: "La fiche attend votre clic. Rien ne démarre sans vous.",
  previewNextCaptionCountdown: "La fiche décompte {{seconds}} s — puis elle s'arrête là, sans rien lancer.",
  previewNextCaptionAuto: "Au bout de {{seconds}} s, l'épisode suivant démarre.",
  previewNextEpisodeLabel: "S01E02",
  previewNextEpisodeTitle: "Le prochain épisode",

  // L'aperçu de l'affiche de fin — la vraie, mise à l'échelle dans le cadre.
  previewNextFinalCaptionOff: "À la toute fin, rien ne s'affiche : le lecteur revient à la fiche du média.",
  previewNextFinalCaptionCard: "À la toute fin, l'affiche propose la suite et attend votre geste.",
  previewNextFinalCaptionCountdown: "L'affiche décompte {{seconds}} s — puis s'arrête là, sans rien lancer.",
  previewNextFinalCaptionAuto: "Au bout de {{seconds}} s, l'épisode suivant démarre — même si la fiche du générique a été écartée.",
  previewNextFinalSynopsis: "Un synopsis d'exemple, le temps de voir l'affiche en situation.",

  // Le détail qui encombrait chaque réglage, réuni derrière un repli.
  segmentsMoreTitle: "En savoir plus",
  segmentsMoreNothing: "Sans passage signalé par le serveur, rien ne s'affiche — quel que soit le réglage ci-dessus.",
  segmentsMoreDismiss: "La croix arrête le décompte et retire le bouton de l'image jusqu'à la fin de la lecture. Il revient dès que les commandes s'affichent.",
  segmentsMoreOutro: "Pendant le générique de fin d'un épisode, c'est la fiche « à suivre » qui occupe le coin de l'image — le bouton lui laisse la place.",

  segmentIntroTitle: "Générique de début",
  segmentIntroHint: "L'ouverture d'une série, celle qui revient à chaque épisode.",
  segmentOutroTitle: "Générique de fin — séries",
  segmentOutroHint: "Le bouton n'apparaît que s'il mène quelque part — une scène après le générique, ou la fin d'un film.",
  segmentOutroFilmTitle: "Générique de fin — films",
  segmentOutroFilmHint: "Sur un film, le bouton mène à la scène post-générique, ou termine la lecture.",
  segmentRecapTitle: "Résumé de l'épisode précédent",
  segmentRecapHint: "Le « précédemment », au début d'un épisode.",
  segmentPreviewTitle: "Aperçu du prochain épisode",
  segmentPreviewHint: "Les images du prochain épisode, montées après le générique de fin.",
  segmentActionLabel: "Ce que fait le lecteur",
  segmentActionButton: "Proposer un bouton",
  segmentActionAuto: "Passer tout seul",
  segmentActionOff: "Ne rien faire",
  segmentCountdownTitle: "Montrer le décompte",
  segmentCountdownHint: "Le bouton se remplit pendant le délai. Sans lui, le saut se fait quand même, sans prévenir.",
  segmentDelayLabel: "Délai avant le saut",
  segmentDelayHint: "Le temps laissé pour refuser avant que le lecteur ne passe.",
  segmentDelayValue: "{{seconds}} s",
  segmentDelayImmediate: "Immédiat",

  // Fin d'épisode — des réglages strictement indépendants : montrer la fiche,
  // décompter, lancer, montrer l'affiche de fin. Couper le décompte ne masque
  // plus la fiche, et écarter la fiche n'éteint pas l'affiche.
  upNextTitle: "À la fin d'un épisode",
  upNextCardTitle: "Proposer l'épisode suivant",
  upNextCardHint: "Une petite fiche propose l'épisode suivant, dans un coin de l'image.",
  upNextCountdownTitle: "Montrer un compte à rebours",
  upNextCountdownHint: "La fiche annonce le temps qu'il reste.",
  upNextAutoPlayTitle: "Enchaîner tout seul",
  upNextAutoPlayHint: "À la fin du décompte, l'épisode suivant démarre.",
  upNextFinalCardTitle: "Afficher l'affiche de fin",
  upNextFinalCardHint:
    "À la toute fin de l'épisode, une affiche plein écran propose la suite — même si la petite fiche a été écartée. Sans elle, le lecteur revient à la fiche du média.",
  nextCountdownLabel: "Durée du compte à rebours",
  nextCountdownHint: "Un plafond : si l'épisode se termine plus tôt, le décompte se cale sur ce qui reste.",
  upNextTriggerLabel: "Quand proposer la suite",
  upNextTriggerOutroStart: "Au début du générique de fin",
  upNextTriggerBeforeEnd: "Peu avant la fin",
  upNextTriggerHint: "« Au début du générique » suit ce que le serveur a détecté. « Peu avant la fin » impose votre seuil.",
  // Le repli « avant la fin » : facultatif, global, et par bibliothèque.
  beforeEndEnabledTitle: "Proposer la suite même sans générique détecté",
  beforeEndEnabledHint: "Sans générique détecté, le lecteur ne sait pas quand l'épisode se termine. Ce réglage lui donne un repère.",
  beforeEndDefaultTitle: "Seuil par défaut",
  beforeEndDefaultHint: "Ce qui s'applique aux bibliothèques qu'aucune règle ne vise.",
  beforeEndModeLabel: "Compter en",
  beforeEndModePercent: "Pourcentage",
  beforeEndModeSeconds: "Secondes",
  beforeEndPercentLabel: "Part du média déjà vue",
  beforeEndPercentValue: "{{value}} %",
  beforeEndSecondsLabel: "Temps restant",
  beforeEndSecondsValue: "{{value}} s",
  beforeEndAddRule: "Ajouter une règle",
  beforeEndRuleTitle: "Règle {{index}}",
  beforeEndRemoveRule: "Retirer",

  upNextNeedsCard: "Sans la fiche ci-dessus, ce réglage n'a rien à décompter.",
  upNextNeedsCountdown: "Sans le compte à rebours ci-dessus, rien ne se déclenche.",
  upNextBeforeEndLabel: "Combien de temps avant la fin",
  upNextBeforeEndValue: "{{seconds}} s",
  upNextBeforeEndHint:
    "Sert aussi quand le générique de fin n'est pas signalé : la fiche paraît alors ce temps-là avant la fin.",

  // Décodage matériel — réglage d'APPAREIL, visible seulement sur le bureau.
  hwDecodeTitle: "Décodage matériel",
  hwDecodeHint:
    "Qui décode la vidéo : la carte graphique, ou le processeur. Si certaines vidéos apparaissent en gros carrés colorés alors qu'elles sont nettes ailleurs, c'est ici que ça se règle.",
  hwDecodeAuto: "Automatique",
  hwDecodeCopy: "Copie mémoire",
  hwDecodeOff: "Logiciel",
  hwDecodeAutoHint: "Le lecteur choisit le décodeur le mieux adapté à votre carte graphique.",
  hwDecodeCopyHint:
    "La carte décode, mais l'image repasse par la mémoire avant l'affichage. Un peu plus coûteux, et cela corrige les images cassées dues à un pilote capricieux.",
  hwDecodeOffHint:
    "Le processeur décode seul. C'est le plus sûr, et le plus gourmand — à réserver au cas où les deux autres échouent.",

  hwDecodeActiveHardware: "Dernière lecture : décodage matériel ({{decoder}}).",
  hwDecodeActiveSoftware:
    "Dernière lecture : le processeur a décodé seul, sans aide de la carte graphique. C'est ce qui fait chauffer l'appareil et tourner les ventilateurs — certains formats, comme l'AV1, ne sont lisibles autrement sur aucune machine.",

  hdrAutoUnsupported:
    "Aucun écran compatible HDR n'a été détecté. Les films HDR restent adaptés à votre écran, sans perte de compatibilité.",

  // Réglages d'APPAREIL du lecteur vidéo (mobile). Jamais « mpv » ni « natif »
  // à l'écran : « lecteur avancé » et « lecteur système ».
  videoEngineTitle: "Lecteur vidéo",
  videoEngineDevice: "Ces réglages sont propres à cet appareil.",
  videoEngineLabel: "Moteur de lecture",
  videoEngineAuto: "Auto",
  videoEngineSystem: "Lecteur système",
  videoEngineAdvanced: "Lecteur avancé",
  videoEngineAutoHint:
    "Le lecteur système quand il lit le fichier tel quel (AirPlay, Dolby Vision, Atmos), le lecteur avancé pour tout le reste — MKV, DTS, TrueHD, sous-titres stylés — sans conversion par le serveur.",
  videoEngineSystemHint: "Toujours le lecteur système : le serveur convertit ce qu'il ne lit pas.",
  videoEngineAdvancedHint:
    "Toujours le lecteur avancé : tout se lit tel quel. AirPlay et le Dolby Vision profil 5 repassent au lecteur système.",
  // Android : ni AirPlay, ni Dolby Vision profil 5, ni Atmos du système.
  videoEngineAutoHintAndroid:
    "Le lecteur système quand il lit le fichier tel quel, le lecteur avancé pour tout le reste — MKV, DTS, TrueHD, sous-titres stylés — sans conversion par le serveur.",
  videoEngineAdvancedHintAndroid: "Toujours le lecteur avancé : tout se lit tel quel.",
  preferSystemAtmos: "Préférer l'Atmos du système",
  preferSystemAtmosHint:
    "Le lecteur système décode le Dolby Atmos (E-AC-3) pour l'audio spatial des écouteurs ; le serveur réemballe le fichier si besoin.",
  styledSubtitlesViaMpv: "Sous-titres stylés par le lecteur avancé",
  styledSubtitlesViaMpvHint:
    "Les sous-titres ASS gardent polices, couleurs et positions. Désactivé, le lecteur système les affiche en texte simple.",
  // Mobile Android, lecteur avancé : l'écran calé sur la cadence du film.
  matchScreenFrameRate: "Adapter la fréquence de l'écran",
  matchScreenFrameRateHint:
    "Pendant la lecture, l'écran prend le meilleur multiple de la cadence du film (120 Hz pour un film à 24 images par seconde, sur un écran qui le permet), ou le plus proche. Désactivé, le téléphone choisit lui-même, souvent 60 Hz.",
  subtitleScale: "Taille des sous-titres",
  subtitleScaleSmall: "Petit",
  subtitleScaleLarge: "Grand",
  subtitlePosition: "Position des sous-titres",
  subtitlePositionHigh: "Haut",
  subtitlePositionLow: "Bas",
  subtitleTuningHint: "Taille et position s'appliquent au lecteur avancé.",

  // Réglages du téléviseur (refonte) : la confirmation à double appui, et
  // l'aperçu des deux verres sous l'interrupteur Liquid Glass.
  tvPressAgainToConfirm: "Appuyez de nouveau sur OK pour confirmer.",
  glassClassic: "Verre classique",
  glassCurrent: "Actuel",

  // Réglage « Navigation » d'Apple TV : ce que montre la barre de gauche, et
  // dans quel ordre. Les entrées sont féminines (« une entrée masquée »).
  sectionNavigation: "Navigation",
  navigationTitle: "La barre de navigation",
  navigationCaption:
    "Choisissez ce qui paraît dans la barre de gauche, et dans quel ordre. Rechercher, l'accueil et votre profil y restent toujours.",
  navigationShown: "Affichée",
  navigationHidden: "Masquée",
  navigationMoveHint: "OK : déplacer",
  navigationMovingHint: "Haut, bas : déplacer · OK : poser",
  navigationResetOrder: "Ordre par défaut",
  navigationCount: "{{shown}} sur {{total}} affichées",
  navigationAllShown: "Tout est affiché",

  // Le réglage « Avance rapide » (Apple TV, onglet Lecture) : ce que fait le
  // décompte lancé quand on lâche la télécommande pendant une avance rapide.
  // Réglage du profil, rangé sur le téléviseur.
  scrubCountdownTitle: "Avance rapide",
  scrubCountdownCaption: "Pendant une avance rapide, un décompte part dès que vous lâchez la télécommande. Ce réglage est propre à votre profil sur ce téléviseur.",
  scrubCountdownEndLabel: "À la fin du décompte",
  scrubCountdownReturn: "Revenir où j'étais",
  scrubCountdownResume: "Reprendre à la nouvelle position",
  scrubCountdownDelayLabel: "Délai",
  scrubCountdownDelay: "{{seconds}} s",
  scrubCountdownReturnHint: "Sans geste pendant {{seconds}} s, la lecture revient où vous étiez. OK lit aussitôt à la nouvelle position ; en pause, rien ne part seul.",
  scrubCountdownResumeHint: "Sans geste pendant {{seconds}} s, la lecture reprend à la nouvelle position. Retour revient où vous étiez ; en pause, rien ne part seul.",
  // Mode Lite (Android TV) : le rendu des appareils peu puissants.
  liteModeTitle: "Mode Lite",
  liteModeCaption: "Des effets plus sobres pour les appareils peu puissants : mêmes écrans, mêmes gestes, une interface plus fluide.",
  liteModeAuto: "Automatique",
  liteModeDetected: "Détecté : {{reason}}",
  liteModeForced: "Imposé par une propriété de débogage de l'appareil.",
  liteModeReloadHint: "Un changement relance l'interface ; vous restez connecté.",
  liteReasonLowRamDevice: "appareil à mémoire limitée — mode Lite conseillé.",
  liteReasonLowRam: "mémoire de 2 Go ou moins — mode Lite conseillé.",
  liteReasonWeakCores: "processeur peu puissant ({{detail}}) — mode Lite conseillé.",
  liteReasonSlowBench: "le test de performance conseille le mode Lite.",
  liteReasonCapable: "appareil assez puissant pour le rendu complet.",
  liteReasonUnknown: "capacités non lues — rendu complet.",
  liteTierLite: "Mode Lite",
  liteTierNormal: "Rendu complet",
  // Taille des cartes (Apple TV, Android TV) : un réglage de l'appareil.
  cardSizeTitle: "Taille des cartes",
  cardSizeCaption: "Plus ou moins de titres par rangée, sur tous les écrans. Le changement s'applique aussitôt.",
  cardSizeSmall: "Petite",
  cardSizeNormal: "Normale",
  cardSizeLarge: "Grande",
  cardSizeSmallHint: "Un peu plus petites : plus de titres à l'écran, une colonne de plus dans les bibliothèques.",
  cardSizeNormalHint: "La taille d'origine.",
  cardSizeLargeHint: "Grandes, comme sur Netflix : moins de titres à l'écran, des images mieux mises en valeur.",
  // « Vous regardez encore ? » — un réglage du COMPTE, le même sur tous les appareils.
  stillWatchingTitle: "Demander si vous regardez encore",
  stillWatchingHint: "Après un long moment sans toucher à rien, la lecture vous le demande, puis se met en pause si personne ne répond. Réglé ici, il vaut sur tous vos appareils.",
  stillWatchingAfter: "Demander après",
  stillWatchingCountdown: "Temps pour répondre",
  stillWatchingHours_one: "{{count}} heure",
  stillWatchingHours_other: "{{count}} heures",
  stillWatchingHourHalf: "1 h 30",
  stillWatchingSeconds_one: "{{count}} seconde",
  stillWatchingSeconds_other: "{{count}} secondes",
  stillWatchingMinute: "1 minute",
  // « Essayer » : voir la question sans attendre des heures de lecture (un essai, armé une fois).
  stillWatchingTrialTitle: "Voir la question maintenant",
  stillWatchingTrialHint: "À la prochaine lecture, la question paraît après 20 secondes sans le moindre geste, au lieu d'attendre des heures. Le reste est le vrai comportement : le décompte, puis la pause.",
  stillWatchingTrialArmed: "Essai prêt. Lancez une lecture et ne touchez plus à rien : la question paraîtra dans 20 secondes. Sans lecture, l'essai s'annule seul au bout de 10 minutes.",
  stillWatchingTrialStart: "Essayer",
  stillWatchingTrialCancel: "Annuler l'essai",
} as const;
