export default {
  // Existing keys (local pairing flow)
  pairDevice: "Pair device",
  enterCode: "Enter the 4-character code shown on your TV screen.",
  pair: "Pair",
  pairing: "Pairing...",
  pairSuccess: "Device \"{{name}}\" paired successfully!",
  codeInvalid: "Invalid or expired code. Check the code on your TV and try again.",
  codeExpireNote: "The code expires after 5 minutes. If expired, generate a new one.",
  tvPairTitle: "Pair this device",
  tvPairInstructions: "On your phone, open Tentacle TV, then Profile › Devices and TVs; on a computer, “Pair TV” in the menu. Enter this code.",
  codeExpired: "Code expired",
  expiresIn: "Expires in {{time}}",
  generateNewCode: "Generate new code",
  pairingSuccess: "Pairing successful!",
  welcomeUser: "Welcome, {{username}}",
  howToConnect: "How would you like to connect?",
  pairWithCode: "Pair with a code",
  pairWithCodeDesc: "Enter a code from the web app",
  manualLogin: "Sign in manually",
  manualLoginDesc: "Enter username and password",
  checkServer: "Check server",
  serverConnected: "Server connected successfully!",
  tvRemoteHint: "Use the remote to enter your server address.",
  changeServer: "Change server",

  // Relay pairing (TV welcome)
  showPairingCode: "Show pairing code",
  configureManually: "Configure manually",
  tvWelcomeTitle: "Welcome to Tentacle TV",
  tvWelcomeSubtitle: "Pair this device to start watching.",
  cancel: "Cancel",

  // Provisioning code entry (TV store reviewers)
  haveCode: "I have a pairing code",
  enterProvisioningTitle: "Enter a pairing code",
  enterProvisioningSubtitle: "Enter the 12-character code provided to pair this device.",
  validateCode: "Validate code",
  checkingCode: "Checking...",
  codeProgress: "{{count}} / {{total}} characters",
  clearCode: "Clear",
  enterCodeRemoteHint: "Use the remote to enter the code, character by character. It validates automatically.",

  // Relay pairing (Web/Mobile enter code)
  pairYourTV: "Pair your TV",
  enterTVCode: "Enter the 4-character code shown on your TV screen.",
  pairTV: "Pair TV",
  tvPairedSuccess: "TV paired successfully!",
  pairAnotherTv: "Pair another TV",
  codeCharacter: "Code character {{index}}",
  relayError: "Could not reach the pairing service. Try again later.",

  // Paired devices management
  pairedDevices: "Paired devices",
  noPairedDevices: "No paired devices.",
  lastActive: "Last active: {{date}}",
  revoke: "Revoke",
  revokeConfirm: "Revoke this device? It will have to be paired again to be used.",
  devicesLoadError: "Could not load your paired devices.",

  // "Pairing expired" banner (device Jellyfin token dead server-side)
  pairingExpiredBanner: "Pairing expired — reconfirm pairing from your profile to restore progress saving.",
  tvPairingExpiredTitle: "Pairing expired",
  tvPairingExpiredText: "Reconfirm it from your profile, on your phone, to keep your progress.",

  // Jumelage indisponible : aucune adresse du serveur qu'une TV puisse joindre
  // (rien d'annoncé, et ce client parle au serveur par `localhost`).
  pairingUnavailable: "TV pairing is unavailable: this server has no address a TV can reach. Contact the administrator.",
  pairingUnavailableAdmin: "This server has no address a TV can reach. Open Tentacle through this machine's local network address, or set the server address.",
  pairingConfigureNow: "Configure now",

  // The CLIENT's pairing screen — the one shown after forgetting the device.
  // It asks the relay for its own code: at that point the server is known, it
  // is the one serving the page, and the detour through the shell is moot.
  tvPreparingCode: "Preparing your code…",
  tvRetry: "Try again",

  tvNonJumeleTitre: "TV not paired",
  tvNonJumeleTexte:
    "This device is no longer linked to your account.",
  // The client cannot bring back the code screen: a page served over HTTP
  // cannot navigate to `file://`. Only a relaunch does, and the button now
  // says so instead of closing the app without warning.
  tvNonJumeleRelance:
    "Quit the app, then relaunch Tentacle TV from the TV menu: a new code will be shown.",
  tvQuitter: "Quit the app",

  // "Account" section of the TV settings.
  tvCompteJumele: "Paired account",
  tvServeur: "Server",
  tvVersion: "Version",
  tvOublierTitre: "Forget this pairing",
  redirectingHome: "Opening home…",
  tvOublierConfirmer: "Confirm",
  tvOublierTexte:
    "This TV will no longer be linked to your account and the app will close. Relaunch it to show a new code.",

  // « Déjumeler cet appareil » de la refonte (Apple TV), à double appui :
  // réglages (onglet Compte) et voile hors ligne — une seule source.
  tvUnpairDevice: "Unpair this device",
  tvUnpairConfirm: "Confirm unpairing",
  tvUnpairHint: "Press OK again: this TV will forget your account.",

  // "About" section of the TV settings.
  tvPlateforme: "Device",

  // Code screen (TV redesign): the three steps on the phone, one per line,
  // and the label of the code.
  tvStepOpenApp: "On your phone or computer, open Tentacle TV.",
  tvStepPairTv: "Go to Settings, then “Pair TV”.",
  tvStepEnterCode: "Enter the code shown on this screen.",
  tvYourCode: "Your code",

  // "Username and password" step of the pairing (TV redesign, Apple TV):
  // after the manually entered server. The title, labels and button come
  // from the `auth` namespace; "Pair with a code" (`pairWithCode`) leads to
  // the server code.
  tvLoginSubtitle: "Use the username and password of your account on this server.",
  tvUsernamePlaceholder: "Your username",
  tvPasswordPlaceholder: "Your password",
  tvLoginHint: "Type with the remote, or with your iPhone when it offers to.",
  tvLoginHintAndroid: "Type with the remote, or from your phone with the Google TV app.",
  tvLoginInvalid: "Incorrect username or password. Check them, then try again.",
  tvLoginRefused:
    "This account can't sign in: it's disabled, locked after too many failed attempts, or restricted. Contact your server administrator.",
  tvLoginTooMany: "Too many sign-in attempts. Wait a minute, then try again.",
  tvLoginTooManyPairings: "Too many pairings from this network in a short time. Try again in an hour.",
  tvLoginJellyfinDown: "The server can't reach Jellyfin. Try again in a moment.",
  tvLoginServerError: "The server returned an error ({{status}}). Try again in a moment.",
  tvLoginFailed: "Sign-in failed. Try again in a moment.",

  // Quick Connect: a Tentacle server's, and Jellyfin's own when connected directly (engine, `pair_entry`).
  quick: {
    already: "This code is already approved: the device is signing in.",
    approved: "Done: the device is signing in to your account.",
    badCode: "The code has six digits.",
    busy: "Connecting…",
    codeLabel: "Quick Connect code",
    expireNote: "A code lasts ten minutes. If it has expired, ask the device for a new one.",
    failed: "The sign-in didn't go through. Try again.",
    hint: "On the device you want to connect, choose “Quick Connect”, then enter here the six-digit code it shows.",
    lead: "Connect any device to your account: a TV, a phone, another computer, any Jellyfin app.",
    name: "Quick Connect",
    nameJellyfin: "Jellyfin Quick Connect",
    off: "Quick Connect is not active on this server. Ask your server administrator to enable it.",
    submit: "Connect the device",
    unknown: "Unknown Quick Connect code. A code lasts ten minutes: ask the device for a new one.",
  },
  // Direct connection to a Jellyfin (mobile, desktop).
  directPasswordOptional: "Leave the password empty if the account has none.",
  directPublicUsers: "Accounts on this server",
  directStarting: "This Jellyfin is starting up. Try again in a moment.",
  directTooOld: "This Jellyfin runs version {{version}}: Tentacle needs version {{min}} or newer.",
  directKnownServer: "Used before",
  directOnNetwork: "On this network",
  directNewCode: "New code",

  // TV pairing by QR code (Mue TV, 1.30.0): what to do on the phone, one gesture per line.
  tvScanTitle: "Point your phone at this code",
  tvScanCamera: "Open the camera",
  tvScanCameraHint: "The one on your phone, as if to take a picture.",
  tvScanAim: "Point it at the QR code",
  tvScanAimHint: "Tap the link that appears: the Tentacle TV app opens by itself.",
  tvScanAllow: "Tap “Authorize”",
  tvScanAllowHint: "The TV opens right away, on your account.",
  tvScanQr: "Pairing QR code",
  tvScanWithout: "Without a camera, in the mobile app:",
  tvScanMe: "Me",
  tvScanDevices: "TV and devices",
  tvUsePassword: "Use a password",
  tvRefused: "Request denied: nobody got in.",
  tvRefusedTitle: "Here is a new code to try again",
  tvJellyfinQuickHint: "In a Jellyfin app already signed in: your profile, then Quick Connect.",
  tvSignInTitle: "Sign in",
  tvSignInNote: "With the account you have on {{server}}.",
  tvYourServer: "Your server",
  tvPairedBody: "This TV is yours. It will recognize you next time.",

  // The same screen, its other states, and where the code comes from (1.30.0).
  /** A four-character pairing code: today's mobile app still asks for it. */
  tvScanAllowTyped: "Type the code below if the app asks for it: the TV opens right away.",
  tvCodeFailed: "No code for now.",
  tvCodeFailedTitle: "The pairing service is not responding",
  tvCodeExpired: "Code expired: nobody got in.",
  tvCodeExpiredTitle: "Ask for a new code to try again",
  tvCodeByRelay: "Server not known yet: the code goes over the Internet.",
  tvServerNear: "Server “{{name}}”, found on this network.",
  tvServerAway: "Server “{{name}}”, reached over the Internet.",
  tvYourServerNote: "The address of your Tentacle server.",
  tvServerPlaceholder: "tentacle.example.com",
  tvBackToQr: "Back to the QR code",
  tvContinue: "Continue",
  // Un Jellyfin en direct, sans serveur Tentacle (TV).
  tvKindTentacle: "Tentacle server",
  tvYourJellyfinNote: "The address of your Jellyfin server, without going through Tentacle.",
  tvJellyfinPlaceholder: "jellyfin.example.com",
  tvJellyfinCodeRenewed: "The previous code expired: here is a new one.",
  tvJellyfinCodeComing: "A code is on its way…",
  tvJellyfinCodeUnavailable: "No code right now. A new request is sent automatically.",
  tvJellyfinCodeOff: "Quick Connect is not enabled on this Jellyfin: use your name and password.",
} as const;
