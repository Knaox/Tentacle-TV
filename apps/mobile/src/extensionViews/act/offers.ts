/**
 * CE QU'UNE EXTENSION OFFRE DE FAIRE, et qui n'est vrai qu'au moment où elle le dit : un envoi, une feuille de choix. Montrée
 * de mémoire, une telle offre peut mentir (« demander » ce qui l'est déjà). Ouvrir, lire, copier, changer d'onglet ne
 * dépendent de rien : ils partent tout de suite. Le moteur vérifie l'offre (`viewOffer`). Pur.
 */
import type { ViewAction } from "../types";

export const isOffer = ({ do: todo }: Pick<ViewAction, "do">): boolean => todo.kind === "call" || (todo.kind === "view" && todo.as !== "page");

/** Le sens d'une bascule (« j'aime », Ma liste) : le contraire de ce qui est MONTRÉ. Une vue qui ne dit pas l'état laisse le moteur le lire. */
export const markSense = ({ pressed }: Pick<ViewAction, "pressed">): { on?: boolean } => (typeof pressed === "boolean" ? { on: !pressed } : {});
