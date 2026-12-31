import { useCallback, useEffect, useRef } from "react";
import { FOCUS_REST_MS } from "@tentacle-tv/tv-core";
import { NATIVE_RING } from "./nativeRing";

/**
 * Ce qui PRÉPARE la suite d'un focus (bandes-annonces, fonds des voisines)
 * n'attend qu'une fois, et ne part que s'il tient (tv-core `focus/focusRest`) :
 * une flèche tenue n'envoie ni requête ni image à charger pour des titres qu'elle
 * dépasse. Apple TV : aussitôt, comme avant. `null` reste `null`.
 */
export function useFocusRest<Args extends unknown[]>(run: ((...args: Args) => void) | null): ((...args: Args) => void) | null {
  const latest = useRef(run);
  latest.current = run;
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => {
    if (timer.current) clearTimeout(timer.current);
  }, []);
  const rested = useCallback((...args: Args) => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      timer.current = null;
      latest.current?.(...args);
    }, FOCUS_REST_MS);
  }, []);
  if (run === null) return null;
  return NATIVE_RING ? rested : run;
}
