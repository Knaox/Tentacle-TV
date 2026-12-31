#!/usr/bin/env node
// CE QUE LE MOBILE LIT ENCORE DES RÈGLES TYPESCRIPT, dossier par dossier. Comment cela se compte : `ts-rules.mjs`, commun à la TV.
//
//   node core/tools/mobile-ts-rules.mjs            # le relevé, et la garde (échoue si un dossier monte)
//   node core/tools/mobile-ts-rules.mjs --write    # abaisse les plafonds à ce qui reste (refuse d'en monter un)
//   node core/tools/mobile-ts-rules.mjs --files octave/offline   # les fichiers d'un dossier, et ce qu'ils prennent
//   node core/tools/mobile-ts-rules.mjs --write --raise          # monte un plafond : à dire dans le message du commit
import { runAsCommand } from "./ts-rules.mjs";

/**
 * CE QUI RESTE EN TYPESCRIPT, EXPRÈS (vague C, 29/12/2026) : chaque nom, et pourquoi le moteur ne le porte pas. Un nom de plus
 * ici est une décision : sa raison s'écrit avec lui, et « c'était plus vite fait » n'en est pas une.
 */
const exempt = [
  {
    why: "les jetons du thème : des couleurs, des tailles et des durées que l'écran dessine, pas une décision",
    package: "shared",
    names: [
      "BLUR_INTENSITY", "BORDER", "BRAND", "CTA", "DURATIONS", "EASINGS_BEZIER", "FONT_FAMILY", "FONT_SIZE", "FONT_WEIGHT", "GLOW_VIOLET",
      "LAYOUT", "LETTER_SPACING", "LINE_HEIGHT", "MOTION_PRESETS", "OVERLAY", "RADIUS", "SHADOW_RN", "SPACING", "SPRINGS", "STATUS",
      "STATUS_PAIRS", "SURFACE", "TEXT", "TYPE_PRESETS",
    ],
  },
  {
    why: "l'ouverture animée se décide à la première image, avant que le stockage soit relu, donc avant le moteur",
    package: "shared",
    names: ["BOOT_SOUND_MOBILE_BRIDGE_MARGIN_MS", "FRESH_PROCESS", "bootIntroTurn", "decideBootIntro", "formatIntroFrameReport"],
  },
  { why: "la langue du téléphone, pour les premiers mots de l'app : avant le moteur, qui la reçoit ensuite", package: "shared", names: ["detectLanguage"] },
  {
    why: "le système remet un fichier par une adresse, app fermée : la réécrire en route se fait dans l'instant, avant le moteur ; "
      + "ce sont les noms de paramètres que le natif écrit (`ShareIntake.kt`), aucune règle",
    package: "shared",
    names: ["releaseFileImportPath", "sharedAudioFiles"],
  },
  { why: "des listes de mots et de clés de texte : le moteur dit laquelle, l'app a la phrase", package: "shared", names: ["DB_MIGRATION_COPY", "DESKTOP_ONLY_SETTINGS", "EMOJI_CATEGORIES"] },
  { why: "le nom d'un paramètre dans l'adresse d'un écran de l'app", package: "shared", names: ["DETAIL_SEASON_PARAM"] },
  { why: "« traduire ce message ? » : un indice sur un texte déjà à l'écran, une bulle à la fois, dont rien ne dépend", package: "shared", names: ["isForeignMessage"] },
  {
    why: "du dessin, calculé pendant qu'il se dessine : la vague qui suit le son (à chaque image), une mosaïque en quatre cases, "
      + "une durée en « 3:42 » sur une rangée",
    package: "shared",
    names: ["ENERGY_START", "durationLabel", "newTrack", "playlistCoverLayout", "playlistCoverUrls", "stepEnergy"],
  },
  { why: "la taille d'une pochette selon la place qu'elle occupe, quand son adresse n'est pas venue d'une rangée du moteur", package: "api-client", names: ["releaseArtForPixels"] },
  {
    why: "le doigt sur une rangée ou une carte : lancer, mettre en pause ou dire qu'elle ne se lit pas, sans attendre une réponse. Ce qui "
      + "se lit, le moteur l'a déjà écrit dans la rangée (`playability`) ; `trackPlayability` ne sert qu'à une rangée gardée d'avant lui",
    package: "shared",
    names: ["isUnavailableAlbum", "playTrackGesture", "rowClickAction", "trackPlayability"],
  },
];

/** @type {import("./ts-rules.mjs").Profile} */
export const MOBILE = {
  app: "du mobile",
  command: "mobile-ts-rules.mjs",
  ceilings: "mobile-ts-rules.json",
  sources: [{ dir: "apps/mobile/src", as: "" }, { dir: "apps/mobile/app", as: "app" }],
  exempt,
};

runAsCommand(MOBILE, import.meta.url);
