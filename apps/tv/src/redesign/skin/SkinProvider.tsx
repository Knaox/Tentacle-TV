import { createContext, useContext, type ReactNode } from "react";
import { BRAND_SKIN, skinColors, type Skin, type SkinColors } from "./skin";

/**
 * La peau d'une page, d'un volet, d'une carte. Les briques la lisent par
 * `useSkin()` ; sans fournisseur, c'est celle de la marque. Imbriqués, le plus
 * proche l'emporte : la barre reste à Tentacle au-dessus d'une page aux
 * couleurs du film.
 */
const SkinContext = createContext<SkinColors>(skinColors(BRAND_SKIN));

export function SkinProvider({ skin, children }: { skin: Skin; children: ReactNode }) {
  return <SkinContext.Provider value={skinColors(skin)}>{children}</SkinContext.Provider>;
}

export function useSkin(): SkinColors {
  return useContext(SkinContext);
}
