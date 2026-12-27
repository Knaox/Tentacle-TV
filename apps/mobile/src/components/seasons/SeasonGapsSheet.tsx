/** Compléter une série de la bibliothèque : ses saisons manquantes, dans la feuille de l'app, aux couleurs de la série. */
import { memo, useEffect, useState } from "react";
import { useLook } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { sheetLook } from "@/title/useAimTitle";
import { SeasonPickBody } from "./SeasonPickBody";

export interface SeasonGapsTarget {
  seriesId: string;
  /** « tv:1399 ». */
  key: string;
  name: string;
  /** Son affiche : la feuille en prend les couleurs. */
  poster?: string;
}

export const SeasonGapsSheet = memo(function SeasonGapsSheet({ target, onClose }: { target: SeasonGapsTarget | null; onClose: () => void }) {
  // La feuille descend encore un instant après sa fermeture : elle garde sa série.
  const [shown, setShown] = useState(target);
  useEffect(() => { if (target) setShown(target); }, [target]);
  const body = target ?? shown;
  const face = useLook(body?.poster ? sheetLook(body.seriesId, body.poster) : { id: "", pictures: [] });
  return (
    <Sheet visible={target !== null} onClose={onClose} label={body?.name} face={face}>
      <SheetScroll>{body ? <SeasonPickBody key={body.key} titleKey={body.key} name={body.name} seriesId={body.seriesId} onDone={onClose} /> : null}</SheetScroll>
    </Sheet>
  );
});
