import { createContext, useContext, useState } from "react";

/**
 * L'app est posée mais RECOUVERTE (l'ouverture du démarrage) : ce qu'elle
 * montre arrive d'un coup, sans fondu ni dérive, et ce qui ne se voit pas encore
 * attend. Personne ne le verrait, et le serveur de rendu paierait les deux
 * écrans à la fois. Faux partout ailleurs, et sans fournisseur.
 */
const Stillness = createContext(false);

export const StillnessProvider = Stillness.Provider;

export const useStill = (): boolean => useContext(Stillness);

/**
 * Le même, FIGÉ au montage : pour ce qui ne se joue qu'à l'arrivée. L'état
 * change quand l'ouverture se retire — une arrivée qui le lisait à chaud se
 * rejouait à cet instant, sur une page déjà vue : elle clignotait.
 */
export function useCoveredArrival(): boolean {
  const still = useStill();
  const [covered] = useState(still);
  return covered;
}
