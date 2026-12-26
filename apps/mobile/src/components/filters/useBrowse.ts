/**
 * L'ÉTAT D'UNE BARRE (recherche, tri, filtres), le même pour une bibliothèque et une liste. Le moteur seul le fait avancer :
 * un geste part, l'état suivant revient. Deux gestes de suite s'appliquent dans l'ordre.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { askOrRefuse } from "@tentacle-tv/api-client";
import type { LibraryBrowseGesture } from "@tentacle-tv/core/generated/LibraryBrowseGesture";
import type { LibraryBrowseState } from "@tentacle-tv/core/generated/LibraryBrowseState";
import type { WallSort } from "@tentacle-tv/core/generated/WallSort";

export interface Browse {
  /** `null` : l'état d'arrivée n'est pas encore lu. */
  state: LibraryBrowseState | null;
  sorts: WallSort[];
  apply: (...gestures: LibraryBrowseGesture[]) => void;
  /** Choisir un tri ; le retoucher l'inverse. */
  sort: (by: WallSort) => void;
}

const NONE: WallSort[] = [];

export function useBrowse(libraryId?: string): Browse {
  const [arrived, setArrived] = useState<{ of: string | undefined; state: LibraryBrowseState; sorts: WallSort[] } | null>(null);
  const line = useRef<Promise<unknown>>(Promise.resolve());
  const latest = useRef<LibraryBrowseState | null>(null);
  const place = useRef(libraryId);
  useEffect(() => {
    let left = false;
    place.current = libraryId;
    latest.current = null;
    askOrRefuse({ domain: "library", type: "wallArrival", libraryId: libraryId ?? null }).then(({ state, sorts }) => {
      if (left) return;
      latest.current = state;
      setArrived({ of: libraryId, state, sorts });
    }).catch(() => undefined);
    return () => { left = true; };
  }, [libraryId]);

  const apply = useCallback((...gestures: LibraryBrowseGesture[]) => {
    line.current = line.current.then(async () => {
      const here = place.current;
      const before = latest.current;
      if (!before) return;
      let state = before;
      for (const gesture of gestures) {
        state = (await askOrRefuse({ domain: "library", type: "browseApply", state, gesture, base: "" })).state;
      }
      if (place.current !== here) return;
      latest.current = state;
      setArrived((was) => (was ? { ...was, state } : was));
      if (here && (state.sortBy !== before.sortBy || state.sortOrder !== before.sortOrder)) {
        void askOrRefuse({ domain: "library", type: "wallKeepSort", libraryId: here, state }).catch(() => undefined);
      }
    }).catch(() => undefined);
  }, []);
  const sort = useCallback((by: WallSort) => {
    const now = latest.current;
    const again = now?.sortBy === by.by;
    const order = again ? (now?.sortOrder === "Descending" ? "Ascending" : "Descending") : by.order;
    apply({ kind: "setSortBy", value: by.by }, { kind: "setSortOrder", value: order });
  }, [apply]);

  const here = arrived && arrived.of === libraryId ? arrived : null;
  return { state: here?.state ?? null, sorts: here?.sorts ?? NONE, apply, sort };
}
