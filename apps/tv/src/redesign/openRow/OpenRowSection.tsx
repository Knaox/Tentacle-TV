import { memo, useCallback, type ReactNode } from "react";
import type { LayoutChangeEvent } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { openRowReveal, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";
import { FocusSection, type FocusSectionReveal } from "../focus/FocusSection";
import { useRowRewindPort } from "../rows/rowRewindPort";
import { OpenRow } from "./OpenRow";
import { useOpenPageAnchor } from "./OpenCardPage";

/**
 * Une rangée d'une page en rangées (l'Accueil, « Pour vous », une bibliothèque,
 * Ma liste, Mes favoris) — sa SECTION (`section:<rangée>`) qui se pose toujours
 * au même endroit (l'ancrage de la page, `useOpenPageAnchor`) et la carte focalisée au retrait
 * (`rowRevealStart`), sa rangée qui s'ouvre (`OpenRow`), et sa place dite au
 * port des rangées (retour au début une fois sortie de l'écran).
 */
export const OpenRowSection = memo(function OpenRowSection({
  rowKey, title, count, cards, metrics, pending, accessory, stageRank, rank, reveal, onLayout, onPressCard, onLongPressCard, onFocusCard, onNearEnd,
}: {
  rowKey: string;
  title: string;
  count?: number | string;
  cards: CardModel[];
  metrics: OpenCardMetrics;
  pending?: boolean;
  accessory?: ReactNode;
  /** Sa place dans une page échelonnée (`rowStage`), et son rang parmi les sections de la page (`pageSections`). */
  stageRank?: number;
  rank?: number;
  /** Où la page se pose quand la rangée prend le focus ; la première d'une page garde souvent le grand titre (`start`). */
  reveal?: FocusSectionReveal;
  onLayout?: (event: LayoutChangeEvent) => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
  onNearEnd?: () => void;
}) {
  const rewind = useRowRewindPort();
  const anchored = openRowReveal(useOpenPageAnchor());
  const layout = useCallback(
    (event: LayoutChangeEvent) => {
      onLayout?.(event);
      const { y, height } = event.nativeEvent.layout;
      rewind?.layout(rowKey, y, height);
    },
    [onLayout, rewind, rowKey],
  );
  return (
    <FocusSection focusKey={`section:${rowKey}`} reveal={reveal ?? anchored} rowRevealStart onLayout={layout}>
      <OpenRow
        rowKey={rowKey}
        title={title}
        count={count}
        cards={cards}
        metrics={metrics}
        inset={TV_STAGE.contentLeft}
        stageRank={stageRank ?? rank}
        rank={rank}
        pending={pending}
        accessory={accessory}
        onPressCard={onPressCard}
        onLongPressCard={onLongPressCard}
        onFocusCard={onFocusCard}
        onNearEnd={onNearEnd}
      />
    </FocusSection>
  );
});
