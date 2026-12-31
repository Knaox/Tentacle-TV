/**
 * Un titre qu'on vient de DEMANDER sort de « Pour vous » et des rangées
 * recommandées, mais jamais sous le focus (`.claude/rules/reco.md`) : sur un
 * téléviseur, OK l'envoie sans rien ouvrir, sa carte est encore visée, et ouverte.
 * Elle dit « En attente », et ne part qu'une fois le focus sorti de SA RANGÉE : partie
 * plus tôt, les suivantes glisseraient sous le focus (la règle du web, « fin du survol
 * de sa rangée »).
 *
 * Module pur : l'intégration tient les prises et écoute le focus.
 */
export interface AskedTitles {
  row: string;
  keys: readonly string[];
}

/** OK a demandé `key` depuis la rangée `row` : une demande de plus dans la même rangée s'ajoute. */
export function withAsked(asked: AskedTitles | null, row: string, key: string): AskedTitles {
  if (asked?.row !== row) return { row, keys: [key] };
  return asked.keys.includes(key) ? asked : { row, keys: [...asked.keys, key] };
}

const CARD = /^(.+):\d+$/;
/** Une feuille posée sur la page (les saisons, le volet) ne quitte pas la rangée. */
const SHEET = /^sheet:/;

/** Le focus se pose sur `focusKey` : ce qui reste tenu. */
export function heldAsked(asked: AskedTitles | null, focusKey: string): AskedTitles | null {
  if (!asked || SHEET.test(focusKey)) return asked;
  return CARD.exec(focusKey)?.[1] === asked.row ? asked : null;
}
