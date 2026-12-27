/**
 * Le mouvement de chaque écran de l'app, une seule table : l'appelant ouvre une adresse, jamais une
 * animation. Un écran refait y ajoute `bleed: true` : il passe sous la colonne d'iPad et pose ses marges
 * lui-même (`useShellInsets`) ; ceux d'aujourd'hui sont posés à côté.
 */
import type { MotionStackOptions } from "./motionTypes";

export type RouteMotion = MotionStackOptions & {
  /** Sur tablette, la page est une racine de la colonne : un fondu, pas une étape de plus. */
  column?: boolean;
};

const param = (kind: string, name: string) => (params: Record<string, unknown>) => {
  const value = params[name];
  return typeof value === "string" && value ? `${kind}:${decoded(value)}` : null;
};

/** Une clé d'extension (`ext:<greffon>:<id>`) arrive encodée dans l'adresse. */
function decoded(value: string): string {
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

/** Seul à l'écran, sans barre : il monte, on le tire pour le quitter. */
const ALONE: RouteMotion = { motion: "rise", edge: false, chrome: "none", orientation: "all" };

export const ROUTE_MOTION: Readonly<Record<string, RouteMotion>> = {
  "(auth)": { motion: "fade", chrome: "none" },
  // Chaque onglet dit s'il passe sous la colonne (`(tabs)/_layout`, `BLEED_TABS`).
  "(tabs)": { motion: "fade", bleed: true },
  octave: { motion: "fade", bleed: true },
  // « À l'écoute » : au-dessus des deux modes, sans en changer.
  listening: { motion: "rise", bleed: true, edge: false, chrome: "none" },

  // Une adresse que l'app ne connaît pas.
  "+not-found": { motion: "fade", bleed: true },

  // Regarder
  "media/[itemId]": { motion: "zoom", bleed: true, scene: true, origin: param("media", "itemId") },
  "person/[personId]": { motion: "zoom", bleed: true, origin: param("person", "personId") },
  "watch/[itemId]": { ...ALONE, bleed: true },
  trailer: { ...ALONE, bleed: true },
  search: { motion: "fade", bleed: true, chrome: "search" },
  "library/[libraryId]": { motion: "slide", bleed: true, column: true },
  watchlist: { motion: "slide", bleed: true, column: true },
  favorites: { motion: "slide", bleed: true, column: true },
  swipe: { motion: "none" },
  // « Vos goûts » : seul à l'écran, il monte et se tire pour le quitter.
  taste: { motion: "rise", edge: false, chrome: "none", bleed: true },
  stats: { motion: "slide", bleed: true },

  // « Votre groupe », et l'affinité : ses cartes se lancent de côté, le bord de l'écran leur est laissé.
  "watch-together/index": { motion: "slide", bleed: true, column: true },
  "watch-together/affinity": { motion: "slide", bleed: true, edge: false, chrome: "none" },

  // Sur cet appareil
  "on-device/index": { motion: "slide", column: true, bleed: true },
  "on-device/library": { motion: "slide", bleed: true },
  // Des adresses d'hier, qui mènent à la fiche : elles ne se montrent pas.
  "on-device/item/[itemId]": { motion: "none" },
  "on-device/series/[seriesKey]": { motion: "none" },

  // Entrer, changer de profil
  "who-is-watching": { ...ALONE, bleed: true, pull: false },
  "pair-tv": { motion: "slide", bleed: true },
  "quick-connect": { motion: "slide", bleed: true },

  // Moi et les réglages
  family: { motion: "slide", bleed: true },
  avatars: { motion: "slide", bleed: true },
  "profile/[section]": { motion: "slide", bleed: true },
  "settings/data": { motion: "slide" },
  "settings/devices": { motion: "slide", bleed: true },
  "settings/invites": { motion: "slide", bleed: true },
  "settings/media-languages": { motion: "slide", bleed: true },
  "settings/notifications": { motion: "slide" },
  "settings/on-device": { motion: "slide" },
  "settings/password": { motion: "slide", bleed: true },
  "settings/personalization": { motion: "slide" },
  "settings/playback": { motion: "slide" },
  "admin/sessions": { motion: "slide", bleed: true },
  support: { motion: "slide", bleed: true },
  about: { motion: "slide", bleed: true },
  credits: { motion: "slide", bleed: true },
  licenses: { motion: "slide", bleed: true },
  "license-text": { motion: "slide", bleed: true },
  "whats-new": { motion: "slide", bleed: true },
  "plugin/[pluginId]": { motion: "slide", bleed: true },
  // Une page d'extension : la sienne, une vue empilée, un élément ouvert comme une fiche. Seule la WebView d'avant n'est pas refaite :
  // `PluginRoute` la pose à côté de la colonne lui-même.
  "plugin/view": { motion: "slide", bleed: true },
  "plugin/title": { motion: "zoom", bleed: true, scene: true, origin: param("view", "key") },

  // Bancs de développement : seuls à l'écran.
  "dev/kit": { motion: "slide", chrome: "none" },
  "dev/core-data": { motion: "slide", chrome: "none" },
  "dev/room": { motion: "slide", bleed: true },
  "dev/reorder": { motion: "slide", chrome: "none" },
  // Le banc des mouvements vit DANS la coquille : c'est elle qu'il éprouve.
  "dev/motion": { motion: "slide", bleed: true },
  "dev/motion-title": { motion: "zoom", bleed: true, scene: true, origin: param("media", "id") },
  "dev/motion-page": { motion: "slide", bleed: true },
  "dev/motion-rise": { motion: "rise", bleed: true, chrome: "none" },
};

/** Les pages d'Octave, dans leur propre pile : la pochette devient l'album, et y revient. */
export const octaveMotion: Readonly<Record<string, MotionStackOptions>> = {
  index: { motion: "fade" },
  search: { motion: "fade" },
  library: { motion: "fade" },
  device: { motion: "slide" },
  liked: { motion: "slide" },
  playlists: { motion: "slide" },
  "album/[id]": { motion: "zoom", origin: param("album", "id") },
  "playlist/[id]": { motion: "zoom", origin: param("playlist", "id") },
  "artist/[id]": { motion: "zoom", origin: param("artist", "id") },
  "mood/[id]": { motion: "slide" },
  "mix/[key]": { motion: "slide" },
  "home-mix/[id]": { motion: "slide" },
  import: { motion: "slide" },
  account: { motion: "slide" },
  settings: { motion: "slide" },
  profiles: { motion: "slide" },
};

/** Les options d'un écran sur CET appareil. */
export function routeOptions(motion: RouteMotion, tablet: boolean): MotionStackOptions {
  const { column, ...options } = motion;
  return tablet && column ? { ...options, motion: "fade" } : options;
}
