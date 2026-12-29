/**
 * L'ÉTAT D'UNE BARRE (recherche, tri, filtres), le même pour une bibliothèque et une liste. Le moteur seul le fait avancer :
 * un geste part, l'état suivant revient. Deux gestes de suite s'appliquent dans l'ordre.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { askOrRefuse } from "@tentacle-tv/api-client";
import type { LibraryBrowseGesture } from "@tentacle-tv/core/generated/LibraryBrowseGesture";
import type { LibraryBrowseState } from "@tentacle-tv/core/generated/LibraryBrowseState";
import type { PosedFilter } from "@tentacle-tv/core/generated/PosedFilter";
import type { WallSort } from "@tentacle-tv/core/generated/WallSort";

export interface Browse {
  /** `null` : l'état d'arrivée n'est pas encore lu. */
  state: LibraryBrowseState | null;
  sorts: WallSort[];
  /** Les filtres posés, un par pastille. */
  posed: PosedFilter[];
  apply: (...gestures: LibraryBrowseGesture[]) => void;
  /** Choisir un tri ; le retoucher l'inverse. */
  sort: (by: WallSort) => void;
}

const NONE: WallSort[] = [];
const NO_POSED: PosedFilter[] = [];

/** Où l'on en était : l'état s'y lit au retour, sans redemander l'arrivée. */
export interface BrowseMemory {
  read: () => Pick<Browse, "state" | "sorts" | "posed"> | undefined;
  write: (now: Pick<Browse, "state" | "sorts" | "posed">) => void;
}

export function useBrowse(libraryId?: string, memory?: BrowseMemory): Browse {
  const [arrived, setArrived] = useState<{ of: string | undefined; state: LibraryBrowseState; sorts: WallSort[]; posed: PosedFilter[] } | null>(() => {
    const kept = memory?.read();
    return kept?.state ? { of: libraryId, state: kept.state, sorts: kept.sorts, posed: kept.posed } : null;
  });
  const line = useRef<Promise<unknown>>(Promise.resolve());
  const latest = useRef<LibraryBrowseState | null>(arrived?.state ?? null);
  const place = useRef(libraryId);
  useEffect(() => {
    // Retrouvé tel qu'on l'avait laissé : rien à demander.
    if (latest.current !== null && place.current === libraryId) return undefined;
    let left = false;
    place.current = libraryId;
    latest.current = null;
    askOrRefuse({ domain: "library", type: "wallArrival", libraryId: libraryId ?? null }).then(({ state, sorts, posed }) => {
      if (left) return;
      latest.current = state;
      setArrived({ of: libraryId, state, sorts, posed });
    }).catch(() => undefined);
    return () => { left = true; };
  }, [libraryId]);

  const apply = useCallback((...gestures: LibraryBrowseGesture[]) => {
    line.current = line.current.then(async () => {
      const here = place.current;
      const before = latest.current;
      if (!before) return;
      let state = before;
      let posed: PosedFilter[] | null = null;
      for (const gesture of gestures) {
        ({ state, posed } = await askOrRefuse({ domain: "library", type: "browseApply", state, gesture, base: "" }));
      }
      if (place.current !== here) return;
      latest.current = state;
      setArrived((was) => (was ? { ...was, state, posed: posed ?? was.posed } : was));
      if (here && (state.sortBy !== before.sortBy || state.sortOrder !== before.sortOrder)) {
        void askOrRefuse({ domain: "library", type: "wallKeepSort", libraryId: here, state }).catch(() => undefined);
      }
    }).catch(() => undefined);
  }, []);
  const sort = useCallback(({ by, order }: WallSort) => apply({ kind: "pickSort", value: by, order }), [apply]);

  const here = arrived && arrived.of === libraryId ? arrived : null;
  useEffect(() => { if (here) memory?.write(here); }, [here, memory]);
  return { state: here?.state ?? null, sorts: here?.sorts ?? NONE, posed: here?.posed ?? NO_POSED, apply, sort };
}
