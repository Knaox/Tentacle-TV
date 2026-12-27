import type { EngineSettings } from "@/player/engine/engineSettings";
import { isPlayerSettingShown, type PlayerSettingId, type PlayerSettingsContext } from "@/player/engine/playerSettingsPlatforms";

type OptionId = Extract<PlayerSettingId, "preferSystemAtmos" | "styledSubtitlesViaMpv" | "matchScreenFrameRate">;

/** Les cas particuliers du lecteur : sa clé de texte (`preferences`), et le réglage qu'il tient. */
const OPTIONS: readonly { id: OptionId; setting: keyof EngineSettings & ("preferSystemAtmos" | "styledSubtitlesViaMpv" | "matchFrameRate") }[] = [
  { id: "preferSystemAtmos", setting: "preferSystemAtmos" },
  { id: "styledSubtitlesViaMpv", setting: "styledSubtitlesViaMpv" },
  { id: "matchScreenFrameRate", setting: "matchFrameRate" },
];

/** Ceux que CETTE plateforme a vraiment. */
export const playerOptionsHere = (here: PlayerSettingsContext) => OPTIONS.filter((option) => isPlayerSettingShown(option.id, here));
