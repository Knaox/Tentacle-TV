/** Ce que l'en-tête de « Pour vous » et sa page partagent : la section, et la feuille des plateformes. L'en-tête vit dans la coquille. */
import { useSyncExternalStore } from "react";

export type ForYouSection = "forYou" | "refine";

interface ForYouState {
  section: ForYouSection;
  filtersOpen: boolean;
  /** La page peut se filtrer (elle a des recommandations, d'un serveur qui connaît les plateformes). */
  filterable: boolean;
}

let state: ForYouState = { section: "forYou", filtersOpen: false, filterable: false };
const listeners = new Set<() => void>();

export function setForYou(change: Partial<ForYouState>): void {
  const keys = Object.keys(change) as (keyof ForYouState)[];
  if (keys.every((key) => state[key] === change[key])) return;
  state = { ...state, ...change };
  listeners.forEach((tell) => tell());
}

const subscribe = (tell: () => void) => { listeners.add(tell); return () => { listeners.delete(tell); }; };

export function useForYou(): ForYouState {
  return useSyncExternalStore(subscribe, () => state, () => state);
}

/** La section que nomme une adresse (`/for-you?section=refine`) ; toute autre valeur : « Pour vous ». */
export const sectionOf = (param: string | string[] | undefined): ForYouSection => ((Array.isArray(param) ? param[0] : param) === "refine" ? "refine" : "forYou");
