/**
 * Les MOTS d'un titre sur les téléviseurs (« Mue TV ») : une durée, ce qu'il en
 * reste, une note — écrits partout pareil : « 2 h 08 », « 41 min », « 8,1 ».
 * Module pur.
 */

const TICKS_PER_MINUTE = 60 * 10_000_000;

/** « 2 h 08 », « 41 min » ; jamais « 0 min ». La même en français et en anglais. */
export function tvDuration(minutes: number): string {
  if (minutes < 60) {
    const short = Math.max(1, Math.round(minutes));
    // 59,6 minutes : une heure, pas « 60 min ».
    return short < 60 ? `${short} min` : "1 h 00";
  }
  const whole = Math.round(minutes);
  return `${Math.floor(whole / 60)} h ${String(whole % 60).padStart(2, "0")}`;
}

/** La durée d'un titre d'après Jellyfin (`RunTimeTicks`) ; `null` : inconnue. */
export function tvRuntime(ticks: number | null | undefined): string | null {
  return ticks != null && ticks > 0 ? tvDuration(ticks / TICKS_PER_MINUTE) : null;
}

/** Ce qu'il reste d'un titre commencé (`percent` : 0 à 100) ; `null` : pas commencé, fini, ou de durée inconnue. */
export function tvTimeLeft(ticks: number | null | undefined, percent: number | null | undefined): string | null {
  if (ticks == null || ticks <= 0 || percent == null || percent <= 0 || percent >= 100) return null;
  return tvDuration((ticks / TICKS_PER_MINUTE) * (1 - percent / 100));
}

/** « 8,1 » en français, « 8.1 » ailleurs. */
export function tvRating(rating: number, language: string): string {
  const text = rating.toFixed(1);
  return language.startsWith("fr") ? text.replace(".", ",") : text;
}

/** « S1 · É2 » en français, « S1 · E2 » ailleurs. */
export function tvEpisodeCode(season: number | null | undefined, episode: number | null | undefined, language: string): string {
  return `S${season ?? "?"} · ${language.startsWith("fr") ? "É" : "E"}${episode ?? "?"}`;
}
