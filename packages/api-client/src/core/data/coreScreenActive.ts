/**
 * L'écran est-il DEVANT ? Une pile garde montés les écrans qu'elle recouvre : sans ceci, chacun se relirait à
 * chaque nouvelle, pour personne. Recouvert, un écran garde ce qu'il montre ; revenu devant, il relit ce qui
 * s'est périmé entre-temps — et rien d'autre.
 *
 * La pile de navigation entoure chacun de ses écrans ; hors d'elle, un écran est devant.
 */
import { createContext, createElement, useContext, type ReactNode } from "react";

const ActiveContext = createContext(true);

export function CoreScreenActive({ active, children }: { active: boolean; children: ReactNode }) {
  // Un écran dans un écran recouvert l'est aussi.
  const outer = useContext(ActiveContext);
  return createElement(ActiveContext.Provider, { value: outer && active }, children);
}

export const useCoreScreenActive = (): boolean => useContext(ActiveContext);
