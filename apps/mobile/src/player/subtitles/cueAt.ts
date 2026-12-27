import type { SubtitleCue } from "@tentacle-tv/core/generated/SubtitleCue";

/** La réplique à dire à cet instant, et l'instant où il faudra regarder de nouveau. */
export interface CueNow {
  cue: SubtitleCue | null;
  /** Le prochain bord (secondes) ; `null` : plus aucun. */
  until: number | null;
}

/** Les répliques sont dans l'ordre : la première qui n'est pas finie est celle qu'on dit, ou qu'on attend. */
export function cueNow(cues: readonly SubtitleCue[], seconds: number): CueNow {
  let low = 0;
  let high = cues.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (cues[middle].end <= seconds) low = middle + 1;
    else high = middle;
  }
  const cue = cues[low];
  if (!cue) return { cue: null, until: null };
  return cue.start <= seconds ? { cue, until: cue.end } : { cue: null, until: cue.start };
}
