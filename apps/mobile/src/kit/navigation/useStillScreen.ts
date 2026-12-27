/**
 * Un écran où rien ne défile (un film) : il est toujours « en haut », il se tire vers le bas depuis n'importe où. Ce qui garde
 * le doigt pour soi se met dans `NoPull`.
 */
import { useEffect } from "react";
import { useScreenHandle } from "./screenContext";

export function useStillScreen(): void {
  const entry = useScreenHandle()?.entry;
  useEffect(() => { if (entry) entry.scrollTop.value = 0; }, [entry]);
}
