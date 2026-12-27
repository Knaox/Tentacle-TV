/** « 1:03:48 », « 3:18 » : les minutes ne prennent un zéro qu'après une heure. */
export function clockText(seconds: number): string {
  const total = Math.max(0, Math.floor(Number.isFinite(seconds) ? seconds : 0));
  const pad = (value: number) => String(value).padStart(2, "0");
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(total % 60)}` : `${minutes}:${pad(total % 60)}`;
}

/** La place d'un instant sur la barre, de 0 à 1. */
export function shareOf(seconds: number, duration: number): number {
  return duration > 0 ? Math.min(1, Math.max(0, seconds / duration)) : 0;
}

/** Le chapitre où tombe cet instant ; `null` : avant le premier, ou aucun. */
export function chapterAt<C extends { atSeconds: number }>(chapters: readonly C[], seconds: number): C | null {
  let found: C | null = null;
  for (const chapter of chapters) {
    if (chapter.atSeconds > seconds) break;
    found = chapter;
  }
  return found;
}
