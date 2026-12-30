/**
 * Le focus de la page d'une PERSONNE (« Mue TV ») : son nom, et une seule
 * rangée de ses titres, du plus ancien au plus récent. Une page poussée avec la
 * barre, sans entrée allumée : GAUCHE y mène depuis la première carte, Retour
 * recule. Module pur.
 */

/** L'entrée de la barre que la page dirait active : aucune ne porte ce nom. */
export const PERSON_RAIL_KEY = "Person";

/** Ses cartes : `person:<index>`. */
export const PERSON_ROW_KEY = "person";

/**
 * L'entrée : « Réessayer » en erreur, le premier titre, la sortie d'une page
 * vide ; rien tant qu'elle se charge — la barre garde alors le focus, fermée.
 */
export function personEntryKey(state: { failed: boolean; items: number | null }): string | null {
  if (state.failed) return "status:primary";
  if (state.items === null) return null;
  return state.items > 0 ? `${PERSON_ROW_KEY}:0` : "empty:primary";
}

/** Les titres d'une personne dans l'ordre où elle les a faits ; sans date, à la fin, dans l'ordre reçu. */
export function oldestFirst<T extends { ProductionYear?: number | null }>(items: readonly T[]): T[] {
  return [...items].sort((a, b) => (a.ProductionYear ?? Number.MAX_SAFE_INTEGER) - (b.ProductionYear ?? Number.MAX_SAFE_INTEGER));
}
