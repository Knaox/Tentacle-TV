/**
 * CE QU'ON A DÉJÀ VU D'UNE VUE, état par état : une semaine quittée, sa voisine lue d'avance. Prêt à dessiner, dans l'image
 * même où on le redemande : ni disque, ni moteur, ni réseau. Le moteur garde les siennes pour le lancement suivant
 * (`viewKept`) ; ici, seulement le temps de l'app ouverte, et pour ce compte.
 */
import { subscribeCoreSession } from "@tentacle-tv/api-client";
import type { ViewDocument, ViewState } from "../types";

const KEPT = 24;
/** Lue depuis moins que cela, une voisine ne se redemande pas. */
const WARM_MS = 60_000;

const seen = new Map<string, { doc: ViewDocument; at: number }>();
let watching = false;

/** Le nom d'un état d'une vue ; `view` : son adresse et ce que l'app dit d'elle. */
export function stateKey(view: string, state: ViewState): string {
  const pairs = Object.entries(state).filter(([, value]) => value !== "").sort(([a], [b]) => (a < b ? -1 : 1));
  return `${view}|${JSON.stringify(pairs)}`;
}

export function keepSeen(key: string, doc: ViewDocument, now = Date.now()): void {
  if (!watching) { watching = true; subscribeCoreSession(() => seen.clear()); }
  seen.delete(key);
  seen.set(key, { doc, at: now });
  if (seen.size > KEPT) seen.delete(seen.keys().next().value!);
}

export const seenOf = (key: string): ViewDocument | null => seen.get(key)?.doc ?? null;
export const isWarm = (key: string, now = Date.now()): boolean => now - (seen.get(key)?.at ?? -WARM_MS) < WARM_MS;
/** Un geste vient d'aboutir : ce qu'on a vu avant lui se montre encore, mais se relit. */
export const coolSeen = (): void => seen.forEach((one) => { one.at = -WARM_MS; });
