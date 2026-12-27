import { memo, useCallback, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { DiscoveryRecoCard } from "@tentacle-tv/core/generated/DiscoveryRecoCard";
import type { DiscoveryRecoRowView } from "@tentacle-tv/core/generated/DiscoveryRecoRowView";
import { Rail, Section } from "@/kit";
import { usePosterWidth, type CardDensity } from "@/components/titles/LibraryCard";
import { usePhrases } from "@/components/titles/usePhrases";
import { phraseText, whyText } from "@/components/titles/words";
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
  const render = useCallback(
    (card: DiscoveryRecoCard, index: number) => <RecoPoster card={card} density={density} why={whys[index]} onDismiss={onDismiss} />,
    // eslint-disable-next-line react-hooks/exhaustive-deps -- les mêmes phrases, le même dessin
    [density, onDismiss, whys.join("\u0000")],
  );
  return (
    <Section title={title ?? ""} more={more} onMore={onMore}>
      {chip ? <View style={st.chip}>{chip}</View> : null}
      <Rail items={row.items} keyOf={keyOf} render={render} itemWidth={width} />
    </Section>
  );
});

const keyOf = (card: DiscoveryRecoCard) => card.key;

const st = StyleSheet.create({ chip: { flexDirection: "row", marginBottom: 12 } });
