import { createContext, useContext } from "react";
import type { SkinFace } from "@/kit";

/** La peau de la fiche ou de la feuille d'un titre, pour les feuilles qu'elle ouvre : une feuille d'un autre ton que sa page aurait l'air d'une autre app. */
const FicheFace = createContext<SkinFace | undefined>(undefined);

export const FicheFaceProvider = FicheFace.Provider;
export const useFicheFace = (): SkinFace | undefined => useContext(FicheFace);
