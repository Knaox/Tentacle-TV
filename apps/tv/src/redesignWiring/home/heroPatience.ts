import { useEffect, useRef, useState } from "react";
import { useIsFocused } from "@react-navigation/native";
import { heroWaitMs } from "@tentacle-tv/tv-core";
import { useAppActive } from "../vigie/useAppActive";

/**
 * Le temps et le regard de la scène de l'accueil : ce que `heroStep` (tv-core
 * `hero/heroSource.ts`) a besoin de savoir pour qu'une source lente cède la
 * place, puis la reprenne, sans que rien saute à l'écran.
 */

/** La page d'à côté est arrivée : la vignette qui s'est envolée vers elle est posée. */
const GONE_MS = 1_000;

/** L'attente de CE choix est-elle échue ? Un autre choix recommence la sienne. */
export function useHeroWait(choice: string | null): boolean {
  const opened = useRef(Date.now());
  const first = useRef(true);
  const [expired, setExpired] = useState<string | null>(null);
  useEffect(() => {
    if (choice === null) return undefined;
    const timer = setTimeout(() => setExpired(choice), heroWaitMs(first.current, Date.now() - opened.current));
    first.current = false;
    return () => clearTimeout(timer);
  }, [choice]);
  return choice !== null && expired === choice;
}

/** L'accueil est à l'écran, ou vient à peine de le quitter. */
export function useHeroWatched(): boolean {
  const here = useIsFocused();
  const active = useAppActive();
  const on = here && active;
  const [gone, setGone] = useState(false);
  useEffect(() => {
    if (on) {
      setGone(false);
      return undefined;
    }
    const timer = setTimeout(() => setGone(true), GONE_MS);
    return () => clearTimeout(timer);
  }, [on]);
  return on || !gone;
}
