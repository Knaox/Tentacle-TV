import { createContext, useContext } from "react";

/**
 * L'app est posée mais RECOUVERTE (l'ouverture du démarrage) : ce qu'elle
 * montre arrive d'un coup, sans fondu ni dérive, et ce qui ne se voit pas encore
 * attend. Personne ne le verrait, et le serveur de rendu paierait les deux
 * écrans à la fois. Faux partout ailleurs, et sans fournisseur.
 */
const Stillness = createContext(false);

export const StillnessProvider = Stillness.Provider;

export const useStill = (): boolean => useContext(Stillness);
