/**
 * CE QU'UNE EXTENSION OFFRE DE FAIRE, et qui n'est vrai qu'au moment où elle le dit : un envoi, une feuille de choix. Montrée
 * de mémoire, une telle offre peut mentir (« demander » ce qui l'est déjà). Ouvrir, lire, copier, changer d'onglet ne
 * dépendent de rien : ils partent tout de suite. Pur.
 */
import type { ViewAction, ViewDocument } from "../types";

export const isOffer = ({ do: todo }: Pick<ViewAction, "do">): boolean => todo.kind === "call" || (todo.kind === "view" && todo.as !== "page");

/** La même offre dans la vue qui vient d'arriver ; `null` : elle n'y est plus, il n'y a rien à faire. */
export function sameOffer(doc: ViewDocument, action: ViewAction): ViewAction | null {
  const wanted = JSON.stringify(action.do);
  const search = (value: unknown): ViewAction | null => {
    if (value === null || typeof value !== "object") return null;
    if (!Array.isArray(value)) {
      const one = value as Partial<ViewAction>;
      if (one.id === action.id && one.do && JSON.stringify(one.do) === wanted) return one as ViewAction;
    }
    for (const child of Object.values(value)) {
      const found = search(child);
      if (found) return found;
    }
    return null;
  };
  return search([doc.toolbar, doc.body]);
}

/** Le sens d'une bascule (« j'aime », Ma liste) : le contraire de ce qui est MONTRÉ. Une vue qui ne dit pas l'état laisse le moteur le lire. */
export const markSense = ({ pressed }: Pick<ViewAction, "pressed">): { on?: boolean } => (typeof pressed === "boolean" ? { on: !pressed } : {});
