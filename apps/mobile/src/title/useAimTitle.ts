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

/** Ce dont sa feuille d'appui long tire les siennes : l'affiche qu'elle montre. */
export const sheetLook = (name: string, poster: string): TitleLook => ({ id: `sheet:${name}`, pictures: [poster] });

/** Le doigt se pose sur une carte : sa fiche, sa feuille, leurs couleurs et ses gestes se demandent déjà. Une fonction stable, pour des cartes mémoïsées. */
export function useAimTitle(): (itemId: string) => void {
  const prefetch = useCorePrefetch();
  return useCallback((itemId: string) => {
    void prefetch(ficheIntent(itemId)).then((view) => {
      if (!view) return;
      aimLook(ficheLook(itemId, view));
      if (view.posterUrl) aimLook(sheetLook(itemId, view.posterUrl));
    });
    void prefetch(titleSheetIntent(itemId));
  }, [prefetch]);
}
