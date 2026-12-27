import { memo, useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { DiscoveryRecoSpotlightItem } from "@tentacle-tv/core/generated/DiscoveryRecoSpotlightItem";
import { Rail, Section, WideCard } from "@/kit";
import { matchText } from "@/components/titles/words";
import { useOpenReco } from "../useOpenReco";

/** « Ou bien » : ce qui aurait pu ouvrir la page. */
export const Alternatives = memo(function Alternatives({ items }: { items: readonly DiscoveryRecoSpotlightItem[] }) {
  const { t } = useTranslation();
  const render = useCallback((item: DiscoveryRecoSpotlightItem) => <Alternative item={item} />, []);
  if (items.length === 0) return null;
  return <Section title={t("reco:spotlightAlternatives")}><Rail items={items} keyOf={keyOf} render={render} /></Section>;
});

const keyOf = (item: DiscoveryRecoSpotlightItem) => item.key;

const Alternative = memo(function Alternative({ item }: { item: DiscoveryRecoSpotlightItem }) {
  const { t } = useTranslation();
  const { open, canOpen } = useOpenReco();
  const { jellyfinItemId: id } = item;
  const press = useCallback(() => open(item), [open, item]);
  return (
    <WideCard
      title={item.title} picture={item.thumbUrl} origin={id ? `media:${id}` : undefined}
      note={id ? matchText(t, item.matchPercent) ?? (item.year ? String(item.year) : undefined) : t("reco:onDemandBadge")}
      onPress={canOpen(item) ? press : undefined}
    />
  );
});
