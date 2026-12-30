import { isNavKey } from "./railKeys";

/**
 * « Mes demandes » : une PAGE de la barre (`RAIL_REQUESTS_KEY`), à la manière
 * de Ma liste — la barre à gauche, son entrée allumée, la liste, et l'affiche
 * de la ligne visée. Module pur : ce que le focus y fait.
 *
 * - Elle n'existe que si une extension sait dire ce que le compte attend (la
 *   garde, côté câblage) : son entrée ne s'organise pas et ne se pose nulle
 *   part — pendant le déplacement d'une entrée, elle est infocalisable.
 * - On y entre par la première demande ; vide, par la sortie de la page vide ;
 *   tant que la liste se lit, par rien (la barre garde le focus).
 * - Une ligne se focalise pour montrer son affiche ; OK dit seulement que le
 *   titre paraîtra là à son arrivée. Une demande arrivée quitte la liste : si
 *   elle avait le focus, la ligne qui prend sa place le reprend — la dernière,
 *   si c'était la dernière.
 */

/** Le préfixe des lignes : `requests:row:<clé>`. */
export const REQUESTS_ROW_PREFIX = "requests:row:";

export const requestRowKey = (key: string): string => `${REQUESTS_ROW_PREFIX}${key}`;

/** L'entrée de la barre est verrouillée pendant le déplacement d'une autre. */
export function requestsDockLocked(moving: boolean): boolean {
  return moving;
}

/** L'entrée de la page : la première demande, la sortie de la page vide, ou rien tant qu'elle se lit. */
export function requestsEntryKey(keys: readonly string[] | null): string | null {
  if (keys === null) return null;
  return keys.length > 0 ? requestRowKey(keys[0]) : "empty:primary";
}

/**
 * La ligne focalisée vient de quitter la liste (`before` : l'ordre d'avant) :
 * la clé à réclamer, ou `null` — elle est encore là, ou le focus est ailleurs.
 */
export function requestsAfterLeave(state: { before: readonly string[]; after: readonly string[]; lastFocusedKey: string | null }): string | null {
  const { before, after, lastFocusedKey } = state;
  if (!lastFocusedKey || isNavKey(lastFocusedKey) || !lastFocusedKey.startsWith(REQUESTS_ROW_PREFIX)) return null;
  const key = lastFocusedKey.slice(REQUESTS_ROW_PREFIX.length);
  const index = before.indexOf(key);
  if (index < 0 || after.includes(key)) return null;
  // La suivante d'avant qui est encore là, sinon la dernière.
  const next = before.slice(index + 1).find((candidate) => after.includes(candidate)) ?? after.at(-1);
  return next === undefined ? requestsEntryKey(after) : requestRowKey(next);
}
