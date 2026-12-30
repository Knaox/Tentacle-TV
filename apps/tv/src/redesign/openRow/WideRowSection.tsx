import { memo, useCallback, type ReactNode } from "react";
import { View, type LayoutChangeEvent } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { openRowReveal } from "@tentacle-tv/tv-core";
import { useCardMetrics } from "../cards/cardSizeMode";
import type { CardModel } from "../cards/cardTypes";
import { FocusSection } from "../focus/FocusSection";
import { MEDIA_ROW_CHROME, MediaRow } from "../rows/MediaRow";
import { useRowRewindPort } from "../rows/rowRewindPort";
import { useOpenPageAnchor } from "./OpenCardPage";
import { PassedSection, useSectionFocus } from "./pageSections";

/**
 * Une rangée de vignettes 16:9 dans une page en rangées (« Déjà vu », « Prochains
 * épisodes » ; artefact « Mue TV », `wide`) : elle se pose au même ancrage que les
 * autres, ses cartes ne s'ouvrent pas, et la rangée ne défile que pour garder la
 * vignette focalisée à l'écran (`rowReveal`) ; ce qui passe alors sous la barre
 * repliée s'efface.
 */
export const WideRowSection = memo(function WideRowSection({ rowKey, title, cards, rank, stageRank, accessory, onLayout, onPressCard, onLongPressCard, onFocusCard }: {
  rowKey: string;
  title: string;
  cards: CardModel[];
  rank: number;
  stageRank: number;
  accessory?: ReactNode;
  onLayout?: (event: LayoutChangeEvent) => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
}) {
  const reveal = openRowReveal(useOpenPageAnchor());
  const height = useWideRowHeight();
  const rewind = useRowRewindPort();
  const onSectionFocus = useSectionFocus(rank);
  const layout = useCallback(
    (event: LayoutChangeEvent) => {
      onLayout?.(event);
      const { y, height } = event.nativeEvent.layout;
      rewind?.layout(rowKey, y, height);
    },
    [onLayout, rewind, rowKey],
  );
  const focus = useCallback(
    (card: CardModel) => {
      onSectionFocus(`${rowKey}:${card.id}`);
      onFocusCard?.(card);
    },
    [onSectionFocus, rowKey, onFocusCard],
  );
  return (
    <FocusSection focusKey={`section:${rowKey}`} reveal={reveal} rowReveal onLayout={layout}>
      <PassedSection rank={rank}>
        <View style={{ height }}>
          <MediaRow rowKey={rowKey} title={title} cards={cards} variant="landscape" inset={TV_STAGE.contentLeft} underRail stageRank={stageRank} accessory={accessory} onPressCard={onPressCard} onLongPressCard={onLongPressCard} onFocusCard={focus} />
        </View>
      </PassedSection>
    </FocusSection>
  );
});

/** Sa hauteur, connue avant d'être montée (`PageRows`). */
export function useWideRowHeight(): number {
  return useCardMetrics().landscape.height + MEDIA_ROW_CHROME;
}
