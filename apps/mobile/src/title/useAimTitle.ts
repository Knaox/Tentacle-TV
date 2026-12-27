import { useCallback } from "react";
import { useCorePrefetch } from "@tentacle-tv/api-client";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { aimLook, type TitleLook } from "@/kit";
import { titleSheetIntent } from "./useTitleGestures";

export const ficheIntent = (itemId: string) => ({ domain: "library", type: "ficheView", itemId }) as const;

/** Ce dont une fiche tire ses couleurs : la page et le doigt qui la vise demandent la même chose. */
export const ficheLook = (itemId: string, view: Pick<LibraryFicheView, "backdropUrl" | "posterUrl">): TitleLook => ({
  id: itemId, pictures: [view.backdropUrl, view.posterUrl].filter((url): url is string => !!url),
});

/** Le doigt se pose sur une carte : sa fiche, ses couleurs et ses gestes se demandent déjà. Une fonction stable, pour des cartes mémoïsées. */
export function useAimTitle(): (itemId: string) => void {
  const prefetch = useCorePrefetch();
  return useCallback((itemId: string) => {
    void prefetch(ficheIntent(itemId)).then((view) => { if (view) aimLook(ficheLook(itemId, view)); });
    void prefetch(titleSheetIntent(itemId));
  }, [prefetch]);
}
