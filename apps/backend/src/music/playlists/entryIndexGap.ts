/**
 * Octave — une entrée de playlist dont l'élément manque à l'INDEX n'est plus cachée (vague 4M, M-19 : « je viens de
 * mettre "Jane!" dans ma playlist… elle a disparu »). `playlistDetail` ne montre que les entrées que l'index connaît ;
 * or l'index ne suit Jellyfin que par `LibraryChanged`, relayé par les sockets des appareils connectés et retenu
 * 30 s après le dernier changement : un titre arrivé quand personne n'écoutait, ou posé par un autre client de
 * Jellyfin avant le relais, était dans la playlist de Jellyfin et nulle part à l'écran.
 *
 * À la lecture d'une playlist, ses éléments inconnus de l'index y entrent (`applyLibraryChange`, comme une arrivée :
 * la bibliothèque musique seulement, un élément d'ailleurs reste dehors). Borné : 50 par lecture, chacun retenté au
 * plus toutes les dix minutes (une entrée d'une autre bibliothèque ne coûte rien de plus).
 */

import { applyLibraryChange } from "../index/indexSync";
import { rowsByIds } from "../index/indexQueries";

export const GAP_RETRY_MS = 10 * 60_000;
export const GAP_PER_READ = 50;
const TRIED_MAX = 5_000;

export interface GapDeps {
  known: (ids: readonly string[]) => Promise<ReadonlySet<string>>;
  index: (ids: string[]) => Promise<unknown>;
  now: () => number;
}

const realDeps: GapDeps = {
  known: async (ids) => new Set((await rowsByIds([...ids])).keys()),
  index: (ids) => applyLibraryChange(ids, [], []),
  now: Date.now,
};

const tried = new Map<string, number>();

/** Les éléments de ces entrées que l'index ignore y entrent ; rend le nombre demandé à Jellyfin. */
export async function indexMissingEntries(ids: readonly string[], deps: GapDeps = realDeps): Promise<number> {
  if (ids.length === 0) return 0;
  const known = await deps.known(ids);
  const now = deps.now();
  const missing = [...new Set(ids.filter((id) => !known.has(id) && now - (tried.get(id) ?? -Infinity) >= GAP_RETRY_MS))].slice(0, GAP_PER_READ);
  if (missing.length === 0) return 0;
  if (tried.size > TRIED_MAX) for (const [id, at] of tried) if (now - at >= GAP_RETRY_MS) tried.delete(id);
  for (const id of missing) tried.set(id, now);
  await deps.index(missing).catch((error: unknown) => console.warn("[music] entrées de playlist non indexées :", (error as Error).message));
  return missing.length;
}

export function resetEntryIndexGapForTests(): void {
  tried.clear();
}
