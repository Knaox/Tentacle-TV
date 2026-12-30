/**
 * « LANCER LA SOIRÉE » : des titres choisis à lire à la suite — la règle du
 * bureau et du mobile (`core/…/library/wall/evening.rs`). La liste la pose, le
 * lecteur la suit : le titre d'après y prend la place de l'épisode suivant. Un
 * titre ouvert hors de la soirée ne la suit pas, et ne l'arrête pas : y revenir
 * la reprend. Rien n'est gardé d'un lancement à l'autre. Module pur.
 */

/** Une soirée ne va pas plus loin. */
export const EVENING_MOST = 40;

export interface EveningTitle {
  /** Ce qui se LIT : le film, ou l'épisode à reprendre d'une série. */
  itemId: string;
  name: string;
  /** Le nom de la série d'un épisode. */
  series?: string;
}

/** Les titres d'une soirée, dans l'ordre montré : ceux qui sont vus n'en sont pas. */
export function eveningOf<T extends { watched: boolean }>(titles: readonly T[]): T[] {
  return titles.filter((title) => !title.watched).slice(0, EVENING_MOST);
}

function neighbour(evening: readonly EveningTitle[], itemId: string, step: 1 | -1): EveningTitle | null {
  const at = evening.findIndex((title) => title.itemId === itemId);
  return at < 0 ? null : evening[at + step] ?? null;
}

/** Ce qui suit ce titre ; `null` : il n'en est pas, ou c'est le dernier. */
export const eveningAfter = (evening: readonly EveningTitle[], itemId: string): EveningTitle | null => neighbour(evening, itemId, 1);

/** Ce qui le précède. */
export const eveningBefore = (evening: readonly EveningTitle[], itemId: string): EveningTitle | null => neighbour(evening, itemId, -1);

/** La durée cumulée des FILMS d'une liste, en minutes ; `null` : aucun film (une série ne se compte pas). */
export function moviesMinutes(items: readonly { movie: boolean; minutes: number }[]): number | null {
  const movies = items.filter((item) => item.movie);
  return movies.length === 0 ? null : movies.reduce((sum, item) => sum + item.minutes, 0);
}
