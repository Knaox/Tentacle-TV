/**
 * « AU HASARD » : la règle du bureau et du mobile (`core/…/library/wall/pick.rs`).
 * Un titre PAS ENCORE VU, tiré dans ce que la page montre — ses filtres
 * tiennent —, et jamais deux fois de suite le même. Les tirés se gardent
 * (`deck`) : un second appui en propose un autre sans rien relire. Module pur.
 */

/** Le visionnage d'un tirage : « En cours » est déjà un choix parmi les titres pas finis, il tient. */
export const drawingStatus = (status: string | null): string => status || "IsUnplayed";

/** Le paquet d'un tirage : sans celui qu'on vient de montrer, sauf s'il est seul. */
export function deckOf(drawn: readonly string[], shown: string | null): string[] {
  return drawn.length > 1 ? drawn.filter((id) => id !== shown) : [...drawn];
}

/** Le titre suivant et ce qui reste ; `id: null` : le paquet est vide. */
export function drawFrom(deck: readonly string[]): { id: string | null; deck: string[] } {
  const [id = null, ...rest] = deck;
  return { id, deck: rest };
}
