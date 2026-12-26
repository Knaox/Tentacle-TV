/** Une saison longue se montre par tranches : trois cents images ne se montent pas d'un coup, ni ne se parcourent. PUR. */
export const RANGE = 20;

export interface EpisodeRange {
  key: string;
  start: number;
  end: number;
}

/** Les tranches d'une saison de `count` épisodes. Une seule : pas de choix à montrer. Une fin de moins de cinq rejoint la précédente. */
export function episodeRanges(count: number): EpisodeRange[] {
  const ranges: EpisodeRange[] = [];
  for (let start = 0; start < count; start += RANGE) ranges.push({ key: String(start), start, end: Math.min(count, start + RANGE) });
  const last = ranges[ranges.length - 1];
  if (ranges.length > 1 && last && last.end - last.start < 5) {
    ranges.pop();
    ranges[ranges.length - 1]!.end = count;
  }
  return ranges;
}

/** La tranche où s'ouvrir : celle de l'épisode à reprendre, sinon du premier qu'on n'a pas vu, sinon la première. */
export function openingRange(episodes: readonly { id: string; watched: boolean }[], ranges: readonly EpisodeRange[], currentId: string | null): string {
  const current = currentId ? episodes.findIndex((one) => one.id === currentId) : -1;
  const at = current >= 0 ? current : episodes.findIndex((one) => !one.watched);
  return (ranges.find(({ start, end }) => at >= start && at < end) ?? ranges[0])?.key ?? "0";
}
