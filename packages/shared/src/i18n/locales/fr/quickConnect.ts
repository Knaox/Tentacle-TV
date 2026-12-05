/**
 * LA CONNEXION RAPIDE vers un serveur Tentacle (capacité `account.quickConnect`,
 * contrat `quickConnect/quickConnectContract.ts`). Le nom est celui de Jellyfin,
 * relevé dans jellyfin-web 10.11 (`QuickConnect` : « Connexion rapide » / « Quick
 * Connect », `LabelQuickConnectCode`, `ButtonUseQuickConnect`) — jamais inventé.
 *
 * `refusals.<code>` : les refus du serveur (`QUICK_CONNECT_REFUSALS`) et ceux du
 * moteur à la demande (`rapid_*`). Une clé ne se renomme jamais ; on en ajoute.
 */
export default {
  title: "Connexion rapide",
  codeLabel: "Code de connexion rapide",
  use: "Utiliser la connexion rapide",

  // ── Valider, depuis un appareil déjà connecté ──
  approveIntro: "Connectez un téléviseur, un téléphone ou un ordinateur à votre compte : saisissez le code qu'il affiche.",
  scanHint: "Ou visez le QR code de l'appareil avec l'appareil photo de votre téléphone.",
  approveExpireNote: "Le code s'affiche quelques minutes sur l'autre appareil : s'il a expiré, demandez-en un nouveau.",
  badCode: "Six chiffres, ou huit caractères : vérifiez le code affiché sur l'appareil.",
  accountUnavailable: "Sur ce serveur, la connexion rapide ne sert qu'aux téléviseurs.",
  confirmTitle: "Connecter cet appareil ?",
  kinds: { tv: "Téléviseur", mobile: "Téléphone", desktop: "Ordinateur", web: "Navigateur" },
  origin: { local: "Sur votre réseau", remote: "À distance" },
  grants: { account: "Session complète de votre compte", device: "Téléviseur : regarder seulement" },
  administratorNote: "Votre compte est administrateur : cet appareil le sera aussi.",
  remoteWarning: "Ne validez que si vous avez vous-même ce code sous les yeux.",
  keyVerified: "Vérifié par le QR code",
  connect: "Connecter",
  deny: "Ce n'est pas moi",
  approved: "« {{name}} » est connecté.",
  approvedUnnamed: "L'appareil est connecté.",
  denied: "Demande refusée.",

  // ── Valider depuis le téléphone : viser le QR code ou saisir le code (mobile, S1205) ──
  connectDevice: "Connecter un appareil",
  connectDeviceHint: "Un téléviseur, un ordinateur ou un autre téléphone affiche un QR code : visez-le pour le connecter à votre compte.",
  scanAim: "Placez le QR code affiché par l'appareil dans le cadre.",
  notQuickConnectQr: "Ce QR code n'est pas celui d'une connexion rapide.",
  cameraWhy: "L'appareil photo sert seulement à lire le QR code. Rien n'est enregistré.",
  allowCamera: "Autoriser l'appareil photo",
  cameraDenied: "L'appareil photo n'est pas autorisé : saisissez le code affiché, ou autorisez-le dans les Réglages.",
  openSettings: "Ouvrir les Réglages",
  typeCodeInstead: "Ou saisissez le code affiché",
  checkCode: "Vérifier le code",
  checking: "Vérification…",
  approving: "Connexion…",
  otherServer: "Ce QR code vient d'un autre serveur que le vôtre : connectez l'appareil à votre serveur, puis réessayez.",
  done: "Terminé",

  // ── Les sessions ouvertes par code ──
  sessionsTitle: "Appareils connectés",
  noSessions: "Aucun appareil connecté par code.",
  connectedOn: "Connecté le {{date}}",
  disconnect: "Déconnecter",
  disconnectConfirm: "Déconnecter cet appareil ? Il faudra le reconnecter pour l'utiliser.",
  notificationTitle: "Nouvel appareil connecté",
  notificationNotYou: "Ce n'était pas vous ? Déconnectez-le.",

  // ── Se connecter, sur le nouvel appareil ──
  searching: "Recherche de votre serveur…",
  foundOnNetwork: "Trouvé sur votre réseau",
  noServerFound: "Aucun serveur trouvé sur ce réseau.",
  searchAgain: "Rechercher à nouveau",
  serverFromBefore: "Ce serveur ne propose pas encore la connexion rapide : connectez-vous avec votre nom et votre mot de passe.",
  showCode: "Sur un appareil déjà connecté, ouvrez Réglages › Connexion rapide et saisissez ce code.",
  showQr: "Ou visez ce code avec l'appareil photo de votre téléphone.",
  relayNote: "Votre serveur n'a pas été trouvé sur ce réseau : ce code passe par Internet.",
  expiresIn: "Expire dans {{time}}",
  newCode: "Nouveau code",
  typeAddress: "Saisir l'adresse du serveur",
  usePassword: "Utiliser un mot de passe",
  states: {
    expired: "Ce code a expiré.",
    denied: "La demande a été refusée.",
    failed: "La connexion n'a pas pu aboutir. Réessayez.",
  },

  // ── Administration : ce que le serveur permet (`rapid/settings`) ──
  admin: {
    description: "Un nouvel appareil affiche un code ; un compte déjà connecté le valide depuis Réglages › Connexion rapide. Aucun mot de passe à taper sur l'appareil.",
    enabled: "Connexion rapide",
    enabledHint: "Coupée, plus aucun appareil ne se connecte par code ; les appareils déjà connectés le restent.",
    account: "Téléphones et ordinateurs",
    accountHint: "Ils reçoivent une session complète du compte qui valide le code. Coupé : seuls les téléviseurs se connectent par code.",
    accountJellyfinOff: "La connexion rapide est coupée dans les réglages de Jellyfin : seuls les téléviseurs se connectent par code.",
    relay: "Depuis un autre réseau",
    relayHint: "Quand l'appareil ne trouve pas ce serveur sur son réseau, le code passe par le relais de Tentacle, qui ne voit jamais ni jeton ni nom de compte.",
    sessionsTitle: "Connectés par code, tous comptes",
    loadError: "Les réglages de la connexion rapide n'ont pas pu être lus.",
    saveError: "Le réglage n'a pas pu être enregistré. Réessayez.",
  },

  refusals: {
    disabled: "La connexion rapide est coupée sur ce serveur.",
    invalid_request: "Cette demande n'a pas pu être lue. Réessayez.",
    too_many_requests: "Trop d'essais : patientez quelques minutes.",
    unknown_code: "Code de connexion rapide inconnu",
    expired: "Ce code a expiré : affichez-en un nouveau sur l'appareil.",
    already_approved: "Ce code est déjà validé : l'appareil se connecte.",
    personal_session_required: "Connectez-vous avec votre propre compte pour valider un code.",
    demo_account: "Le compte de démonstration ne peut pas connecter d'appareil.",
    account_sessions_unavailable: "Sur ce serveur, la connexion rapide ne sert qu'aux téléviseurs.",
    key_mismatch: "Ce QR code ne correspond pas à la demande de l'appareil. Affichez un nouveau code.",
    no_address: "Ce serveur n'a pas d'adresse joignable depuis l'extérieur (Administration › Accès à distance).",
    relay_unavailable: "Le service de connexion à distance ne répond pas. Réessayez plus tard, ou saisissez l'adresse du serveur sur l'appareil.",
    jellyfin_unreachable: "Jellyfin ne répond pas. Réessayez dans un instant.",
    server_error: "Le serveur n'a pas pu répondre. Réessayez.",
    rapid_unavailable: "Ce serveur ne propose pas encore la connexion rapide.",
    rapid_disabled: "La connexion rapide est coupée sur ce serveur.",
    rapid_account_unavailable: "Sur ce serveur, la connexion rapide ne sert qu'aux téléviseurs : utilisez votre mot de passe.",
    rapid_rate_limited: "Trop de demandes : patientez quelques minutes.",
    rapid_relay_unavailable: "Le service de connexion à distance ne répond pas : saisissez l'adresse de votre serveur.",
  },
};
