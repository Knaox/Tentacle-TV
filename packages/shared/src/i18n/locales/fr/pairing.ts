export default {
  // Clés existantes (jumelage local)
  pairDevice: "Jumeler un appareil",
  enterCode: "Saisissez le code de 4 caractères affiché sur votre TV.",
  pair: "Jumeler",
  pairing: "Jumelage...",
  pairSuccess: "Appareil « {{name}} » jumelé avec succès !",
  codeInvalid: "Code invalide ou expiré. Vérifiez le code sur votre TV et réessayez.",
  codeExpireNote: "Le code expire après 5 minutes. S'il a expiré, générez-en un nouveau.",
  tvPairTitle: "Jumeler cet appareil",
  tvPairInstructions: "Sur votre téléphone, ouvrez Tentacle TV puis Profil › Appareils et TV ; sur ordinateur, « Jumeler la TV » dans le menu. Entrez ce code.",
  codeExpired: "Code expiré",
  expiresIn: "Expire dans {{time}}",
  generateNewCode: "Générer un nouveau code",
  pairingSuccess: "Jumelage réussi !",
  welcomeUser: "Bienvenue, {{username}}",
  howToConnect: "Comment souhaitez-vous vous connecter ?",
  pairWithCode: "Jumeler avec un code",
  pairWithCodeDesc: "Entrez un code depuis l'app web",
  manualLogin: "Se connecter manuellement",
  manualLoginDesc: "Saisir identifiant et mot de passe",
  checkServer: "Vérifier le serveur",
  serverConnected: "Serveur connecté avec succès !",
  tvRemoteHint: "Utilisez la télécommande pour saisir l'adresse de votre serveur.",
  changeServer: "Changer de serveur",

  // Jumelage relais (TV accueil)
  showPairingCode: "Afficher le code de jumelage",
  configureManually: "Configurer manuellement",
  tvWelcomeTitle: "Bienvenue sur Tentacle TV",
  tvWelcomeSubtitle: "Jumelez cet appareil pour commencer.",
  cancel: "Annuler",

  // Saisie d'un code de provisionnement (testeurs des stores TV)
  haveCode: "J'ai un code de jumelage",
  enterProvisioningTitle: "Saisir un code de jumelage",
  enterProvisioningSubtitle: "Saisissez le code à 12 caractères communiqué pour jumeler cet appareil.",
  validateCode: "Valider le code",
  checkingCode: "Vérification...",
  codeProgress: "{{count}} / {{total}} caractères",
  clearCode: "Effacer",
  enterCodeRemoteHint: "Utilisez la télécommande pour saisir le code, caractère par caractère. La validation est automatique.",

  // Jumelage relais (Web/Mobile saisie code)
  pairYourTV: "Jumeler votre TV",
  enterTVCode: "Saisissez le code de 4 caractères affiché sur votre TV.",
  pairTV: "Jumeler la TV",
  tvPairedSuccess: "TV jumelée avec succès !",
  pairAnotherTv: "Jumeler une autre TV",
  codeCharacter: "Caractère {{index}} du code",
  relayError: "Impossible de joindre le service de jumelage. Réessayez plus tard.",

  // Gestion des appareils jumelés
  pairedDevices: "Appareils jumelés",
  noPairedDevices: "Aucun appareil jumelé.",
  lastActive: "Dernière activité : {{date}}",
  revoke: "Révoquer",
  revokeConfirm: "Révoquer cet appareil ? Il faudra le jumeler à nouveau pour l'utiliser.",
  devicesLoadError: "Impossible de charger vos appareils jumelés.",

  // Bandeau « jumelage expiré » (token Jellyfin de l'appareil mort côté serveur)
  pairingExpiredBanner: "Jumelage expiré — reconfirmez le jumelage depuis votre profil pour réactiver la sauvegarde de progression.",
  tvPairingExpiredTitle: "Jumelage expiré",
  tvPairingExpiredText: "Reconfirmez-le depuis votre profil, sur votre téléphone, pour garder votre progression.",

  // Jumelage indisponible : aucune adresse du serveur qu'une TV puisse joindre
  // (rien d'annoncé, et ce client parle au serveur par `localhost`).
  pairingUnavailable: "Le jumelage d'une TV est indisponible : ce serveur n'a aucune adresse qu'une TV puisse joindre. Contactez l'administrateur.",
  pairingUnavailableAdmin: "Aucune adresse de ce serveur qu'une TV puisse joindre. Ouvrez Tentacle par l'adresse de cette machine sur le réseau local, ou renseignez l'adresse du serveur.",
  pairingConfigureNow: "Configurer maintenant",

  // L'écran de jumelage du CLIENT — celui qu'on voit après avoir oublié
  // l'appareil. Il demande son propre code au relais : à ce moment-là le
  // serveur est connu, c'est celui qui sert la page, et le détour par la
  // coquille n'a plus de raison d'être.
  tvPreparingCode: "Préparation du code…",
  tvRetry: "Réessayer",

  tvNonJumeleTitre: "Téléviseur non jumelé",
  tvNonJumeleTexte:
    "Cet appareil n'est plus associé à votre compte.",
  // Le client ne peut pas ramener à l'écran de code : une page servie en HTTP
  // ne navigue pas vers `file://`. Seule une relance y revient, et le bouton
  // le dit désormais au lieu de fermer l'application sans prévenir.
  // Espace insécable avant le deux-points : sans elle, il passe seul à la ligne
  // suivante dès que la mesure du texte tombe mal.
  tvNonJumeleRelance:
    "Quittez l'application, puis relancez Tentacle TV depuis le menu du téléviseur : un nouveau code s'affichera.",
  tvQuitter: "Quitter l'application",

  // Section « Compte » des réglages du téléviseur.
  tvCompteJumele: "Compte jumelé",
  tvServeur: "Serveur",
  tvVersion: "Version",
  tvOublierTitre: "Oublier ce jumelage",
  redirectingHome: "Ouverture de l'accueil…",
  tvOublierConfirmer: "Confirmer l'oubli",
  tvOublierTexte:
    "Ce téléviseur cessera d'être associé à votre compte et l'application se fermera. Relancez-la pour afficher un nouveau code.",

  // « Déjumeler cet appareil » de la refonte (Apple TV), à double appui :
  // réglages (onglet Compte) et voile hors ligne — une seule source.
  tvUnpairDevice: "Déjumeler cet appareil",
  tvUnpairConfirm: "Confirmer le déjumelage",
  tvUnpairHint: "Appuyez de nouveau sur OK : cette TV oubliera votre compte.",

  // Section « À propos » des réglages du téléviseur.
  tvPlateforme: "Appareil",

  // Écran du code (refonte TV) : les trois gestes à faire sur le téléphone,
  // un par ligne, et l'étiquette du code.
  tvStepOpenApp: "Sur votre téléphone ou votre ordinateur, ouvrez Tentacle TV.",
  tvStepPairTv: "Allez dans Paramètres, puis « Jumeler la TV ».",
  tvStepEnterCode: "Saisissez le code affiché sur cet écran.",
  tvYourCode: "Votre code",

  // Étape « identifiant et mot de passe » du jumelage (refonte TV, Apple TV) :
  // après le serveur saisi à la main. Le titre, les libellés et le bouton
  // viennent de l'espace `auth` ; « Jumeler avec un code » (`pairWithCode`)
  // mène au code du serveur.
  tvLoginSubtitle: "Avec le nom d'utilisateur et le mot de passe de votre compte sur ce serveur.",
  tvUsernamePlaceholder: "Votre nom d'utilisateur",
  tvPasswordPlaceholder: "Votre mot de passe",
  tvLoginHint: "Saisissez avec la télécommande, ou avec votre iPhone quand il vous le propose.",
  tvLoginHintAndroid: "Saisissez avec la télécommande, ou depuis votre téléphone avec l'appli Google TV.",
  tvLoginInvalid: "Nom d'utilisateur ou mot de passe incorrect. Vérifiez-les, puis réessayez.",
  tvLoginRefused:
    "Ce compte ne peut pas se connecter : il est désactivé, bloqué après trop d'erreurs, ou restreint. Contactez l'administrateur du serveur.",
  tvLoginTooMany: "Trop de tentatives de connexion. Patientez une minute, puis réessayez.",
  tvLoginTooManyPairings: "Trop de jumelages depuis ce réseau en peu de temps. Réessayez dans une heure.",
  tvLoginJellyfinDown: "Le serveur ne parvient pas à joindre Jellyfin. Réessayez dans un instant.",
  tvLoginServerError: "Le serveur a répondu par une erreur ({{status}}). Réessayez dans un instant.",
  tvLoginFailed: "La connexion a échoué. Réessayez dans un instant.",

  // La connexion rapide : celle d'un serveur Tentacle, et celle de Jellyfin en direct (moteur, `pair_entry`).
  quick: {
    already: "Ce code est déjà approuvé : l'appareil se connecte.",
    approved: "C'est fait : l'appareil se connecte à votre compte.",
    badCode: "Le code compte six chiffres.",
    busy: "Connexion…",
    codeLabel: "Code de connexion rapide",
    expireNote: "Un code vit dix minutes. S'il a expiré, demandez-en un nouveau sur l'appareil.",
    failed: "La connexion n'a pas abouti. Réessayez.",
    hint: "Sur l'appareil à connecter, choisissez « Connexion rapide », puis saisissez ici le code à six chiffres qu'il affiche.",
    lead: "Connectez n'importe quel appareil à votre compte : une TV, un téléphone, un autre ordinateur, toute application Jellyfin.",
    name: "Connexion rapide",
    nameJellyfin: "Quick Connect de Jellyfin",
    off: "La connexion rapide n'est pas activée sur ce serveur. Demandez à son administrateur de l'activer.",
    submit: "Connecter l'appareil",
    unknown: "Code de connexion rapide inconnu. Un code vit dix minutes : demandez-en un nouveau sur l'appareil.",
  },
  // La connexion directe à un Jellyfin (mobile, bureau).
  directPasswordOptional: "Laissez le mot de passe vide si le compte n'en a pas.",
  directPublicUsers: "Comptes de ce serveur",
  directStarting: "Ce Jellyfin démarre. Réessayez dans un instant.",
  directTooOld: "Ce Jellyfin est en version {{version}} : Tentacle demande la version {{min}} ou plus récente.",
  directKnownServer: "Déjà utilisé",
  directOnNetwork: "Sur ce réseau",
  directNewCode: "Nouveau code",

  // Le jumelage par QR code de la TV (Mue TV, 1.30.0) : ce que l'on fait sur le téléphone, un geste par ligne.
  tvScanTitle: "Visez ce code avec votre téléphone",
  tvScanCamera: "Ouvrez l'appareil photo",
  tvScanCameraHint: "Celui de votre téléphone, comme pour prendre une photo.",
  tvScanAim: "Visez le QR code",
  tvScanAimHint: "Touchez le lien qui s'affiche : l'app Tentacle TV s'ouvre toute seule.",
  tvScanAllow: "Touchez « Autoriser »",
  tvScanAllowHint: "La TV s'ouvre aussitôt, sur votre compte.",
  tvScanQr: "QR code de jumelage",
  tvScanWithout: "Sans appareil photo, dans l'app mobile :",
  tvScanMe: "Moi",
  tvScanDevices: "TV et appareils",
  tvUsePassword: "Utiliser un mot de passe",
  tvRefused: "Demande refusée : personne n'est entré.",
  tvRefusedTitle: "Voici un nouveau code pour recommencer",
  tvJellyfinQuickHint: "Dans une app Jellyfin déjà connectée : votre profil, puis Quick Connect.",
  tvSignInTitle: "Connexion",
  tvSignInNote: "Avec le compte que vous avez sur {{server}}.",
  tvYourServer: "Votre serveur",
  tvPairedBody: "Cette TV est à vous. Elle vous reconnaîtra la prochaine fois.",

  // Le même écran, ses autres états, et d'où vient le code (1.30.0, à la lettre de la maquette).
  /** Un code de jumelage à quatre signes : l'app mobile d'aujourd'hui le demande encore. */
  tvScanAllowTyped: "Tapez le code ci-dessous si l'app le demande : la TV s'ouvre aussitôt.",
  tvCodeFailed: "Aucun code pour l'instant.",
  tvCodeFailedTitle: "Le service de jumelage ne répond pas",
  tvCodeExpired: "Code expiré : personne n'est entré.",
  tvCodeExpiredTitle: "Demandez un nouveau code pour recommencer",
  tvCodeByRelay: "Serveur pas encore connu : le code passe par Internet.",
  tvServerNear: "Serveur « {{name}} », trouvé sur ce réseau.",
  tvServerAway: "Serveur « {{name}} », joint par Internet.",
  tvYourServerNote: "L'adresse de votre serveur Tentacle.",
  tvServerPlaceholder: "tentacle.exemple.fr",
  tvBackToQr: "Revenir au QR code",
  tvContinue: "Continuer",
  // Un Jellyfin en direct, sans serveur Tentacle (TV).
  tvKindTentacle: "Serveur Tentacle",
  tvYourJellyfinNote: "L'adresse de votre serveur Jellyfin, sans passer par Tentacle.",
  tvJellyfinPlaceholder: "jellyfin.exemple.fr",
  tvJellyfinCodeRenewed: "Le code précédent a expiré : en voici un nouveau.",
  tvJellyfinCodeComing: "Un code arrive…",
  tvJellyfinCodeUnavailable: "Pas de code pour l'instant. Une nouvelle demande part toute seule.",
  tvJellyfinCodeOff: "Quick Connect n'est pas activé sur ce Jellyfin : utilisez votre nom et votre mot de passe.",
} as const;
