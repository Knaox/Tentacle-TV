import { useEffect, useState } from "react";
import { useStill } from "./stillness";

const ALL = Number.POSITIVE_INFINITY;

/**
 * Les rangées d'une page posée SOUS l'ouverture du démarrage (`useStill`) :
 * seules celles de son premier écran (`visible`) se montent ; les autres suivent
 * une fois l'ouverture partie, une par image. Leurs affiches ne se décodent donc
 * pas pendant que l'ouverture se joue. Une page montrée sans ouverture monte
 * tout d'emblée. Ce qui est monté le reste.
 *
 * Rend le nombre de rangées à monter.
 */
export function useRowsUnderOpening(rows: number, visible = 1): number {
  const still = useStill();
  const [released, setReleased] = useState(still ? visible : ALL);
  useEffect(() => {
    if (still || released === ALL) return undefined;
    const frame = requestAnimationFrame(() => setReleased(released >= rows ? ALL : released + 1));
    return () => cancelAnimationFrame(frame);
  }, [still, released, rows]);
  return released;
}
