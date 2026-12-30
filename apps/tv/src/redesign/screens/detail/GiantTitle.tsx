import { memo } from "react";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fitTitle } from "../../text/fitTitle";

/**
 * Un nom écrit en GÉANT, comme sur une affiche : le titre d'une œuvre, une
 * personne. Sur UNE ligne, au corps de l'artefact — la largeur partagée entre
 * ses lettres (`fit`, `js/kit.js`), jamais au-delà de `max` ni de ce qui tient.
 * Un titre long, qui tomberait sous `ONE_LINE_FROM`, passe sur deux lignes
 * équilibrées et garde de la voix (`DisplayTitle`).
 */

/** Sous cette taille sur une ligne, le titre en prend deux. */
const ONE_LINE_FROM = 100;
/** La taille de deux lignes : ensemble, elles pèsent ce que pèse un titre court. */
const TWO_LINES_MAX = 132;

/** L'interligne d'un titre géant (`.d0`), quelle que soit la taille où il tombe. */
const LEADING = 0.86;

/** La part de la largeur que l'artefact donne à chaque lettre. */
const letterFit = (title: string, width: number) => width / (title.length * 0.405 + 0.3);

/** Le corps d'un titre géant sur une ligne. PUR. */
export function giantSize(title: string, max: number, width: number): number {
  return Math.round(Math.min(fitTitle(title, max, width), letterFit(title.trim(), width)));
}

export const GiantTitle = memo(function GiantTitle({ title, max, width, twoLines = TWO_LINES_MAX }: {
  title: string;
  max: number;
  width: number;
  /** Le plus grand corps sur deux lignes. */
  twoLines?: number;
}) {
  const size = giantSize(title, max, width);
  const oneLine = size >= Math.min(ONE_LINE_FROM, max);
  return (
    <DisplayTitle width={width} max={oneLine ? size : twoLines} lines={oneLine ? 1 : 2} leading={LEADING}>
      {title}
    </DisplayTitle>
  );
});
