import { useSyncExternalStore } from "react";

/**
 * La requête qu'on tape, HORS du rendu de l'écran : seuls ceux qui l'écrivent
 * en lettres s'y abonnent (le champ, le vrai champ caché). Une touche ne
 * redessine donc qu'une ligne de texte ; la page, elle, attend la fin de la
 * frappe. Le banc passe une simple chaîne.
 */
export interface QuerySource {
  get: () => string;
  set: (next: string | ((query: string) => string)) => void;
  subscribe: (listener: () => void) => () => void;
}

export function createQuerySource(initial = ""): QuerySource {
  let query = initial;
  const listeners = new Set<() => void>();
  return {
    get: () => query,
    set: (next) => {
      const value = typeof next === "function" ? next(query) : next;
      if (value === query) return;
      query = value;
      for (const listener of [...listeners]) listener();
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
  };
}

const NEVER = () => () => {};

/** Le texte de la requête, suivi lettre à lettre. */
export function useQueryText(query: string | QuerySource): string {
  const live = typeof query === "string" ? null : query;
  return useSyncExternalStore(live?.subscribe ?? NEVER, live?.get ?? (() => query as string));
}
