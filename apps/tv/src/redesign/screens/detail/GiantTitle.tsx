import { memo } from "react";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fitTitle } from "../../text/fitTitle";

/**
 * Un nom écrit en GÉANT, comme sur une affiche : le titre d'une œuvre sans
 * logo, une personne, un genre, une liste. Sur UNE ligne tant qu'il y reste
 * grand ; un titre long, qui tomberait sous `ONE_LINE_FROM`, passe sur deux
 * lignes équilibrées et garde sa taille (`DisplayTitle`).
 */

/** Sous cette taille sur une ligne, le titre en prend deux. */
const ONE_LINE_FROM = 116;
/** La taille de deux lignes : ensemble, elles pèsent ce que pèse un titre court. */
const TWO_LINES_MAX = 132;

export const GiantTitle = memo(function GiantTitle({ title, max, width }: { title: string; max: number; width: number }) {
  const oneLine = fitTitle(title, max, width) >= Math.min(ONE_LINE_FROM, max);
  return (
    <DisplayTitle width={width} max={oneLine ? max : Math.min(max, TWO_LINES_MAX)} lines={oneLine ? 1 : 2}>
      {title}
    </DisplayTitle>
  );
});
