import { memo, useCallback, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { DiscoveryRecoCard } from "@tentacle-tv/core/generated/DiscoveryRecoCard";
import type { DiscoveryRecoRowView } from "@tentacle-tv/core/generated/DiscoveryRecoRowView";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { Rail, Section } from "@/kit";
import { usePosterWidth, type CardDensity } from "@/components/titles/LibraryCard";
import { usePhrases } from "@/components/titles/usePhrases";
import { phraseText, whyText } from "@/components/titles/words";
import { useViewLanguage } from "@/extensionViews/view/client";
import { RecoPoster } from "./RecoPoster";

interface RecoShelfProps {
  row: DiscoveryRecoRowView;
  density: CardDensity;
  /** « Ne plus me proposer », dans la feuille d'un titre. */
  onDismiss: (key: string) => void;
  more?: string;
  onMore?: () => void;
  /** La puce des plateformes, au-dessus de la rangée. */
  chip?: ReactNode;
}

/** Une rangée de recommandations. Son titre et la raison de chaque titre s'élident d'une seule demande. */
export const RecoShelf = memo(function RecoShelf({ row, density, onDismiss, more, onMore, chip }: RecoShelfProps) {
  const { t } = useTranslation();
  const width = usePosterWidth(density);
  const { key, paramName, paramValue } = row.title;
  const written = row.heading ? phraseText(t, row.heading) : t(`reco:${key}`, paramName ? { [paramName]: paramValue ?? "" } : undefined);
  const [title, ...whys] = usePhrases([written, ...row.items.map((card) => whyText(t, card.why, card.reason))]);
  const states = useAbsentStates(row.items);
  const render = useCallback(
    (card: DiscoveryRecoCard, index: number) => <RecoPoster card={card} density={density} why={whys[index]} onDismiss={onDismiss} state={states?.[card.key]?.badge?.label} />,
    // eslint-disable-next-line react-hooks/exhaustive-deps -- les mêmes phrases, le même dessin
    [density, onDismiss, states, whys.join("\u0000")],
  );
  return (
    <Section title={title ?? ""} more={more} onMore={onMore}>
      {chip ? <View style={st.chip}>{chip}</View> : null}
      <Rail items={row.items} keyOf={keyOf} render={render} itemWidth={width} />
    </Section>
  );
});

/** Où en sont les titres de cette rangée que la bibliothèque n'a pas (« Demandé »…) : une demande pour toute la rangée. */
function useAbsentStates(cards: readonly DiscoveryRecoCard[]) {
  const lang = useViewLanguage();
  const keys = useMemo(() => [...new Set(cards.filter(({ jellyfinItemId }) => jellyfinItemId === null).map(({ key }) => key))], [cards]);
  return useCoreQuery(keys.length > 0 ? { domain: "extensions", type: "titleStates", keys, lang } : null).data;
}

const keyOf = (card: DiscoveryRecoCard) => card.key;

const st = StyleSheet.create({ chip: { flexDirection: "row", marginBottom: 12 } });
