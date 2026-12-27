import { useWhoOffer } from "../who/useWhoOffer";

/** Les deux teintes du rond en cours, sans photo ; `null` : le dégradé de marque. Pour les écrans pas encore refaits. */
export function useAccountFaceStops(): readonly [string, string] | null {
  return useWhoOffer()?.face?.colorStops ?? null;
}
