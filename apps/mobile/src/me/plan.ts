/**
 * LA MISE EN PAGES de « Moi » : quelle page porte chaque réglage. Le moteur dit ce qui existe ici (`handheldHere`, d'après le
 * catalogue partagé avec le web et le bureau) ; ici, seulement où le ranger. Une page dont plus rien n'existe disparaît.
 */
import type { IconName } from "@/kit";

export type MeSectionId = "account" | "playback" | "colors" | "home" | "devices" | "offline" | "notifications" | "help";

export interface MeSection {
  id: MeSectionId;
  icon: IconName;
  /** Son nom, et ce qu'on y trouve. */
  label: string;
  note: string;
  /** Les entrées du catalogue qu'elle porte ; vide : elle est toujours là. */
  entries: readonly string[];
}

export const ME_SECTIONS: readonly MeSection[] = [
  {
    id: "account", icon: "user-regular", label: "settingsMobile:sections.account", note: "settingsMobile:me.account",
    entries: ["photo", "userName", "password", "family", "switchProfile", "askAtLaunch", "changeServer", "invites", "sessions", "clearCache", "deleteAccount"],
  },
  {
    id: "playback", icon: "play-regular", label: "settingsMobile:sections.playback", note: "settingsMobile:me.playback",
    entries: [
      "intros", "nextAutoPlay", "stillWatching", "mediaLanguages", "language", "theme", "liquidGlass", "subtitleSize", "subtitlePosition",
      "dataSaver", "engine", "engineOptions", "bootIntro", "bootSound", "advancedOnDesktop",
    ],
  },
  { id: "colors", icon: "palette-regular", label: "settingsMobile:me.colorsTitle", note: "settingsMobile:me.colors", entries: [] },
  { id: "home", icon: "house-regular", label: "profile:homeAndRecommendations", note: "settingsMobile:me.home", entries: ["personalization", "trendingNow"] },
  { id: "devices", icon: "television-regular", label: "settingsMobile:sections.tv", note: "settingsMobile:me.devices", entries: ["devices"] },
  {
    id: "offline", icon: "arrow_line_down-regular", label: "settingsMobile:sections.offline", note: "settingsMobile:me.offline",
    entries: ["offlineTitles", "goOffline", "offlineSpace", "wifiOnly", "backgroundTransfers", "notifyReady", "liveTransfers", "removeAllOffline"],
  },
  { id: "notifications", icon: "bell-regular", label: "settingsMobile:sections.notifications", note: "settingsMobile:me.notifications", entries: ["notifications"] },
  { id: "help", icon: "lifebuoy-regular", label: "settingsMobile:sections.help", note: "settingsMobile:me.help", entries: ["support", "about", "privacyPolicy"] },
];

/** La phrase des pastilles n'a plus sa ligne : chaque groupe dit sa portée à côté de son titre. */
export const NOT_A_ROW: ReadonlySet<string> = new Set(["scopeIntro"]);

/** Les noms d'avant, dans un lien ou une notification déjà posée. */
const ALIASES: Readonly<Record<string, MeSectionId>> = {
  player: "playback", appearance: "playback", data: "playback", personalization: "home", home: "home", "on-device": "offline", tv: "devices",
};

export function findSection(id: string | undefined): MeSection | undefined {
  const wanted = id === undefined ? undefined : ALIASES[id] ?? id;
  return ME_SECTIONS.find((section) => section.id === wanted);
}

/** Les pages à montrer, d'après ce qui existe ici. */
export function sectionsHere(entries: Readonly<Record<string, unknown>>): MeSection[] {
  return ME_SECTIONS.filter((section) => section.entries.length === 0 || section.entries.some((entry) => entry in entries));
}
