import type { LibraryPrefChoice } from "@tentacle-tv/core/generated/LibraryPrefChoice";
import type { LibraryPrefChoices } from "@tentacle-tv/core/generated/LibraryPrefChoices";
import type { LibraryPreference } from "@tentacle-tv/core/generated/LibraryPreference";
import type { Speaker } from "@/utils/said";

const NO_SUBTITLES = "none";

/**
 * Le résumé d'une bibliothèque sur sa ligne : « Audio : Français, sous-titres : Anglais (Forcés uniquement) », ou `null` quand
 * rien n'est choisi. Des sous-titres désactivés ne s'annoncent pas.
 */
export function summarize(
  pref: Pick<LibraryPreference, "audioLang" | "subtitleLang" | "subtitleMode"> | null, choices: LibraryPrefChoices, say: Speaker["say"], words: { audio: string; subtitles: string },
): string | null {
  if (!pref) return null;
  const named = (list: readonly LibraryPrefChoice[], code: string | null | undefined) => {
    const found = code ? list.find((one) => one.code === code) : undefined;
    return found && say(found.label);
  };
  const audio = named(choices.audio, pref.audioLang);
  const subtitle = pref.subtitleMode === NO_SUBTITLES ? undefined : named(choices.subtitles, pref.subtitleLang);
  const mode = named(choices.modes, pref.subtitleMode);
  const parts = [audio && `${words.audio} : ${audio}`, subtitle && `${words.subtitles} : ${subtitle}${mode ? ` (${mode})` : ""}`];
  return parts.filter(Boolean).join(", ") || null;
}
