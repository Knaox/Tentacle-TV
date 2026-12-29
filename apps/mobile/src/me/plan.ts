/**
 * LE DESSIN des pages de « Moi » : l'icône et les mots de chacune. Laquelle porte quel réglage, dans quel groupe, et lesquelles
 * existent ici, c'est le moteur qui le dit (`core/…/accounts/handheld/plan.rs`, rendu par `handheldHere`).
 */
import type { HandheldGroup } from "@tentacle-tv/core/generated/HandheldGroup";
import type { HandheldGroupId } from "@tentacle-tv/core/generated/HandheldGroupId";
import type { HandheldSection } from "@tentacle-tv/core/generated/HandheldSection";
import type { IconName } from "@/kit";

export type MeSectionId = HandheldSection;

export interface MeSection {
  id: MeSectionId;
  icon: IconName;
  /** Son nom, et ce qu'on y trouve. */
  label: string;
  note: string;
}

export const GROUP_LABEL: Readonly<Record<HandheldGroupId, string>> = {
  watch: "settingsMobile:me.groupWatch", taste: "settingsMobile:me.groupTaste", you: "settingsMobile:me.groupYou",
};

const SECTIONS: Readonly<Record<MeSectionId, Omit<MeSection, "id">>> = {
  playback: { icon: "play-regular", label: "settingsMobile:me.playbackTitle", note: "settingsMobile:me.playbackNote" },
  offline: { icon: "arrow_line_down-regular", label: "settingsMobile:sections.offline", note: "settingsMobile:me.offline" },
  home: { icon: "house-regular", label: "profile:homeAndRecommendations", note: "settingsMobile:me.home" },
  appearance: { icon: "palette-regular", label: "settingsMobile:me.appearanceTitle", note: "settingsMobile:me.appearanceNote" },
  notifications: { icon: "bell-regular", label: "settingsMobile:sections.notifications", note: "settingsMobile:me.notifications" },
  account: { icon: "user-regular", label: "settingsMobile:sections.account", note: "settingsMobile:me.account" },
  devices: { icon: "television-regular", label: "settingsMobile:sections.tv", note: "settingsMobile:me.devices" },
  help: { icon: "lifebuoy-regular", label: "settingsMobile:sections.help", note: "settingsMobile:me.help" },
};

export const sectionOf = (id: MeSectionId): MeSection => ({ id, ...SECTIONS[id] });

/** Les noms d'avant, dans un lien ou une notification déjà posée. */
const ALIASES: Readonly<Record<string, MeSectionId>> = {
  player: "playback", colors: "appearance", data: "playback", personalization: "home", "on-device": "offline", tv: "devices", server: "account",
};

const isSection = (id: string): id is MeSectionId => Object.hasOwn(SECTIONS, id);

export function findSection(id: string | null | undefined): MeSection | undefined {
  if (!id) return undefined;
  const wanted = Object.hasOwn(ALIASES, id) ? ALIASES[id] : id;
  return isSection(wanted) ? sectionOf(wanted) : undefined;
}

/** Cette page existe-t-elle ici ? */
export const isHere = (groups: readonly HandheldGroup[], id: MeSectionId): boolean => groups.some(({ sections }) => sections.includes(id));
