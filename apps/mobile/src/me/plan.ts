/**
 * LA MISE EN PAGES de « Moi » : quelle page porte chaque réglage, et dans quel groupe. Le moteur dit ce qui existe ici (`handheldHere`,
 * d'après le catalogue partagé avec le web et le bureau) ; ici, seulement où le ranger. Une page dont plus rien n'existe disparaît.
 *
 * Rangées par ce qu'on vient y faire, ce qui sert souvent en premier : regarder, mettre l'app à son goût, puis soi et ses appareils.
 */
import type { IconName } from "@/kit";

export type MeSectionId = "account" | "playback" | "appearance" | "home" | "devices" | "offline" | "notifications" | "help";
export type MeGroupId = "watch" | "taste" | "you";

export interface MeSection {
  id: MeSectionId;
  group: MeGroupId;
  icon: IconName;
  /** Son nom, et ce qu'on y trouve. */
  label: string;
  note: string;
  /** Les entrées du catalogue qu'elle porte. */
  entries: readonly string[];
}

export const ME_GROUPS: readonly { id: MeGroupId; label: string }[] = [
  { id: "watch", label: "settingsMobile:me.groupWatch" },
  { id: "taste", label: "settingsMobile:me.groupTaste" },
  { id: "you", label: "settingsMobile:me.groupYou" },
];

export const ME_SECTIONS: readonly MeSection[] = [
  {
    id: "playback", group: "watch", icon: "play-regular", label: "settingsMobile:me.playbackTitle", note: "settingsMobile:me.playbackNote",
    entries: [
      "intros", "nextAutoPlay", "stillWatching", "mediaLanguages", "subtitleSize", "subtitlePosition", "dataSaver", "engine", "engineOptions",
      "advancedOnDesktop",
    ],
  },
  {
    id: "offline", group: "watch", icon: "arrow_line_down-regular", label: "settingsMobile:sections.offline", note: "settingsMobile:me.offline",
    entries: ["offlineTitles", "goOffline", "offlineSpace", "wifiOnly", "backgroundTransfers", "notifyReady", "liveTransfers", "removeAllOffline"],
  },
  {
    id: "home", group: "taste", icon: "house-regular", label: "profile:homeAndRecommendations", note: "settingsMobile:me.home",
    entries: ["personalization", "trendingNow"],
  },
  {
    id: "appearance", group: "taste", icon: "palette-regular", label: "settingsMobile:me.appearanceTitle", note: "settingsMobile:me.appearanceNote",
    entries: ["theme", "liquidGlass", "language", "bootIntro", "bootSound"],
  },
  { id: "notifications", group: "taste", icon: "bell-regular", label: "settingsMobile:sections.notifications", note: "settingsMobile:me.notifications", entries: ["notifications"] },
  {
    id: "account", group: "you", icon: "user-regular", label: "settingsMobile:sections.account", note: "settingsMobile:me.account",
    entries: ["photo", "userName", "password", "family", "switchProfile", "askAtLaunch", "changeServer", "invites", "sessions", "clearCache", "deleteAccount"],
  },
  { id: "devices", group: "you", icon: "television-regular", label: "settingsMobile:sections.tv", note: "settingsMobile:me.devices", entries: ["devices"] },
  { id: "help", group: "you", icon: "lifebuoy-regular", label: "settingsMobile:sections.help", note: "settingsMobile:me.help", entries: ["support", "about", "privacyPolicy"] },
];

/** La phrase des pastilles n'a plus sa ligne : chaque groupe dit sa portée à côté de son titre. */
export const NOT_A_ROW: ReadonlySet<string> = new Set(["scopeIntro"]);

/** Les noms d'avant, dans un lien ou une notification déjà posée. */
const ALIASES: Readonly<Record<string, MeSectionId>> = {
  player: "playback", colors: "appearance", data: "playback", personalization: "home", "on-device": "offline", tv: "devices", server: "account",
};

export function findSection(id: string | undefined): MeSection | undefined {
  const wanted = id === undefined ? undefined : ALIASES[id] ?? id;
  return ME_SECTIONS.find((section) => section.id === wanted);
}

/** Les pages à montrer, d'après ce qui existe ici. */
export function sectionsHere(entries: Readonly<Record<string, unknown>>): MeSection[] {
  return ME_SECTIONS.filter((section) => section.entries.some((entry) => entry in entries));
}

/** Les mêmes, par groupe ; un groupe vide ne se titre pas. */
export function groupsHere(entries: Readonly<Record<string, unknown>>): { id: MeGroupId; label: string; sections: MeSection[] }[] {
  const here = sectionsHere(entries);
  return ME_GROUPS.map((group) => ({ ...group, sections: here.filter((section) => section.group === group.id) })).filter(({ sections }) => sections.length > 0);
}
