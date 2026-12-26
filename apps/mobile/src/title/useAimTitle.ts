import { useCallback } from "react";
import { useCorePrefetch } from "@tentacle-tv/api-client";
import { titleSheetIntent } from "./useTitleGestures";

export const ficheIntent = (itemId: string) => ({ domain: "library", type: "ficheView", itemId }) as const;

/** Le doigt se pose sur une carte : sa fiche et ses gestes se demandent déjà. Une fonction stable, pour des cartes mémoïsées. */
export function useAimTitle(): (itemId: string) => void {
  const prefetch = useCorePrefetch();
  return useCallback((itemId: string) => {
    prefetch(ficheIntent(itemId));
    prefetch(titleSheetIntent(itemId));
  }, [prefetch]);
}
