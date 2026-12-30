import { useEffect } from "react";
import { i18n } from "@tentacle-tv/shared";
import { usePreviewZoneCard, usePreviewZoneStore, type PreviewZoneRenderer } from "../../../../src/redesign/cards/trailerPreviewPort";
import { zoneModelOfCard } from "../../../../src/redesign/previewZone/zoneModel";
import { factsOf, plainText } from "../../../../src/redesignWiring/detail/detailModels";
import type { BenchData } from "../benchData";

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;

/**
 * La scène des cartes qui s'ouvrent, au banc : sans vidéo, elle écrit les
 * détails du titre visé — sa durée, ses genres, son résumé —, comme l'app
 * quand le focus a tenu. À donner à `TrailerPreviewProvider`.
 */
export function benchZone(data: BenchData): PreviewZoneRenderer {
  function Details({ store }: { store: NonNullable<ReturnType<typeof usePreviewZoneStore>> }) {
    const card = usePreviewZoneCard(store);
    useEffect(() => {
      const item = card ? data.item(card.id) : undefined;
      if (card) store.setInfo({ model: zoneModelOfCard(card, item ? { meta: factsOf({ item, t, locale: i18n.language }), synopsis: plainText(item.Overview) } : null), watching: null });
    }, [card, store]);
    return null;
  }
  return function BenchZone() {
    const store = usePreviewZoneStore();
    return store ? <Details store={store} /> : null;
  };
}
