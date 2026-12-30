import { useContext, useSyncExternalStore } from "react";
import { previewStoreContext } from "../cards/trailerPreviewPort";
import type { PreviewZoneModel } from "../previewZone/zoneModel";

const NO_SUBSCRIBE = () => () => undefined;

/**
 * Les détails du titre focalisé (genres, durée, résumé), écrits par la scène de
 * la page quand le focus a tenu (`PreviewStageInfo.model`) ; `null` tant que
 * la scène montre un autre titre. Seule la carte ouverte s'y abonne.
 */
export function useCardDetails(cardId: string): PreviewZoneModel | null {
  const store = useContext(previewStoreContext);
  return useSyncExternalStore(store ? store.subscribe : NO_SUBSCRIBE, () => {
    const model = store?.getInfo().model ?? null;
    return model?.key === `card:${cardId}` ? model : null;
  });
}
