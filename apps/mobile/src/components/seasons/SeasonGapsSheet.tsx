/** Compléter une série de la bibliothèque : ses saisons manquantes, dans la feuille de l'app, aux couleurs de la série. */
import { memo, useEffect, useState } from "react";
import { knownLook } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { SeasonPickBody } from "./SeasonPickBody";

export interface SeasonGapsTarget {
  seriesId: string;
  /** « tv:1399 ». */
  key: string;
  name: string;
}

export const SeasonGapsSheet = memo(function SeasonGapsSheet({ target, onClose }: { target: SeasonGapsTarget | null; onClose: () => void }) {
  // La feuille descend encore un instant après sa fermeture : elle garde sa série.
  const [shown, setShown] = useState(target);
  useEffect(() => { if (target) setShown(target); }, [target]);
  const body = target ?? shown;
  return (
    <Sheet visible={target !== null} onClose={onClose} label={body?.name} face={body ? knownLook(body.seriesId) : undefined}>
      <SheetScroll>{body ? <SeasonPickBody key={body.key} titleKey={body.key} name={body.name} seriesId={body.seriesId} onDone={onClose} /> : null}</SheetScroll>
    </Sheet>
  );
});
