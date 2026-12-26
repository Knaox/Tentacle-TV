/**
 * Le nom d'une réponse dans le cache de React Query : l'intention elle-même. Deux écrans qui posent la même
 * question partagent donc la même réponse, sans clé à écrire ni à faire correspondre.
 */
import type { QueryKey } from "@tanstack/react-query";

const ROOT = "core";
const PAGES = "pages";

/**
 * Une intention, quelle qu'elle soit. Recopier ou refaire une `Intent` — l'union de plus de neuf cents formes —
 * dépasse TypeScript (TS2590) : ce qui range les réponses n'en connaît que le nom.
 */
export interface AnyIntent {
  readonly domain: string;
  readonly type: string;
}

/** Une question sans ses champs vides : `lang: undefined` et pas de `lang`, c'est la même. */
function written(intent: AnyIntent): Record<string, unknown> {
  return Object.fromEntries(Object.entries(intent).filter(([, value]) => value !== undefined));
}

export const coreKey = (intent: AnyIntent): QueryKey => [ROOT, written(intent)];

/** La même question, lue page par page. */
export const corePagesKey = (first: AnyIntent): QueryKey => [ROOT, written(first), PAGES];

/** L'intention d'une clé ; `null` : elle n'est pas au moteur. */
export function intentOfKey(key: QueryKey): AnyIntent | null {
  return key[0] === ROOT && typeof key[1] === "object" && key[1] !== null ? (key[1] as AnyIntent) : null;
}

